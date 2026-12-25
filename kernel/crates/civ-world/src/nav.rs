//! Walking across the terrain: travel times per step, least-time routes and travel-time fields
//! (research 01-08 §2A, §4, §8).
//!
//! Speed follows Tobler's hiking function on the slope of each step, `v = v₀·e^(−a·|s + b|)`,
//! fastest slightly downhill. Ground that has not been walked is slower than a trail
//! ([`NavParams::offtrail_factor`]); a fully worn trail restores the full speed and never beats
//! it, so the A* heuristic (straight-line distance at the top speed) stays admissible.
//!
//! Lakes and the sea cannot be walked. A river cell can be waded where its reach carries less than
//! [`NavParams::ford_max_discharge_m3s`], slowly; bigger rivers cannot be crossed on foot, nor
//! walked round where they enter from beyond the map's edge.
//!
//! Travel time (what advances the clock) and route choice are the same thing here: the cost of a
//! step is the seconds it takes.

use std::cell::RefCell;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::VecDeque;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::atomic::{AtomicU64, Ordering};

use civ_core::{FastMap, laps};

use crate::grid::{D8, D8_DIST};
use crate::{WATER_LAKE, WATER_OCEAN, WATER_RIVER, WorldMap};

/// How people walk. Authored in content.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NavParams {
    /// Tobler's top speed, km/h, reached on the best slope.
    pub top_speed_kmh: f64,
    /// Tobler's slope sensitivity `a`.
    pub slope_sensitivity: f64,
    /// Tobler's best slope offset `b` (0.05 = fastest at a 5 % descent).
    pub best_slope_offset: f64,
    /// Speed on unworn ground relative to a trail, 0–1.
    pub offtrail_factor: f64,
    /// Speed when wading a fordable river cell, relative to dry ground, 0–1.
    pub wading_factor: f64,
    /// Largest mean discharge a river can be waded at, m³/s.
    pub ford_max_discharge_m3s: f64,
    /// Steepest step that can be walked, rise over run.
    pub max_slope: f64,
    /// Speed climbing over a standing enclosure's line, relative to the ground, 0-1 (M6c slice
    /// BK).
    pub climb_factor: f64,
}

impl NavParams {
    /// Top speed in metres per second.
    pub fn top_speed_ms(&self) -> f64 {
        self.top_speed_kmh / 3.6
    }

    /// Walking speed on ground of `slope` (rise over run, positive uphill), m/s, on a trail.
    pub fn tobler_ms(&self, slope: f64) -> f64 {
        self.top_speed_ms()
            * (-self.slope_sensitivity * (slope + self.best_slope_offset).abs()).exp()
    }
}

/// Per-cell ground factors derived from a map: 1 on dry land, the wading factor in fordable river
/// cells, 0 where people cannot walk. Rebuilt on load.
#[derive(Clone, Debug)]
pub struct NavGrid {
    /// Unique to the grid (a copy shares it, as it shares the ground): what [`StepSpeeds`] are
    /// kept for.
    id: u64,
    width: usize,
    height: usize,
    cell_m: f64,
    params: NavParams,
    ground: Vec<f32>,
    /// The revision of the crossings whose decks are laid over it (M5c slice AW); 0 for none.
    revision: u32,
    /// The revision of the flood depths laid over it (M6b slice BF); 0 for none.
    flood_revision: u32,
    /// The revision of the enclosures whose lines are laid over it (M6c slice BK); 0 for none.
    barrier_revision: u32,
    /// Derived from effective walking conditions, stable across flow-only changes and loads.
    travel_revision: u64,
    /// Cells that floods, flows and fences leave slower than the fastest ground there can be, and
    /// how fast each is there ([`NavGrid::fastest_ground`]); a cell may be named twice.
    held_back: Vec<(u32, f32)>,
    /// A digest of the fastest ground ([`NavGrid::fastest_revision`]).
    fastest_revision: u64,
}

/// What a bench is told a route search is ([`laps::within`]).
const SEARCHING: &str = "ways: searches";

/// What finding ways on this thread has taken since it began, counted (never saved, and read by no
/// decision): what a benchmark or a test reads before and after ([`RouteWork::since`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RouteWork {
    /// Route searches run.
    pub searches: u64,
    /// Cells they expanded (the landmarks' own threads are not counted).
    pub cells: u64,
    /// Searches that ran out of their budget.
    pub gave_up: u64,
    /// Sets of landmarks built ([`NavGrid::landmarks`]).
    pub landmark_builds: u64,
    /// Fills from both ends of a walk to see whether they join ([`NavGrid::joined`]).
    pub fills: u64,
    /// Cells those fills looked at.
    pub filled: u64,
    /// Searches ended because their ends do not join.
    pub cut_off: u64,
}

impl RouteWork {
    /// What was done since `earlier` was read, on the same thread.
    pub fn since(self, earlier: RouteWork) -> RouteWork {
        RouteWork {
            searches: self.searches - earlier.searches,
            cells: self.cells - earlier.cells,
            gave_up: self.gave_up - earlier.gave_up,
            landmark_builds: self.landmark_builds - earlier.landmark_builds,
            fills: self.fills - earlier.fills,
            filled: self.filled - earlier.filled,
            cut_off: self.cut_off - earlier.cut_off,
        }
    }
}

/// The work of finding ways on this thread so far.
pub fn route_work() -> RouteWork {
    ROUTE_WORK.with(std::cell::Cell::get)
}

/// Bytes the tables this thread's searches of the ground work in hold ([`civ_core::heap`]): the
/// best times and ways back (12 a cell of the last grid searched), the speeds of its steps (64 a
/// cell; neither is kept for a grid of more than 2048² cells), and the parts of the ground found
/// joined (at most six bits a cell). They belong to the thread and not to a world, and are kept
/// until the thread ends or asks of a grid of another size; what other threads hold is not seen
/// from here. The room taken is counted, though pages of the speeds no search has come to are not
/// yet the process's.
pub fn search_tables_heap_bytes() -> usize {
    use civ_core::heap::{list, lists};
    let scores = DENSE_SCORES.with(|d| list(&d.borrow().cells));
    let speeds = STEP_SPEEDS.with(|t| list(&t.borrow().speed));
    let parts = PARTS.with(|p| {
        let p = p.borrow();
        lists(&p.whole) + p.sides.iter().map(list).sum::<usize>()
    });
    scores + speeds + parts
}

/// Counts work in [`route_work`].
fn count_work(add: impl FnOnce(&mut RouteWork)) {
    ROUTE_WORK.with(|c| {
        let mut w = c.get();
        add(&mut w);
        c.set(w);
    });
}

/// Cells the route searches on this thread have expanded, summed ([`RouteWork::cells`]).
pub fn cells_searched() -> u64 {
    route_work().cells
}

/// Route searches run on this thread, counted ([`RouteWork::searches`]).
pub fn searches() -> u64 {
    route_work().searches
}

/// Counts a search and the cells it expanded in [`route_work`].
fn count_searched(cells: usize) {
    count_work(|w| {
        w.cells += cells as u64;
        w.searches += 1;
    });
}

/// Cells a route search expands before it asks whether its ends join at all
/// ([`NavGrid::joined`]): few searches between ends that join look at so many, and one between
/// ends that do not would go on until the ground on its side, or its budget, ran out.
const ASK_JOINED_AFTER: usize = 20_000;

/// Whole parts of the walking ground kept to answer [`NavGrid::joined`] at once: a bit a cell
/// each. How many changes how fast the answer comes, never what it is.
const PARTS_KEPT: usize = 4;

/// Landmarks round the area people walk ([`NavGrid::landmarks`]).
pub const LANDMARKS: usize = 8;

/// Most threads the landmarks' searches run on side by side.
const LANDMARK_THREADS: usize = 4;

/// Fastest walking times between a few landmark cells and every cell of an area, built on the
/// paths as surveyed: by the triangle inequality, the time from a cell `v` to a cell `t` is at
/// least the time from a landmark to `t` less that to `v`, and at least the time from `v` to a
/// landmark less that from `t` (research 01-08 §2A, "ALT"). Searches between cells of the area
/// are bounded by them; elsewhere by the straight line alone.
#[derive(Clone, PartialEq)]
pub struct Landmarks {
    /// Cells of the grid they were built for.
    cells: usize,
    map_width: usize,
    /// The area, in cells: its north-west corner and size.
    x0: usize,
    y0: usize,
    w: usize,
    h: usize,
    /// Landmarks.
    count: usize,
    /// Per cell of the area row by row, for each landmark the seconds from it to the cell and
    /// from the cell to it, side by side so a cell's are read together. A time is exact when
    /// not negative (infinite where there is no way); a negative one was not worked out, and
    /// the time is at least its magnitude.
    seconds: Vec<f32>,
}

/// The seconds of the steps out of each cell of a box ([`NavGrid::step_costs`]).
struct StepCosts {
    x0: usize,
    y0: usize,
    w: usize,
    h: usize,
    /// By the cell's place in the box, row by row, then the step's direction in [`D8`].
    seconds: Vec<f32>,
    /// By the cell's place in the box: a bit for each direction that can be walked.
    walkable: Vec<u8>,
}

/// What one landmark search works in ([`NavGrid::fill_area`]), over the box its steps' costs are
/// worked out for and used again by the next: 5 bytes a cell.
struct FillScratch {
    /// Best time so far to each cell of the box, row by row; infinite where none is known.
    seconds: Vec<f32>,
    /// Whether that time is final. One that is not is only the best of the ways looked at.
    done: Vec<bool>,
}

impl std::fmt::Debug for Landmarks {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Landmarks({} over {}x{} cells at ({}, {}))",
            self.count, self.w, self.h, self.x0, self.y0
        )
    }
}

impl Landmarks {
    /// Bytes they hold ([`civ_core::heap`]).
    pub fn heap_bytes(&self) -> usize {
        civ_core::heap::list(&self.seconds)
    }

    /// Share of the triangle bounds used: the times are sums of many steps in single
    /// precision, each a little off, and a bound must never exceed the time a search adds up.
    const SURE: f32 = 1.0 - 4e-4;

    /// A cell's times, from and to each landmark in turn, if it lies in the area.
    fn at(&self, cell: usize) -> Option<&[f32]> {
        let (x, y) = (cell % self.map_width, cell / self.map_width);
        self.at_xy(x as i64, y as i64)
    }

    /// [`Landmarks::at`] by the cell's column and row.
    #[inline]
    fn at_xy(&self, x: i64, y: i64) -> Option<&[f32]> {
        let (cx, cy) = (x - self.x0 as i64, y - self.y0 as i64);
        if cx < 0 || cy < 0 || cx >= self.w as i64 || cy >= self.h as i64 {
            return None;
        }
        let k = cy as usize * self.w + cx as usize;
        Some(&self.seconds[k * 2 * self.count..(k + 1) * 2 * self.count])
    }

    /// A target's times, `t`, as what a search compares each cell with: for each landmark, at
    /// least the time from it to the target (a time's magnitude, in the share that is sure),
    /// and at most the time from the target to it (a time worked out, or no limit).
    fn aim(t: &[f32]) -> Vec<(f32, f32)> {
        t.chunks_exact(2)
            .map(|t| {
                let most = if t[1] < 0.0 { f32::INFINITY } else { t[1] };
                (t[0].abs() * Self::SURE, most)
            })
            .collect()
    }

    /// The least time from the cell whose times are `v` to the target `aim` was made for
    /// (infinite when a landmark shows there is no way; 0 when none says more).
    #[inline]
    fn bound(v: &[f32], aim: &[(f32, f32)]) -> f32 {
        let mut out = 0.0f32;
        for (v, &(to_target, from_target)) in v.chunks_exact(2).zip(aim) {
            // From the landmark, d(L,t) - d(L,v); to it, d(v,L) - d(t,L). Infinite less
            // infinite says nothing: NaN, never greater.
            let to_v = if v[0] < 0.0 { f32::INFINITY } else { v[0] };
            let from = to_target - to_v;
            let to = v[1].abs() * Self::SURE - from_target;
            if from > out {
                out = from;
            }
            if to > out {
                out = to;
            }
        }
        out
    }
}

/// How a route search ended.
#[derive(Clone, Debug, PartialEq)]
pub enum RouteResult {
    /// The fastest route found.
    Found(Route),
    /// No walkable route exists.
    Unreachable,
    /// The search gave up after its node budget. After [`ASK_JOINED_AFTER`] cells or more the
    /// ends are known to join, so a route exists; under a smaller budget one may.
    BudgetExhausted,
}

/// A walkable route between two cells.
#[derive(Clone, Debug, PartialEq)]
pub struct Route {
    /// Cells from start to goal, inclusive.
    pub cells: Vec<u32>,
    /// Seconds from the start to reach each cell (the first is 0).
    pub seconds: Vec<f32>,
}

impl Route {
    /// Total walking time, seconds.
    pub fn total_seconds(&self) -> f32 {
        self.seconds.last().copied().unwrap_or(0.0)
    }
}

/// Fastest travel times from one cell to every cell within a time limit. Kept densely over the
/// box of the cells it reached and those beside them.
#[derive(Clone, Debug, Default)]
pub struct TravelField {
    /// Map width, cells.
    map_width: usize,
    /// The box: first column and row, width and height, cells.
    x0: usize,
    y0: usize,
    w: usize,
    h: usize,
    /// Seconds per cell of the box; infinite where not reached.
    seconds: Vec<f32>,
    /// Reached cells (map indices), nearest first.
    reached: Vec<u32>,
}

impl TravelField {
    /// Bytes it holds ([`civ_core::heap`]).
    pub fn heap_bytes(&self) -> usize {
        civ_core::heap::list(&self.seconds) + civ_core::heap::list(&self.reached)
    }

    fn slot(&self, cell: usize) -> Option<usize> {
        if self.map_width == 0 {
            return None;
        }
        let (x, y) = (cell % self.map_width, cell / self.map_width);
        if x < self.x0 || y < self.y0 || x >= self.x0 + self.w || y >= self.y0 + self.h {
            return None;
        }
        Some((y - self.y0) * self.w + (x - self.x0))
    }

    /// The cells what it holds was read from, as the north-west and south-east corner cells of a
    /// box: the reached cells and those a cell beside them (a step from a reached cell reads only
    /// the cells around it), within the box it was worked out over. A change to the walking
    /// ground, heights or trails outside it changes nothing it holds (M10a slice DO): a quicker
    /// way to a reached cell would have to step from a reached cell onto a changed one. None for
    /// an empty field.
    pub fn reach_box(&self) -> Option<((usize, usize), (usize, usize))> {
        if self.map_width == 0 || self.w == 0 || self.h == 0 {
            return None;
        }
        let mut cells = self.reached.iter().map(|&c| {
            let c = c as usize;
            (c % self.map_width, c / self.map_width)
        });
        let first = cells.next()?;
        let ((x0, y0), (x1, y1)) = cells.fold((first, first), |((a, b), (c, d)), (x, y)| {
            ((a.min(x), b.min(y)), (c.max(x), d.max(y)))
        });
        Some((
            (
                x0.saturating_sub(1).max(self.x0),
                y0.saturating_sub(1).max(self.y0),
            ),
            (
                (x1 + 1).min(self.x0 + self.w - 1),
                (y1 + 1).min(self.y0 + self.h - 1),
            ),
        ))
    }

    /// Lets go of what lies beyond the cells it reached and those beside them
    /// ([`TravelField::reach_box`]), all infinite, and of room it does not use: every answer it
    /// gives stays the same.
    fn trimmed(mut self) -> TravelField {
        if let Some(((x0, y0), (x1, y1))) = self.reach_box() {
            let (w, h) = (x1 - x0 + 1, y1 - y0 + 1);
            if (w, h) != (self.w, self.h) {
                let mut seconds = Vec::with_capacity(w * h);
                for y in y0 - self.y0..=y1 - self.y0 {
                    let row = y * self.w + x0 - self.x0;
                    seconds.extend_from_slice(&self.seconds[row..row + w]);
                }
                (self.x0, self.y0, self.w, self.h) = (x0, y0, w, h);
                self.seconds = seconds;
            }
        }
        self.reached.shrink_to_fit();
        self
    }

    /// This field and `far`, reached `offset_s` seconds later (a field walked out from the far
    /// bank of a crossing, offset by the walk to the near bank and the crossing; the ferry brief
    /// §7.2): each cell at the lower of its two times, over the box holding both. Nothing is
    /// walked: a crossing is never in the walking search.
    pub fn composed(&self, far: &TravelField, offset_s: f32) -> TravelField {
        if far.map_width == 0 || far.w == 0 || far.h == 0 {
            return self.clone();
        }
        if self.map_width == 0 || self.w == 0 || self.h == 0 {
            let mut out = far.clone();
            for s in &mut out.seconds {
                *s += offset_s;
            }
            return out;
        }
        let x0 = self.x0.min(far.x0);
        let y0 = self.y0.min(far.y0);
        let x1 = (self.x0 + self.w).max(far.x0 + far.w);
        let y1 = (self.y0 + self.h).max(far.y0 + far.h);
        let (w, h) = (x1 - x0, y1 - y0);
        let mut out = TravelField {
            map_width: self.map_width,
            x0,
            y0,
            w,
            h,
            seconds: vec![f32::INFINITY; w * h],
            reached: Vec::new(),
        };
        let mut reached: Vec<(f32, u32)> = Vec::new();
        for y in y0..y1 {
            for x in x0..x1 {
                let cell = y * self.map_width + x;
                let near = self.seconds_to(cell).unwrap_or(f32::INFINITY);
                let across = far.seconds_to(cell).map_or(f32::INFINITY, |s| s + offset_s);
                let s = near.min(across);
                if s.is_finite() {
                    out.seconds[(y - y0) * w + (x - x0)] = s;
                    reached.push((s, cell as u32));
                }
            }
        }
        reached.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        out.reached = reached.into_iter().map(|(_, c)| c).collect();
        out.trimmed()
    }

    /// Seconds to reach `cell`, if it is within the field's limit.
    pub fn seconds_to(&self, cell: usize) -> Option<f32> {
        let s = self.seconds[self.slot(cell)?];
        s.is_finite().then_some(s)
    }

    /// Number of cells reached.
    pub fn len(&self) -> usize {
        self.reached.len()
    }

    /// Whether no cell was reached.
    pub fn is_empty(&self) -> bool {
        self.reached.is_empty()
    }

    /// Every reached cell (map index), nearest first: the cells [`TravelField::iter`] gives, in
    /// its order, without their times.
    pub fn cells(&self) -> &[u32] {
        &self.reached
    }

    /// Every reached cell with its travel time, nearest first.
    pub fn iter(&self) -> impl Iterator<Item = (usize, f32)> + '_ {
        self.reached.iter().map(|&c| {
            let c = c as usize;
            (c, self.seconds_to(c).unwrap_or(f32::INFINITY))
        })
    }

    /// Every cell reached within `max_s` seconds with its travel time, in the order of the cells'
    /// indices: the cells [`TravelField::iter`] gives up to the first beyond `max_s`, sorted by
    /// cell, read row by row over the box they lie in rather than sorted (plan §8 36).
    pub fn within_by_cell(&self, max_s: f32) -> Vec<(u32, f32)> {
        let mut x = (usize::MAX, 0);
        let mut y = (usize::MAX, 0);
        for &c in &self.reached {
            // A reached cell lies in the box; its time read in place ([`TravelField::seconds_to`]).
            let c = c as usize;
            let (cx, cy) = (c % self.map_width, c / self.map_width);
            let s = self.seconds[(cy - self.y0) * self.w + (cx - self.x0)];
            if !s.is_finite() || s > max_s {
                break;
            }
            x = (x.0.min(cx), x.1.max(cx));
            y = (y.0.min(cy), y.1.max(cy));
        }
        let mut out = Vec::new();
        if x.0 > x.1 {
            return out;
        }
        for row in y.0..=y.1 {
            let first = (row - self.y0) * self.w;
            for col in x.0..=x.1 {
                let s = self.seconds[first + col - self.x0];
                // Infinite where not reached.
                if s.is_finite() && s <= max_s {
                    out.push(((row * self.map_width + col) as u32, s));
                }
            }
        }
        out
    }
}

/// The best time found to each cell and the cell it came from, during one route search.
trait Scores {
    fn get(&self, cell: u32) -> Option<(f32, u32)>;
    fn set(&mut self, cell: u32, g: f32, parent: u32);
}

impl Scores for FastMap<u32, (f32, u32)> {
    fn get(&self, cell: u32) -> Option<(f32, u32)> {
        FastMap::get(self, &cell).copied()
    }

    fn set(&mut self, cell: u32, g: f32, parent: u32) {
        self.insert(cell, (g, parent));
    }
}

/// One cell's entry in [`DenseScores`]: the search that wrote it, its best time and the cell it
/// came from, side by side so a look-up touches one place in memory.
#[derive(Clone, Copy, Default)]
struct Score {
    stamp: u32,
    g: f32,
    parent: u32,
}

/// [`Scores`] over the whole grid in one flat array, kept on a thread between searches and
/// cleared lazily by a generation stamp, so a search allocates nothing (research 01-08 §7:
/// reusable search scratch).
#[derive(Default)]
struct DenseScores {
    generation: u32,
    cells: Vec<Score>,
}

impl DenseScores {
    /// Readies the array for a new search over `cells` cells.
    fn begin(&mut self, cells: usize) {
        if self.cells.len() != cells {
            self.cells = vec![Score::default(); cells];
            self.generation = 0;
        }
        self.generation = self.generation.wrapping_add(1);
        if self.generation == 0 {
            self.cells.fill(Score::default());
            self.generation = 1;
        }
    }
}

impl Scores for DenseScores {
    fn get(&self, cell: u32) -> Option<(f32, u32)> {
        let s = self.cells[cell as usize];
        (s.stamp == self.generation).then_some((s.g, s.parent))
    }

    fn set(&mut self, cell: u32, g: f32, parent: u32) {
        self.cells[cell as usize] = Score {
            stamp: self.generation,
            g,
            parent,
        };
    }
}

/// Tobler's speed on each step from a cell to its eight neighbours, m/s on a trail, worked out
/// the first time a search or travel field takes the step and kept: the ground under a grid does
/// not change, and the value is the same arithmetic [`NavGrid::step_seconds`] does, so routes and
/// travel times come out bit for bit as without it. 0 marks a step not yet worked out (no
/// walkable step is that slow) and a negative value one that cannot be walked. Kept per thread
/// for the grid and the elevation it was filled from; its pages are only committed where
/// searches go.
#[derive(Default)]
struct StepSpeeds {
    grid: u64,
    elevation: usize,
    cells: usize,
    speed: Vec<f64>,
}

impl StepSpeeds {
    /// Readies the table for `grid` over `elevation`, emptying it if it was another's.
    fn ready(&mut self, grid: &NavGrid, elevation: &[f32]) {
        let cells = grid.width * grid.height;
        let key = (grid.id, elevation.as_ptr() as usize, cells);
        if (self.grid, self.elevation, self.cells) != key || self.speed.len() != cells * 8 {
            (self.grid, self.elevation, self.cells) = key;
            self.speed = vec![0.0; cells * 8];
        }
    }
}

/// Seconds of each step from a cell to its eight neighbours on one trail, worked out for every
/// step out of a cell the first time a route search its holder runs expands the cell, and kept:
/// the same arithmetic on the same ground, heights and trail, so routes come out bit for bit as
/// without it, without the step's divisions and look-ups each time it is taken again.
/// Valid for one grid over one elevation (it empties itself for another) and one trail: its
/// holder [`StepSeconds::forget`]s it whenever the trail it passes may have changed. 0 marks a
/// step not yet worked out (none takes no time) and a negative value one that cannot be walked.
/// Its pages are only committed where searches go.
#[derive(Default)]
pub struct StepSeconds {
    grid: u64,
    elevation: usize,
    cells: usize,
    seconds: Vec<f32>,
}

impl std::fmt::Debug for StepSeconds {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let kept = self.seconds.iter().filter(|&&s| s != 0.0).count();
        write!(f, "StepSeconds({kept} steps of grid {})", self.grid)
    }
}

impl StepSeconds {
    /// Bytes they hold ([`civ_core::heap`]).
    pub fn heap_bytes(&self) -> usize {
        civ_core::heap::list(&self.seconds)
    }

    /// Lets every step go: for a new trail.
    pub fn forget(&mut self) {
        self.seconds = Vec::new();
    }

    /// The table for `grid` over `elevation`, emptied if it was another's.
    fn ready(&mut self, grid: &NavGrid, elevation: &[f32]) -> &mut [f32] {
        let cells = grid.width * grid.height;
        let key = (grid.id, elevation.as_ptr() as usize, cells);
        if (self.grid, self.elevation, self.cells) != key || self.seconds.len() != cells * 8 {
            (self.grid, self.elevation, self.cells) = key;
            self.seconds = vec![0.0; cells * 8];
        }
        &mut self.seconds
    }
}

/// Whole parts of the walking ground, each every cell that can be walked to from any of its
/// cells, as [`NavGrid::joined`] found them by filling, newest first. Kept per thread for the
/// grid and the elevation they were filled on, as [`StepSpeeds`] are.
#[derive(Default)]
struct Parts {
    grid: u64,
    elevation: usize,
    cells: usize,
    /// Each part, a bit a cell.
    whole: Vec<Vec<u64>>,
    /// The two sides of the fill under way or last done, a bit a cell.
    sides: [Vec<u64>; 2],
}

impl Parts {
    /// Readies the parts for `grid` over `elevation`, forgetting another's.
    fn ready(&mut self, grid: &NavGrid, elevation: &[f32]) {
        let key = (
            grid.id,
            elevation.as_ptr() as usize,
            grid.width * grid.height,
        );
        if (self.grid, self.elevation, self.cells) != key {
            (self.grid, self.elevation, self.cells) = key;
            self.whole.clear();
        }
    }

    fn has(bits: &[u64], cell: usize) -> bool {
        bits[cell / 64] & (1 << (cell % 64)) != 0
    }

    /// Whether any of `starts` joins `to`, if the parts known say.
    fn known(&self, starts: &mut Vec<u32>, to: usize) -> Option<bool> {
        for part in &self.whole {
            if Self::has(part, to) {
                return Some(starts.iter().any(|&c| Self::has(part, c as usize)));
            }
            starts.retain(|&c| !Self::has(part, c as usize));
            if starts.is_empty() {
                return Some(false);
            }
        }
        None
    }
}

/// Each grid's id, for [`StepSpeeds`], [`StepSeconds`] and [`Parts`].
static NEXT_GRID_ID: AtomicU64 = AtomicU64::new(1);

/// Grids up to this many cells (a 2048² map) search with [`DenseScores`], about 12 bytes a cell;
/// larger ones with a map of the cells reached.
const DENSE_SCORES_MAX_CELLS: usize = 1 << 22;

thread_local! {
    /// The work of finding ways on this thread ([`route_work`]).
    static ROUTE_WORK: std::cell::Cell<RouteWork> = const {
        std::cell::Cell::new(RouteWork {
            searches: 0,
            cells: 0,
            gave_up: 0,
            landmark_builds: 0,
            fills: 0,
            filled: 0,
            cut_off: 0,
        })
    };
    static DENSE_SCORES: RefCell<DenseScores> = RefCell::new(DenseScores::default());
    static STEP_SPEEDS: RefCell<StepSpeeds> = RefCell::new(StepSpeeds::default());
    static PARTS: RefCell<Parts> = RefCell::new(Parts::default());
}

/// A cell on the open list with its scores, packed into one integer that orders as the list
/// pops: least `f` first, then the greatest `g` (deeper nodes), then the least cell index, a total
/// order. Scores are never negative, so their bits order as they do.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Open(Reverse<u128>);

impl Open {
    fn new(f: f32, g: f32, cell: u32) -> Open {
        let (f, g) = (u128::from(f.to_bits()), u128::from(u32::MAX - g.to_bits()));
        Open(Reverse((f << 64) | (g << 32) | u128::from(cell)))
    }

    fn g(self) -> f32 {
        f32::from_bits(u32::MAX - (self.0.0 >> 32) as u32)
    }

    fn cell(self) -> u32 {
        self.0.0 as u32
    }
}

/// Feeds every ground cell's walking factor into `hash`, as each `f32`'s bits hashed in turn
/// would (`u32::hash` writes its native-endian bytes, and the hasher takes them as one stream),
/// but in blocks of 4 KiB rather than one short write a cell: a grid's travel revision is the
/// same value, at a fraction of the cost of a rebuild.
fn hash_ground(hash: &mut impl Hasher, ground: &[f32]) {
    const CELLS: usize = 1024;
    let mut block = [0u8; CELLS * 4];
    for chunk in ground.chunks(CELLS) {
        for (bytes, value) in block.chunks_exact_mut(4).zip(chunk) {
            bytes.copy_from_slice(&value.to_bits().to_ne_bytes());
        }
        hash.write(&block[..chunk.len() * 4]);
    }
}

/// Closes the cells between where a river nobody can wade enters the map from beyond its edge
/// and that edge (`ground` as the rivers left it: 0 where a river cannot be waded). Beyond the
/// map the river runs on, so no walk steps round its end through the cells it would cross to
/// reach the edge (§9, "A river entering from beyond the map is not walked round"). Generation
/// places an inflow on the map's second ring, so this is one cell, or a corner's three. A river
/// leaving the map needs nothing: it leaves from an edge cell (water leaves only there or at the
/// sea), so no ground lies beyond its end.
fn close_round_entries(map: &WorldMap, ground: &mut [f32]) {
    let (w, h) = (map.width as usize, map.height as usize);
    for inflow in &map.inflows {
        let c = inflow.cell as usize;
        if map.water.get(c) != Some(&WATER_RIVER) || ground[c] > 0.0 {
            continue;
        }
        let (x, y) = (c % w, c / w);
        let edge = x.min(w - 1 - x).min(y).min(h - 1 - y);
        // Towards each edge at the least distance: a line of cells, or the block to a corner.
        let toward = |at: usize, side: usize| {
            if at == edge {
                0..=at
            } else if side - 1 - at == edge {
                at..=side - 1
            } else {
                at..=at
            }
        };
        for cy in toward(y, h) {
            for cx in toward(x, w) {
                ground[cy * w + cx] = 0.0;
            }
        }
    }
}

impl NavGrid {
    /// Bytes it holds ([`civ_core::heap`]).
    pub fn heap_bytes(&self) -> usize {
        civ_core::heap::list(&self.ground) + civ_core::heap::list(&self.held_back)
    }

    /// Derives walkability from a map.
    pub fn new(map: &WorldMap, params: NavParams) -> Self {
        Self::with_decks_and_flood(map, params, &[], 0, None, None, 0)
    }

    /// As [`NavGrid::with_decks_and_flood`], with `barriers` laid over it last (M6c slice BK):
    /// each `(cell, factor)` a standing enclosure's cell, never walked faster than its factor
    /// lets. `barrier_revision` is the revision of the enclosures they come from.
    #[allow(clippy::too_many_arguments)]
    pub fn with_barriers(
        map: &WorldMap,
        params: NavParams,
        decks: &[(u32, f32)],
        revision: u32,
        reach_discharges: Option<&[f32]>,
        flood_depths: Option<&[f32]>,
        flood_revision: u32,
        barriers: &[(u32, f32)],
        barrier_revision: u32,
    ) -> Self {
        let mut grid = Self::with_decks_and_flood(
            map,
            params,
            decks,
            revision,
            reach_discharges,
            flood_depths,
            flood_revision,
        );
        // The revision it was laid at, even when nothing bars walking: a grid that forgot it
        // would be laid again at every refresh (§8 18, second).
        grid.barrier_revision = barrier_revision;
        if barriers.is_empty() {
            return grid;
        }
        for &(c, factor) in barriers {
            if let Some(g) = grid.ground.get_mut(c as usize)
                && factor < *g
            {
                grid.held_back.push((c, *g));
                *g = factor;
            }
        }
        let mut hash = DefaultHasher::new();
        grid.travel_revision.hash(&mut hash);
        hash_ground(&mut hash, &grid.ground);
        grid.travel_revision = hash.finish();
        grid
    }

    /// The revision of the enclosures laid over it.
    pub fn barrier_revision(&self) -> u32 {
        self.barrier_revision
    }

    /// The map's grid with `decks` laid over it (M5c slice AW, ADR-0004 amended): each `(cell,
    /// factor)` an open crossing's span, walked at its deck's speed, never slower than the cell
    /// is waded. `revision` is the revision of the crossings they come from, which
    /// [`NavGrid::revision`] gives back; with no decks it is [`NavGrid::new`]'s grid.
    pub fn with_decks(
        map: &WorldMap,
        params: NavParams,
        decks: &[(u32, f32)],
        revision: u32,
    ) -> Self {
        Self::with_decks_and_flood(map, params, decks, revision, None, None, 0)
    }

    /// The map's grid with `decks` and flood depths laid over it (M6b slice BF).
    ///
    /// **What route landmarks rest on** (live-scale slice L05a). They are laid once a survey on
    /// the grid [`NavGrid::with_decks`] gives, the fastest ground there can be until the next
    /// survey or deck ([`NavGrid::fastest_ground`]), and bound searches on every day's grid. That
    /// is right only while no step on any day's grid is faster than there. It holds because a
    /// ford needs its mean flow under the limit as well as the day's, a flood only takes the
    /// lesser, and a barrier is laid over all of it the same way. What would break it: anything
    /// that opens or quickens ground between surveys, as a river dammed or turned so that a ford
    /// opens where the mean flow is too great, ice that bears, land raised or cut, or a way paved
    /// or a trail worn that the routes see before the next survey. Such a change must go into the
    /// fastest ground here (as decks do) or into what the survey counts, so that landmarks are
    /// laid again; `Population::drop_old_landmarks` checks trails and heights where debug checks
    /// are on.
    pub fn with_decks_and_flood(
        map: &WorldMap,
        params: NavParams,
        decks: &[(u32, f32)],
        revision: u32,
        reach_discharges: Option<&[f32]>,
        flood_depths: Option<&[f32]>,
        flood_revision: u32,
    ) -> Self {
        // The ground with each reach that can be waded at its mean flow running as `flows` has
        // it: a ford needs both under the limit.
        let fords = |flows: Option<&[f32]>| {
            let mut ground = vec![1.0f32; map.cell_count()];
            for (i, g) in ground.iter_mut().enumerate() {
                match map.water[i] {
                    WATER_LAKE | WATER_OCEAN => *g = 0.0,
                    // River cells start impassable; fordable reaches open them below.
                    WATER_RIVER => *g = 0.0,
                    _ => {}
                }
            }
            for (reach_idx, reach) in map.reaches.iter().enumerate() {
                if f64::from(reach.discharge_m3s) <= params.ford_max_discharge_m3s {
                    let discharge = flows
                        .and_then(|d| d.get(reach_idx).copied())
                        .unwrap_or(reach.discharge_m3s);
                    if f64::from(discharge) <= params.ford_max_discharge_m3s {
                        // A reach ending at a confluence lists the confluence cell last, the next
                        // reach's first: that reach's flow decides it, so a brook that can be waded
                        // opens no ford across the river it runs into.
                        for &c in reach.own_cells() {
                            let c = c as usize;
                            if map.water[c] == WATER_RIVER {
                                ground[c] = params.wading_factor as f32;
                            }
                        }
                    }
                }
            }
            close_round_entries(map, &mut ground);
            ground
        };
        let mut fastest = fords(None);
        let mut ground = match reach_discharges {
            Some(_) => fords(reach_discharges),
            None => fastest.clone(),
        };
        if let Some(depths) = flood_depths {
            for (i, &d) in depths.iter().enumerate() {
                if let Some(g) = ground.get_mut(i) {
                    if d > 0.5 {
                        *g = 0.0;
                    } else if d > 0.0 {
                        *g = (*g).min(params.wading_factor as f32);
                    }
                }
            }
        }
        for ground in [&mut ground, &mut fastest] {
            for &(c, factor) in decks {
                if let Some(g) = ground.get_mut(c as usize) {
                    *g = g.max(factor);
                }
            }
        }
        let mut held_back = Vec::new();
        let mut fastest_revision = u64::from(map.width);
        for (c, (&g, &f)) in ground.iter().zip(&fastest).enumerate() {
            debug_assert!(g <= f, "cell {c} is faster today than it can be");
            if g < f {
                held_back.push((c as u32, f));
            }
            // One multiply a cell: read at every flood over the whole map.
            fastest_revision = (fastest_revision ^ u64::from(f.to_bits()))
                .wrapping_mul(0x9e37_79b9_7f4a_7c15)
                .rotate_left(23);
        }
        let mut hash = DefaultHasher::new();
        map.width.hash(&mut hash);
        map.height.hash(&mut hash);
        map.cell_size_m.to_bits().hash(&mut hash);
        for value in [
            params.top_speed_kmh,
            params.slope_sensitivity,
            params.best_slope_offset,
            params.offtrail_factor,
            params.wading_factor,
            params.ford_max_discharge_m3s,
            params.max_slope,
            params.climb_factor,
        ] {
            value.to_bits().hash(&mut hash);
        }
        hash_ground(&mut hash, &ground);
        NavGrid {
            id: NEXT_GRID_ID.fetch_add(1, Ordering::Relaxed),
            width: map.width as usize,
            height: map.height as usize,
            cell_m: f64::from(map.cell_size_m),
            params,
            ground,
            revision,
            flood_revision,
            barrier_revision: 0,
            travel_revision: hash.finish(),
            held_back,
            fastest_revision,
        }
    }

    /// The fastest ground there can be until a deck opens or the map changes: this grid with
    /// every ford that can be waded at its mean flow open, no flood, no fence and no gate shut,
    /// its decks as they are; the grid [`NavGrid::with_decks`] gives. No step on this grid is
    /// faster than on that one, so landmarks laid there bound searches here (see
    /// [`NavGrid::with_decks_and_flood`]). Made from the grid itself, so it is right though the
    /// map were changed after the grid was laid, as tests change it.
    pub fn fastest_ground(&self) -> NavGrid {
        let mut out = NavGrid {
            ground: self.ground.clone(),
            held_back: Vec::new(),
            ..*self
        };
        for &(c, fastest) in &self.held_back {
            let g = &mut out.ground[c as usize];
            *g = g.max(fastest);
        }
        if !self.held_back.is_empty() {
            out.id = NEXT_GRID_ID.fetch_add(1, Ordering::Relaxed);
        }
        out
    }

    /// Which fastest ground ([`NavGrid::fastest_ground`]) the grid has: the same for two grids
    /// whose fastest ground is the same, whatever floods, fences and gates lie over it, and
    /// another once a deck opens or falls.
    pub fn fastest_revision(&self) -> u64 {
        self.fastest_revision
    }

    /// A key for route caches: actual walking costs, rather than daily hydraulic revisions.
    pub fn travel_revision(&self) -> u64 {
        self.travel_revision
    }

    /// Keeps step-speed caches when a hydraulic refresh leaves every walking cost unchanged.
    pub fn reuse_unchanged_ground(&mut self, previous: &Self) {
        if self.travel_revision == previous.travel_revision
            && self.params == previous.params
            && self.width == previous.width
            && self.height == previous.height
            && self.cell_m == previous.cell_m
            && self.ground == previous.ground
        {
            self.id = previous.id;
        }
    }

    /// The revision of the crossings whose decks are laid over this grid; 0 for none.
    pub fn revision(&self) -> u32 {
        self.revision
    }

    /// The revision of the flood depths laid over this grid; 0 for none.
    pub fn flood_revision(&self) -> u32 {
        self.flood_revision
    }

    /// The parameters this grid was built with.
    pub fn params(&self) -> &NavParams {
        &self.params
    }

    /// Whether a person can stand in `cell`.
    pub fn walkable(&self, cell: usize) -> bool {
        self.ground.get(cell).is_some_and(|&g| g > 0.0)
    }

    /// The ground factor of `cell`: 1 on dry ground, a share of it where waded or on a deck, 0
    /// where nobody can stand.
    pub fn ground(&self, cell: usize) -> f32 {
        self.ground.get(cell).copied().unwrap_or(0.0)
    }

    /// The ground the step from `from` to its neighbour `to` is walked on: `to`'s, and for a
    /// diagonal step no better than the better of the two cells at its corner, one of which a
    /// walker passes through. A river running from corner to corner is waded, or not crossed at
    /// all, never stepped past between its cells.
    #[inline]
    fn step_ground(&self, from: usize, to: usize) -> f32 {
        let g = self.ground[to];
        let (fx, fy) = (from % self.width, from / self.width);
        let (tx, ty) = (to % self.width, to / self.width);
        if fx == tx || fy == ty {
            return g;
        }
        let corner = self.ground[fy * self.width + tx].max(self.ground[ty * self.width + fx]);
        g.min(corner)
    }

    /// Seconds to step from `from` to the neighbouring `to`, given the trail factor (0–1) of the
    /// cell being entered; `None` if the step cannot be walked.
    pub fn step_seconds(
        &self,
        elevation: &[f32],
        from: usize,
        to: usize,
        dist_cells: f64,
        trail: f32,
    ) -> Option<f32> {
        let tobler = self.step_speed(elevation, from, to, dist_cells)?;
        Some(self.seconds_at(tobler, (from, to), dist_cells, trail))
    }

    /// Tobler's speed on the step from `from` to its neighbour `to`, m/s on a trail; `None` if
    /// the step cannot be walked.
    fn step_speed(
        &self,
        elevation: &[f32],
        from: usize,
        to: usize,
        dist_cells: f64,
    ) -> Option<f64> {
        self.step_slope(elevation, from, to, dist_cells)
            .map(|slope| self.params.tobler_ms(slope))
    }

    /// The slope of the step from `from` to its neighbour `to`, rise over run; `None` if the
    /// step cannot be walked. Between two cells people can stand in, a step can be walked both
    /// ways or neither: both ways cross the same corners, as steep.
    #[inline]
    fn step_slope(
        &self,
        elevation: &[f32],
        from: usize,
        to: usize,
        dist_cells: f64,
    ) -> Option<f64> {
        if f64::from(self.step_ground(from, to)) <= 0.0 {
            return None;
        }
        let run = dist_cells * self.cell_m;
        let rise = f64::from(elevation[to] - elevation[from]);
        let slope = rise / run;
        if slope.abs() > self.params.max_slope {
            return None;
        }
        Some(slope)
    }

    /// The cells one step from `cell` can be walked to.
    fn steps_from<'a>(
        &'a self,
        elevation: &'a [f32],
        cell: usize,
    ) -> impl Iterator<Item = usize> + 'a {
        let (x, y) = ((cell % self.width) as i64, (cell / self.width) as i64);
        D8.iter().zip(D8_DIST).filter_map(move |(&(dx, dy), dist)| {
            let (nx, ny) = (x + i64::from(dx), y + i64::from(dy));
            if nx < 0 || ny < 0 || nx >= self.width as i64 || ny >= self.height as i64 {
                return None;
            }
            let to = ny as usize * self.width + nx as usize;
            self.step_slope(elevation, cell, to, dist).map(|_| to)
        })
    }

    /// Whether any walk goes from `from` to `to`, however long: exactly when
    /// [`NavGrid::route`] with no budget would find one. Found by filling outwards from both
    /// ends in turn until the fills meet or one runs out of ground, so it costs about twice the
    /// smaller side; a side that ran out is kept ([`Parts`]) and answers for its cells at once.
    pub fn joined(&self, elevation: &[f32], from: usize, to: usize) -> bool {
        let _asking = laps::within("ways: whether ends join");
        self.ask_joined(elevation, (from, to), true).unwrap_or(true)
    }

    /// [`NavGrid::joined`], or with `fill` false only what the parts already found say.
    fn ask_joined(
        &self,
        elevation: &[f32],
        (from, to): (usize, usize),
        fill: bool,
    ) -> Option<bool> {
        let n = self.width * self.height;
        if from >= n || to >= n || !self.walkable(to) {
            return Some(false);
        }
        if from == to {
            return Some(true);
        }
        PARTS.with(|parts| {
            let parts = &mut *parts.borrow_mut();
            parts.ready(self, elevation);
            if !fill && parts.whole.is_empty() {
                return None;
            }
            // A walk may begin where nobody can stand (in a river waded on another day): it goes
            // on from any cell beside it, which may lie in more than one part.
            let standing = self.walkable(from);
            let mut starts: Vec<u32> = if standing {
                vec![from as u32]
            } else {
                self.steps_from(elevation, from).map(|c| c as u32).collect()
            };
            if starts.is_empty() {
                return Some(false);
            }
            let known = parts.known(&mut starts, to);
            if known.is_some() || !fill {
                return known;
            }
            Some(self.fill_both(elevation, (&starts, standing), to, parts))
        })
    }

    /// Fills outwards from `starts` and from `to` in turn, a cell each, and says whether they
    /// met. The side that ran out instead is kept in `parts` where it is one whole part (that of
    /// `to`, or of one start).
    fn fill_both(
        &self,
        elevation: &[f32],
        (starts, one_start): (&[u32], bool),
        to: usize,
        parts: &mut Parts,
    ) -> bool {
        let words = (self.width * self.height).div_ceil(64);
        for side in &mut parts.sides {
            side.clear();
            side.resize(words, 0);
        }
        let set = |bits: &mut [u64], c: usize| bits[c / 64] |= 1 << (c % 64);
        let mut fronts: [VecDeque<u32>; 2] = [starts.iter().copied().collect(), [to as u32].into()];
        for &c in starts {
            set(&mut parts.sides[0], c as usize);
        }
        set(&mut parts.sides[1], to);
        let mut filled = 0u64;
        let mut met = starts.contains(&(to as u32));
        let mut side = 0;
        while !met {
            let Some(cell) = fronts[side].pop_front() else {
                if side == 1 || one_start {
                    parts
                        .whole
                        .insert(0, std::mem::take(&mut parts.sides[side]));
                    parts.whole.truncate(PARTS_KEPT);
                }
                break;
            };
            filled += 1;
            for next in self.steps_from(elevation, cell as usize) {
                if Parts::has(&parts.sides[1 - side], next) {
                    met = true;
                    break;
                }
                if !Parts::has(&parts.sides[side], next) {
                    set(&mut parts.sides[side], next);
                    fronts[side].push_back(next as u32);
                }
            }
            side = 1 - side;
        }
        count_work(|w| {
            w.fills += 1;
            w.filled += filled;
        });
        met
    }

    /// Seconds for a walkable step from `from` into `to` at Tobler's speed `tobler` (from
    /// [`NavGrid::step_speed`]), given the trail factor of `to`.
    #[inline]
    fn seconds_at(
        &self,
        tobler: f64,
        (from, to): (usize, usize),
        dist_cells: f64,
        trail: f32,
    ) -> f32 {
        let run = dist_cells * self.cell_m;
        let surface = self.params.offtrail_factor
            + (1.0 - self.params.offtrail_factor) * f64::from(trail.clamp(0.0, 1.0));
        let speed = tobler * surface * f64::from(self.step_ground(from, to));
        (run / speed) as f32
    }

    /// [`NavGrid::step_speed`] for the step from `from` in direction `k` of [`D8`] to `to`, kept
    /// in `speeds` (a [`StepSpeeds`] table, or empty to work it out each time).
    #[inline]
    fn kept_speed(
        &self,
        speeds: &mut [f64],
        elevation: &[f32],
        (from, k, to): (usize, usize, usize),
        dist_cells: f64,
    ) -> Option<f64> {
        match speeds.get_mut(from * 8 + k) {
            Some(kept) => {
                if *kept == 0.0 {
                    *kept = self
                        .step_speed(elevation, from, to, dist_cells)
                        .unwrap_or(-1.0);
                }
                (*kept > 0.0).then_some(*kept)
            }
            None => self.step_speed(elevation, from, to, dist_cells),
        }
    }

    /// Seconds for the step from `from` in direction `k` of [`D8`] to `to` on `trail`, kept in
    /// `steps` (a [`StepSeconds`] table for that trail, or empty to work it out each time from
    /// [`NavGrid::kept_speed`]); `None` if the step cannot be walked.
    #[inline(always)]
    fn kept_seconds(
        &self,
        steps: &mut [f32],
        speeds: &mut [f64],
        elevation: &[f32],
        (from, k, to): (usize, usize, usize),
        dist_cells: f64,
        trail: &(impl Fn(usize) -> f32 + ?Sized),
    ) -> Option<f32> {
        match steps.get(from * 8 + k) {
            Some(&kept) if kept != 0.0 => (kept > 0.0 || kept.is_nan()).then_some(kept),
            Some(_) => {
                self.keep_seconds(steps, speeds, elevation, (from, k, to), dist_cells, trail)
            }
            None => self
                .kept_speed(speeds, elevation, (from, k, to), dist_cells)
                .map(|tobler| self.seconds_at(tobler, (from, to), dist_cells, trail(to))),
        }
    }

    /// Works out and keeps in `steps` ([`StepSeconds`]) each step out of `cell` not yet there,
    /// those off the grid as unwalkable.
    #[inline(never)]
    fn keep_steps_out(
        &self,
        steps: &mut [f32],
        speeds: &mut [f64],
        elevation: &[f32],
        cell: usize,
        trail: &(impl Fn(usize) -> f32 + ?Sized),
    ) {
        let (x, y) = ((cell % self.width) as i64, (cell / self.width) as i64);
        let (w, h) = (self.width as i64, self.height as i64);
        for (k, (&(dx, dy), dist)) in D8.iter().zip(D8_DIST).enumerate() {
            if steps[cell * 8 + k] != 0.0 {
                continue;
            }
            let (nx, ny) = (x + i64::from(dx), y + i64::from(dy));
            if nx < 0 || ny < 0 || nx >= w || ny >= h {
                steps[cell * 8 + k] = -1.0;
                continue;
            }
            let step = (cell, k, (ny * w + nx) as usize);
            let _ = self.keep_seconds(steps, speeds, elevation, step, dist, trail);
        }
    }

    /// [`NavGrid::kept_seconds`] for a step not yet in `steps`: worked out and kept.
    #[inline(never)]
    fn keep_seconds(
        &self,
        steps: &mut [f32],
        speeds: &mut [f64],
        elevation: &[f32],
        (from, k, to): (usize, usize, usize),
        dist_cells: f64,
        trail: &(impl Fn(usize) -> f32 + ?Sized),
    ) -> Option<f32> {
        let slot = from * 8 + k;
        let seconds = self
            .kept_speed(speeds, elevation, (from, k, to), dist_cells)
            .map(|tobler| self.seconds_at(tobler, (from, to), dist_cells, trail(to)));
        // Kept as it reads back: a time, or unwalkable (a time not above 0 is worked out again).
        match (steps.get_mut(slot), seconds) {
            (Some(kept), Some(s)) if s > 0.0 || s.is_nan() => *kept = s,
            (Some(kept), None) => *kept = -1.0,
            _ => {}
        }
        seconds
    }

    /// Runs `f` with the thread's [`StepSpeeds`] for this grid over `elevation`, or with no
    /// table on a grid too large for one or from inside another search.
    fn with_speeds<R>(&self, elevation: &[f32], f: impl FnOnce(&mut [f64]) -> R) -> R {
        let n = self.width * self.height;
        if n > DENSE_SCORES_MAX_CELLS || elevation.len() < n {
            return f(&mut []);
        }
        let mut f = Some(f);
        let kept = STEP_SPEEDS.with(|t| {
            t.try_borrow_mut().ok().map(|mut t| {
                t.ready(self, elevation);
                (f.take().expect("not yet run"))(&mut t.speed)
            })
        });
        match kept {
            Some(r) => r,
            None => (f.take().expect("not yet run"))(&mut []),
        }
    }

    /// Seconds to walk straight from `from` to `to` at `speed`, an underestimate of any route
    /// when `speed` is the fastest any step can be walked.
    #[inline]
    fn heuristic(&self, (fx, fy): (i64, i64), (tx, ty): (i64, i64), speed: f64) -> f32 {
        let (dx, dy) = ((fx - tx) as f64, (fy - ty) as f64);
        let dist = (dx.powi(2) + dy.powi(2)).sqrt() * self.cell_m;
        (dist / speed) as f32
    }

    /// The fastest route from `from` to `to` (A*). `trail` gives the trail factor (0–1) of a
    /// cell. The search expands at most `budget` cells.
    pub fn route(
        &self,
        elevation: &[f32],
        from: usize,
        to: usize,
        trail: &(impl Fn(usize) -> f32 + ?Sized),
        budget: usize,
    ) -> RouteResult {
        self.route_bounded(elevation, from, to, trail, 1.0, budget)
    }

    /// [`NavGrid::route`] when no cell's trail value exceeds `trail_max`: the search can then
    /// assume a lower top speed, which is still exact and expands far fewer cells (with no
    /// trails at all, walking is off-trail everywhere).
    pub fn route_bounded(
        &self,
        elevation: &[f32],
        from: usize,
        to: usize,
        trail: &(impl Fn(usize) -> f32 + ?Sized),
        trail_max: f32,
        budget: usize,
    ) -> RouteResult {
        self.route_with(elevation, (from, to), trail, trail_max, budget, None)
    }

    /// [`NavGrid::route_bounded`] from `from` to `to`, its search also bounded below by
    /// `landmarks` ([`NavGrid::landmarks`], built on the same `trail`) when given: the same
    /// fastest time, found expanding far fewer cells. Where two routes are equally fast, which
    /// one is found can differ with the bounds.
    pub fn route_with(
        &self,
        elevation: &[f32],
        (from, to): (usize, usize),
        trail: &(impl Fn(usize) -> f32 + ?Sized),
        trail_max: f32,
        budget: usize,
        landmarks: Option<&Landmarks>,
    ) -> RouteResult {
        let _searching = laps::within(SEARCHING);
        let search = (elevation, (from, to), trail_max, budget, landmarks);
        self.route_steps(search, trail, &mut [])
    }

    /// [`NavGrid::route_with`], keeping the seconds of each step it takes in `kept`
    /// ([`StepSeconds`], for this `trail`): the same route, found sooner where its steps were
    /// taken before.
    #[allow(clippy::too_many_arguments)]
    pub fn route_kept(
        &self,
        elevation: &[f32],
        (from, to): (usize, usize),
        trail: &(impl Fn(usize) -> f32 + ?Sized),
        trail_max: f32,
        budget: usize,
        landmarks: Option<&Landmarks>,
        kept: &mut StepSeconds,
    ) -> RouteResult {
        let _searching = laps::within(SEARCHING);
        let search = (elevation, (from, to), trail_max, budget, landmarks);
        self.route_steps(search, trail, self.kept_steps(kept, elevation))
    }

    /// `kept`'s table for this grid over `elevation`, or none on a grid too large for one.
    fn kept_steps<'a>(&self, kept: &'a mut StepSeconds, elevation: &[f32]) -> &'a mut [f32] {
        let n = self.width * self.height;
        if n <= DENSE_SCORES_MAX_CELLS && elevation.len() >= n {
            kept.ready(self, elevation)
        } else {
            &mut []
        }
    }

    /// [`NavGrid::route_with`], with a [`StepSeconds`] table or an empty one.
    #[allow(clippy::type_complexity)]
    fn route_steps(
        &self,
        (elevation, (from, to), trail_max, budget, landmarks): (
            &[f32],
            (usize, usize),
            f32,
            usize,
            Option<&Landmarks>,
        ),
        trail: &(impl Fn(usize) -> f32 + ?Sized),
        steps: &mut [f32],
    ) -> RouteResult {
        let p = &self.params;
        let fastest = p.top_speed_ms()
            * (p.offtrail_factor
                + (1.0 - p.offtrail_factor) * f64::from(trail_max.clamp(0.0, 1.0)));
        let n = self.width * self.height;
        if from >= n || to >= n || !self.walkable(to) {
            return RouteResult::Unreachable;
        }
        if from == to {
            return RouteResult::Found(Route {
                cells: vec![from as u32],
                seconds: vec![0.0],
            });
        }
        // The search is compiled for each kind of score table and trail, so that their look-ups
        // are inlined into its inner loop.
        self.with_speeds(elevation, |speeds| {
            let landmarks = landmarks.filter(|l| l.cells == n);
            let search = (elevation, from, to, fastest, budget, landmarks);
            if n <= DENSE_SCORES_MAX_CELLS {
                // A search started from inside another on this thread (none does today) gets
                // its own arrays.
                let shared = DENSE_SCORES.with(|d| {
                    d.try_borrow_mut().ok().map(|mut d| {
                        d.begin(n);
                        self.search(search, trail, &mut *d, speeds, steps)
                    })
                });
                if let Some(found) = shared {
                    return found;
                }
                let mut own = DenseScores::default();
                own.begin(n);
                return self.search(search, trail, &mut own, speeds, steps);
            }
            self.search(search, trail, &mut FastMap::default(), speeds, steps)
        })
    }

    /// The A* search of [`NavGrid::route_bounded`], keeping its scores in `best` and Tobler's
    /// speeds in `speeds` ([`NavGrid::kept_speed`]).
    fn search(
        &self,
        (elevation, from, to, fastest, budget, landmarks): (
            &[f32],
            usize,
            usize,
            f64,
            usize,
            Option<&Landmarks>,
        ),
        trail: &(impl Fn(usize) -> f32 + ?Sized),
        best: &mut impl Scores,
        speeds: &mut [f64],
        steps: &mut [f32],
    ) -> RouteResult {
        let (w, h) = (self.width as i64, self.height as i64);
        let cut_off = |expanded: usize| {
            count_searched(expanded);
            count_work(|w| w.cut_off += 1);
            RouteResult::Unreachable
        };
        // Ends already found to lie in parts that do not join need no search.
        if self.ask_joined(elevation, (from, to), false) == Some(false) {
            return cut_off(0);
        }
        // The least time from a cell to `to`: the straight line at the top speed, or what the
        // landmarks show, whichever is more.
        let target = landmarks.and_then(|l| Some((l, Landmarks::aim(l.at(to)?))));
        let (tx, ty) = ((to % self.width) as i64, (to / self.width) as i64);
        let bound = |x: i64, y: i64| {
            let line = self.heuristic((x, y), (tx, ty), fastest);
            match target
                .as_ref()
                .and_then(|(l, aim)| Some((l.at_xy(x, y)?, aim)))
            {
                Some((v, aim)) => line.max(Landmarks::bound(v, aim)),
                None => line,
            }
        };
        let mut open = BinaryHeap::new();
        best.set(from as u32, 0.0, u32::MAX);
        let (fx, fy) = ((from % self.width) as i64, (from / self.width) as i64);
        open.push(Open::new(bound(fx, fy), 0.0, from as u32));
        let mut expanded = 0usize;
        while let Some(next) = open.pop() {
            let (g, cell) = (next.g(), next.cell());
            let i = cell as usize;
            if best.get(cell).is_some_and(|(bg, _)| g > bg) {
                continue;
            }
            if i == to {
                count_searched(expanded);
                return RouteResult::Found(reconstruct(best, from, to));
            }
            expanded += 1;
            if expanded > budget {
                count_searched(expanded);
                count_work(|w| w.gave_up += 1);
                return RouteResult::BudgetExhausted;
            }
            if expanded == ASK_JOINED_AFTER && !self.joined(elevation, from, to) {
                return cut_off(expanded);
            }
            let (x, y) = ((i % self.width) as i64, (i / self.width) as i64);
            // The steps out of the cell, all worked out and kept at its first expansion; off the
            // grid, as unwalkable.
            let row: Option<[f32; 8]> = if steps.is_empty() {
                None
            } else {
                if steps[i * 8..i * 8 + 8].contains(&0.0) {
                    self.keep_steps_out(steps, speeds, elevation, i, trail);
                }
                let mut out = [0.0; 8];
                out.copy_from_slice(&steps[i * 8..i * 8 + 8]);
                Some(out)
            };
            for (k, (&(dx, dy), dist)) in D8.iter().zip(D8_DIST).enumerate() {
                let (nx, ny) = (x + i64::from(dx), y + i64::from(dy));
                let seconds = match row {
                    // A time (NaN reads as one, as worked out), or none.
                    Some(row) if row[k] > 0.0 || row[k].is_nan() => row[k],
                    Some(row) if row[k] < 0.0 => continue,
                    _ => {
                        if nx < 0 || ny < 0 || nx >= w || ny >= h {
                            continue;
                        }
                        let step = (i, k, (ny * w + nx) as usize);
                        let kept = self.kept_seconds(steps, speeds, elevation, step, dist, trail);
                        let Some(seconds) = kept else {
                            continue;
                        };
                        seconds
                    }
                };
                let j = (ny * w + nx) as usize;
                let ng = g + seconds;
                let better = best.get(j as u32).is_none_or(|(bg, _)| ng < bg);
                if better {
                    best.set(j as u32, ng, cell);
                    let f = ng + bound(nx, ny);
                    // A cell the landmarks show cannot reach `to` is not worth a visit.
                    if f.is_finite() {
                        open.push(Open::new(f, ng, j as u32));
                    }
                }
            }
        }
        count_searched(expanded);
        RouteResult::Unreachable
    }

    /// Lower bounds on walking times for route searches on `trail` between cells of `area`
    /// (research 01-08 §2A, "ALT"): the fastest times from and to [`LANDMARKS`] cells round its
    /// edge, to and from each of its cells. `area` is the north-west and south-east corner cells,
    /// clipped to the grid. Each landmark's two searches go out until every walkable cell of
    /// the area is reached, or as far as walking three times across it takes. They bound searches
    /// on this grid and on any whose steps are nowhere faster; laid on
    /// [`NavGrid::fastest_ground`], they hold until the paths are surveyed again or a deck opens.
    pub fn landmarks(
        &self,
        elevation: &[f32],
        trail: &(impl Fn(usize) -> f32 + Sync + ?Sized),
        area: ((usize, usize), (usize, usize)),
    ) -> Landmarks {
        count_work(|w| w.landmark_builds += 1);
        let n = self.width * self.height;
        let ((x0, y0), (x1, y1)) = self.clip(area);
        let (w, h) = (x1 - x0 + 1, y1 - y0 + 1);
        let sites = self.landmark_cells((x0, y0), (x1, y1));
        let k = sites.len();
        let mut seconds = vec![f32::INFINITY; w * h * 2 * k];
        let cap = self.landmark_cap(w, h);
        let jobs: Vec<(usize, bool)> = sites
            .iter()
            .flat_map(|&site| [(site, false), (site, true)])
            .collect();
        let threads = std::thread::available_parallelism()
            .map_or(1, |t| t.get())
            .clamp(1, LANDMARK_THREADS)
            .min(jobs.len());
        // Every step the searches can take, worked out once for all of them.
        let reach = self.landmark_reach(((x0, y0), (x1, y1)));
        let costs = self.step_costs(elevation, trail, reach, threads);
        let standing = (y0..=y1)
            .flat_map(|y| (x0..=x1).map(move |x| y * self.width + x))
            .filter(|&c| self.walkable(c))
            .count();
        // The searches run side by side, each the same whichever thread runs it, and each written
        // into the one table as it ends, so that a thread needs room for one at a time.
        let next = std::sync::atomic::AtomicUsize::new(0);
        let table = std::sync::Mutex::new(&mut seconds);
        std::thread::scope(|scope| {
            for _ in 0..threads {
                scope.spawn(|| {
                    let mut scratch = FillScratch {
                        seconds: vec![f32::INFINITY; costs.w * costs.h],
                        done: vec![false; costs.w * costs.h],
                    };
                    loop {
                        // Job j is landmark j / 2, from it (even) or to it (odd).
                        let j = next.fetch_add(1, Ordering::Relaxed);
                        let Some(&job) = jobs.get(j) else {
                            break;
                        };
                        let area = (x0, y0, w, h);
                        let stopped =
                            self.fill_area(job, (area, standing), cap, &costs, &mut scratch);
                        let mut table = table
                            .lock()
                            .unwrap_or_else(std::sync::PoisonError::into_inner);
                        for y in 0..h {
                            let row = (y0 + y - costs.y0) * costs.w + (x0 - costs.x0);
                            for x in 0..w {
                                let l = row + x;
                                table[(y * w + x) * 2 * k + j] = if scratch.done[l] {
                                    scratch.seconds[l]
                                } else if let Some(at_least) = stopped
                                    && self.walkable((y0 + y) * self.width + x0 + x)
                                {
                                    // Stopped at the cap: it takes at least that long.
                                    -at_least
                                } else {
                                    f32::INFINITY
                                };
                            }
                        }
                    }
                });
            }
        });
        Landmarks {
            cells: n,
            map_width: self.width,
            x0,
            y0,
            w,
            h,
            count: k,
            seconds,
        }
    }

    /// `area` clipped to the grid, as [`NavGrid::landmarks`] reads it.
    fn clip(&self, area: ((usize, usize), (usize, usize))) -> ((usize, usize), (usize, usize)) {
        let ((ax, ay), (bx, by)) = area;
        let (x0, y0) = (ax.min(self.width - 1), ay.min(self.height - 1));
        let (x1, y1) = (bx.clamp(x0, self.width - 1), by.clamp(y0, self.height - 1));
        ((x0, y0), (x1, y1))
    }

    /// How far landmarks' searches over an area of `w` × `h` cells go: as far as walking three
    /// times across it off the trails takes, seconds.
    fn landmark_cap(&self, w: usize, h: usize) -> f32 {
        let across = (w as f64).hypot(h as f64) * self.cell_m;
        let slow = self.params.tobler_ms(0.0) * self.params.offtrail_factor;
        (3.0 * across / slow.max(1e-6)) as f32
    }

    /// The cells landmarks over `area` ([`NavGrid::landmarks`]) read, as the north-west and
    /// south-east corner cells of a box: their searches stop at their cap, and no step is faster
    /// than the top speed, so nothing outside the box changes them (M10a slice DO). A step reads
    /// the cells diagonally beside it, so the box has a cell more.
    pub fn landmark_reach(
        &self,
        area: ((usize, usize), (usize, usize)),
    ) -> ((usize, usize), (usize, usize)) {
        let ((x0, y0), (x1, y1)) = self.clip(area);
        let cap = f64::from(self.landmark_cap(x1 - x0 + 1, y1 - y0 + 1));
        let r = (cap * self.params.top_speed_ms() / self.cell_m).ceil();
        let r = if r.is_finite() && r < (self.width.max(self.height) as f64) {
            r as usize + 2
        } else {
            self.width.max(self.height)
        };
        (
            (x0.saturating_sub(r), y0.saturating_sub(r)),
            ((x1 + r).min(self.width - 1), (y1 + r).min(self.height - 1)),
        )
    }

    /// A digest of what walking reads in each square of `tile` × `tile` cells, row by row: each
    /// cell's ground, height and `trail` factor (M10a slice DO). Where two grids' digests of a
    /// square agree, walking costs within it are the same on both.
    pub fn tile_digests(
        &self,
        tile: usize,
        elevation: &[f32],
        trail: &dyn Fn(usize) -> f32,
    ) -> Vec<u64> {
        let _comparing = laps::within("ways: ground compared");
        let tile = tile.max(1);
        let (tx, ty) = (self.width.div_ceil(tile), self.height.div_ceil(tile));
        let mut out = vec![0xcbf2_9ce4_8422_2325u64; tx * ty];
        for y in 0..self.height {
            let row = (y / tile) * tx;
            for x in 0..self.width {
                let c = y * self.width + x;
                let d = &mut out[row + x / tile];
                for v in [
                    self.ground[c].to_bits(),
                    elevation.get(c).map_or(0, |e| e.to_bits()),
                    trail(c).to_bits(),
                ] {
                    *d ^= u64::from(v);
                    *d = d.wrapping_mul(0x0100_0000_01b3);
                }
            }
        }
        out
    }

    /// Where the landmarks stand: for each corner of the area and the middle of each side, the
    /// walkable cell of the area nearest it (the least index among equals), each once.
    /// The area's cells are read once, each walkable one weighed against every corner and middle
    /// in that pass (an exact cut, ADR-0028 §1): each nearest is the least of distinct keys, the
    /// same whichever order the cells come in, as [`NavGrid::landmark_cells_by_scans`] finds it
    /// with a scan of the area for each.
    fn landmark_cells(&self, (x0, y0): (usize, usize), (x1, y1): (usize, usize)) -> Vec<usize> {
        let anchors = Self::landmark_anchors((x0, y0), (x1, y1));
        let mut nearest: [Option<(i64, usize)>; 8] = [None; 8];
        for y in y0..=y1 {
            for x in x0..=x1 {
                let c = y * self.width + x;
                if !self.walkable(c) {
                    continue;
                }
                for (best, &(ax, ay)) in nearest.iter_mut().zip(&anchors) {
                    let key = (
                        (x as i64 - ax as i64).pow(2) + (y as i64 - ay as i64).pow(2),
                        c,
                    );
                    if best.is_none_or(|b| key < b) {
                        *best = Some(key);
                    }
                }
            }
        }
        let mut out: Vec<usize> = Vec::new();
        for (_, c) in nearest.into_iter().flatten() {
            if !out.contains(&c) {
                out.push(c);
            }
        }
        debug_assert_eq!(out, self.landmark_cells_by_scans((x0, y0), (x1, y1)));
        out
    }

    /// The corners of an area and the middles of its sides, in the order landmarks stand at them.
    fn landmark_anchors((x0, y0): (usize, usize), (x1, y1): (usize, usize)) -> [(usize, usize); 8] {
        let (mx, my) = ((x0 + x1) / 2, (y0 + y1) / 2);
        [
            (x0, y0),
            (mx, y0),
            (x1, y0),
            (x1, my),
            (x1, y1),
            (mx, y1),
            (x0, y1),
            (x0, my),
        ]
    }

    /// [`NavGrid::landmark_cells`] by a scan of the whole area for each corner and middle: what
    /// the one pass is checked against.
    fn landmark_cells_by_scans(
        &self,
        (x0, y0): (usize, usize),
        (x1, y1): (usize, usize),
    ) -> Vec<usize> {
        let anchors = Self::landmark_anchors((x0, y0), (x1, y1));
        let mut out: Vec<usize> = Vec::new();
        for (ax, ay) in anchors {
            let nearest = (y0..=y1)
                .flat_map(|y| (x0..=x1).map(move |x| (x, y)))
                .map(|(x, y)| y * self.width + x)
                .filter(|&c| self.walkable(c))
                .min_by_key(|&c| {
                    let (x, y) = ((c % self.width) as i64, (c / self.width) as i64);
                    ((x - ax as i64).pow(2) + (y - ay as i64).pow(2), c)
                });
            if let Some(c) = nearest
                && !out.contains(&c)
            {
                out.push(c);
            }
        }
        out
    }

    /// The seconds of every step out of each cell of the box `reach` (its north-west and
    /// south-east corner cells), as [`NavGrid::seconds_at`] gives them on `trail`: worked out
    /// once, on up to `threads` threads, for the landmarks' searches, which would otherwise
    /// each work out the same steps again.
    fn step_costs(
        &self,
        elevation: &[f32],
        trail: &(impl Fn(usize) -> f32 + Sync + ?Sized),
        ((x0, y0), (x1, y1)): ((usize, usize), (usize, usize)),
        threads: usize,
    ) -> StepCosts {
        let (w, h) = (x1 - x0 + 1, y1 - y0 + 1);
        let mut costs = StepCosts {
            x0,
            y0,
            w,
            h,
            seconds: vec![0.0; w * h * 8],
            walkable: vec![0; w * h],
        };
        let rows = h.div_ceil(threads.max(1)).max(1);
        std::thread::scope(|scope| {
            for (band, (seconds, walkable)) in costs
                .seconds
                .chunks_mut(rows * w * 8)
                .zip(costs.walkable.chunks_mut(rows * w))
                .enumerate()
            {
                scope.spawn(move || {
                    for (l, ways) in walkable.iter_mut().enumerate() {
                        let (lx, ly) = (l % w, band * rows + l / w);
                        let (x, y) = ((x0 + lx) as i64, (y0 + ly) as i64);
                        let a = y as usize * self.width + x as usize;
                        for (k, (&(dx, dy), dist)) in D8.iter().zip(D8_DIST).enumerate() {
                            let (nx, ny) = (x + i64::from(dx), y + i64::from(dy));
                            if nx < 0
                                || ny < 0
                                || nx >= self.width as i64
                                || ny >= self.height as i64
                            {
                                continue;
                            }
                            let b = ny as usize * self.width + nx as usize;
                            if let Some(tobler) = self.step_speed(elevation, a, b, dist) {
                                seconds[l * 8 + k] =
                                    self.seconds_at(tobler, (a, b), dist, trail(b));
                                *ways |= 1 << k;
                            }
                        }
                    }
                });
            }
        });
        costs
    }

    /// Fastest times from `source` to each cell of `area` (its corner and size, `standing` of its
    /// cells walkable), or with `reverse` from each to `source`, left in `scratch`; Dijkstra over
    /// the box of `costs`, until every walkable cell of the area has its time or the times reach
    /// `cap`. Gives the time it stopped at if the cap ended it: every walkable cell not `done`
    /// then takes at least that long. If it does not, a cell not `done` has no way, or cannot be
    /// walked and was not looked for.
    fn fill_area(
        &self,
        (source, reverse): (usize, bool),
        ((x0, y0, aw, ah), standing): ((usize, usize, usize, usize), usize),
        cap: f32,
        costs: &StepCosts,
        scratch: &mut FillScratch,
    ) -> Option<f32> {
        let FillScratch { seconds, done } = scratch;
        seconds.fill(f32::INFINITY);
        done.fill(false);
        let (bw, bh) = (costs.w, costs.h);
        let local = |x: usize, y: usize| (y - costs.y0) * bw + (x - costs.x0);
        let mut left = standing;
        let key = |g: f32, cell: u32| Reverse((u64::from(g.to_bits()) << 32) | u64::from(cell));
        let mut open = BinaryHeap::new();
        seconds[local(source % self.width, source / self.width)] = 0.0;
        open.push(key(0.0, source as u32));
        while let Some(Reverse(packed)) = open.pop() {
            let (g, i) = (
                f32::from_bits((packed >> 32) as u32),
                packed as u32 as usize,
            );
            let (x, y) = (i % self.width, i / self.width);
            let l = local(x, y);
            if done[l] || g > seconds[l] {
                continue;
            }
            if g > cap {
                return Some(g);
            }
            done[l] = true;
            // In reverse a cell people cannot walk is reached too, as where a walk might start;
            // only walkable cells are waited for.
            if x >= x0 && y >= y0 && x < x0 + aw && y < y0 + ah && self.walkable(i) {
                left -= 1;
                if left == 0 {
                    return None;
                }
            }
            for (k, &(dx, dy)) in D8.iter().enumerate() {
                // Beside the box in cells of it: beyond it lies only the map's edge, as no step
                // is faster than the top speed and the searches stop at their cap
                // ([`NavGrid::landmark_reach`]).
                let (lx, ly) = (
                    (x - costs.x0).wrapping_add_signed(dx as isize),
                    (y - costs.y0).wrapping_add_signed(dy as isize),
                );
                if lx >= bw || ly >= bh {
                    debug_assert!(
                        (x as i64 + i64::from(dx)) as usize >= self.width
                            || (y as i64 + i64::from(dy)) as usize >= self.height,
                        "a landmark search left the ground it reads"
                    );
                    continue;
                }
                let m = ly * bw + lx;
                if done[m] {
                    continue;
                }
                // Forward, the step from this cell to that one; in reverse, back from that one.
                let (from, d) = if reverse { (m, (k + 4) % 8) } else { (l, k) };
                if costs.walkable[from] & (1 << d) == 0 {
                    continue;
                }
                let ng = g + costs.seconds[from * 8 + d];
                if ng < seconds[m] {
                    seconds[m] = ng;
                    open.push(key(
                        ng,
                        ((ly + costs.y0) * self.width + lx + costs.x0) as u32,
                    ));
                }
            }
        }
        None
    }

    /// Fastest travel times from `from` to every cell reachable within `max_seconds` (Dijkstra).
    pub fn travel_field(
        &self,
        elevation: &[f32],
        from: usize,
        max_seconds: f32,
        trail: &dyn Fn(usize) -> f32,
    ) -> TravelField {
        let _filling = laps::within("ways: walking fields");
        self.travel_field_untrimmed(elevation, from, max_seconds, trail)
            .trimmed()
    }

    /// [`NavGrid::travel_field`] over the whole box the limit could reach at the top speed, as it
    /// is worked out.
    fn travel_field_untrimmed(
        &self,
        elevation: &[f32],
        from: usize,
        max_seconds: f32,
        trail: &dyn Fn(usize) -> f32,
    ) -> TravelField {
        if from >= self.width * self.height {
            return TravelField::default();
        }
        // No cell beyond what the top speed reaches in the limit can be reached.
        let radius = (f64::from(max_seconds) * self.params.top_speed_ms() / self.cell_m).ceil();
        let r = if radius.is_finite() && radius < (self.width.max(self.height) as f64) {
            radius as usize + 1
        } else {
            self.width.max(self.height)
        };
        let (fx, fy) = (from % self.width, from / self.width);
        let (x0, y0) = (fx.saturating_sub(r), fy.saturating_sub(r));
        let (x1, y1) = ((fx + r).min(self.width - 1), (fy + r).min(self.height - 1));
        let mut field = TravelField {
            map_width: self.width,
            x0,
            y0,
            w: x1 - x0 + 1,
            h: y1 - y0 + 1,
            seconds: Vec::new(),
            reached: Vec::new(),
        };
        field.seconds = vec![f32::INFINITY; field.w * field.h];
        self.with_speeds(elevation, |speeds| {
            self.fill_field(elevation, from, max_seconds, trail, &mut field, speeds);
        });
        field
    }

    /// The Dijkstra search of [`NavGrid::travel_field`] over `field`'s box, keeping Tobler's
    /// speeds in `speeds` ([`NavGrid::kept_speed`]).
    fn fill_field(
        &self,
        elevation: &[f32],
        from: usize,
        max_seconds: f32,
        trail: &dyn Fn(usize) -> f32,
        field: &mut TravelField,
        speeds: &mut [f64],
    ) {
        let (x0, y0, bw) = (field.x0, field.y0, field.w);
        let (x1, y1) = (x0 + field.w - 1, y0 + field.h - 1);
        let (fx, fy) = (from % self.width, from / self.width);
        // Each cell's trail factor, asked once.
        let mut trails = vec![f32::NAN; bw * field.h];
        // Cells whose time is final: none is reached sooner from a cell reached later.
        let mut done = vec![false; bw * field.h];
        // Cells to visit, nearest first and then by index, packed into one integer: times are
        // never negative, so their bits order as the times do.
        let key = |g: f32, cell: u32| Reverse((u64::from(g.to_bits()) << 32) | u64::from(cell));
        let mut open = BinaryHeap::new();
        field.seconds[(fy - y0) * bw + (fx - x0)] = 0.0;
        open.push(key(0.0, from as u32));
        while let Some(Reverse(k)) = open.pop() {
            let (g, cell) = (f32::from_bits((k >> 32) as u32), k as u32);
            let i = cell as usize;
            let (x, y) = (i % self.width, i / self.width);
            let si = (y - y0) * bw + (x - x0);
            if g > field.seconds[si] {
                continue;
            }
            done[si] = true;
            field.reached.push(cell);
            for (d, (&(dx, dy), dist)) in D8.iter().zip(D8_DIST).enumerate() {
                let (nx, ny) = (x as i64 + i64::from(dx), y as i64 + i64::from(dy));
                if nx < x0 as i64 || ny < y0 as i64 || nx > x1 as i64 || ny > y1 as i64 {
                    continue;
                }
                let (nx, ny) = (nx as usize, ny as usize);
                let j = ny * self.width + nx;
                let sj = (ny - y0) * bw + (nx - x0);
                // Every step takes some time, so a cell already final is no sooner from here.
                if done[sj] {
                    continue;
                }
                let Some(tobler) = self.kept_speed(speeds, elevation, (i, d, j), dist) else {
                    continue;
                };
                if trails[sj].is_nan() {
                    trails[sj] = trail(j);
                }
                let ng = g + self.seconds_at(tobler, (i, j), dist, trails[sj]);
                if ng > max_seconds || ng >= field.seconds[sj] {
                    continue;
                }
                field.seconds[sj] = ng;
                open.push(key(ng, j as u32));
            }
        }
    }

    /// Ground height at a point, metres: bilinear between cell centres.
    fn height_at(&self, elevation: &[f32], (x, y): (f32, f32)) -> f64 {
        let c = self.cell_m as f32;
        let (u, v) = (x / c - 0.5, y / c - 0.5);
        let (max_x, max_y) = ((self.width - 1) as f32, (self.height - 1) as f32);
        let (u, v) = (u.clamp(0.0, max_x), v.clamp(0.0, max_y));
        let (x0, y0) = (u.floor() as usize, v.floor() as usize);
        let (x1, y1) = ((x0 + 1).min(self.width - 1), (y0 + 1).min(self.height - 1));
        let (fx, fy) = (f64::from(u - x0 as f32), f64::from(v - y0 as f32));
        let z = |x: usize, y: usize| f64::from(elevation[y * self.width + x]);
        let top = z(x0, y0) * (1.0 - fx) + z(x1, y0) * fx;
        let bottom = z(x0, y1) * (1.0 - fx) + z(x1, y1) * fx;
        top * (1.0 - fy) + bottom * fy
    }

    /// Seconds to walk in a straight line from `a` to `b` (metres) at the standard speed, the
    /// ground sampled every half cell; `None` if the line crosses ground that cannot be walked or
    /// a step too steep.
    pub fn segment_seconds(
        &self,
        elevation: &[f32],
        a: (f32, f32),
        b: (f32, f32),
        trail: &dyn Fn(usize) -> f32,
    ) -> Option<f32> {
        let p = &self.params;
        let len = f64::from(((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt());
        if len == 0.0 {
            return Some(0.0);
        }
        let steps = (len / (self.cell_m * 0.5)).ceil().max(1.0) as u32;
        let run = len / f64::from(steps);
        let mut prev = a;
        let mut z_prev = self.height_at(elevation, a);
        let mut total = 0.0f64;
        let mut prev_cell: Option<usize> = None;
        for s in 1..=steps {
            let t = s as f32 / steps as f32;
            let q = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            let mid = ((prev.0 + q.0) * 0.5, (prev.1 + q.1) * 0.5);
            let (cx, cy) = (
                (mid.0 / self.cell_m as f32).floor(),
                (mid.1 / self.cell_m as f32).floor(),
            );
            if cx < 0.0 || cy < 0.0 || cx >= self.width as f32 || cy >= self.height as f32 {
                return None;
            }
            let cell = cy as usize * self.width + cx as usize;
            // Into a cell beside the last, by its corner too: the better of the two cells there.
            let ground = f64::from(match prev_cell {
                Some(last) if last != cell => self.step_ground(last, cell),
                _ => self.ground[cell],
            });
            if ground <= 0.0 {
                return None;
            }
            prev_cell = Some(cell);
            let z = self.height_at(elevation, q);
            let slope = (z - z_prev) / run;
            if slope.abs() > p.max_slope {
                return None;
            }
            let surface = p.offtrail_factor
                + (1.0 - p.offtrail_factor) * f64::from(trail(cell).clamp(0.0, 1.0));
            total += run / (p.tobler_ms(slope) * surface * ground);
            prev = q;
            z_prev = z;
        }
        Some(total as f32)
    }

    /// The route as a polyline in metres with the seconds from the start at each vertex, pulled
    /// straight wherever a straight line is walkable and no slower than the route it replaces.
    /// A grid route steps only along eight directions; people walk straight across open ground and
    /// keep to the route only where it pays (a trail, a ford, a way round a slope).
    pub fn straighten(
        &self,
        elevation: &[f32],
        route: &Route,
        trail: &dyn Fn(usize) -> f32,
    ) -> (Vec<(f32, f32)>, Vec<f32>) {
        let _drawing = laps::within("ways: drawn straight");
        let c = self.cell_m as f32;
        let w = self.width;
        let centre = |i: u32| {
            let i = i as usize;
            (((i % w) as f32 + 0.5) * c, ((i / w) as f32 + 0.5) * c)
        };
        let n = route.cells.len();
        if n <= 2 {
            let pts = route.cells.iter().map(|&i| centre(i)).collect();
            return (pts, route.seconds.clone());
        }
        let mut pts = vec![centre(route.cells[0])];
        let mut secs = vec![0.0f32];
        let mut i = 0usize;
        // A straight line must not be slower than the route by more than rounding.
        let ok = |i: usize, j: usize| -> Option<f32> {
            let s = self.segment_seconds(
                elevation,
                centre(route.cells[i]),
                centre(route.cells[j]),
                trail,
            )?;
            let along = route.seconds[j] - route.seconds[i];
            (s <= along * 1.0001 + 1e-3).then_some(s)
        };
        while i < n - 1 {
            // The farthest vertex a straight line reaches: grow the step while lines hold, then
            // narrow down between the last that held and the first that did not.
            let mut good = i + 1;
            let mut good_s = route.seconds[i + 1] - route.seconds[i];
            let mut step = 2;
            let mut bad = None;
            while good < n - 1 {
                let j = (i + step).min(n - 1);
                match ok(i, j) {
                    Some(s) => {
                        good = j;
                        good_s = s;
                        step *= 2;
                    }
                    None => {
                        bad = Some(j);
                        break;
                    }
                }
            }
            if let Some(mut hi) = bad {
                let mut lo = good;
                while hi - lo > 1 {
                    let mid = (lo + hi) / 2;
                    match ok(i, mid) {
                        Some(s) => {
                            lo = mid;
                            good = mid;
                            good_s = s;
                        }
                        None => hi = mid,
                    }
                }
            }
            pts.push(centre(route.cells[good]));
            secs.push(secs.last().copied().unwrap_or(0.0) + good_s);
            i = good;
        }
        (pts, secs)
    }

    /// The route as a polyline of cell centres in metres, simplified to within `tolerance_m`,
    /// with the seconds from the start at each kept vertex.
    pub fn polyline(&self, route: &Route, tolerance_m: f32) -> (Vec<(f32, f32)>, Vec<f32>) {
        let c = self.cell_m as f32;
        let w = self.width;
        let points: Vec<(f32, f32)> = route
            .cells
            .iter()
            .map(|&i| {
                let i = i as usize;
                (((i % w) as f32 + 0.5) * c, ((i / w) as f32 + 0.5) * c)
            })
            .collect();
        let keep = simplify_indices(&points, tolerance_m);
        let pts = keep.iter().map(|&k| points[k]).collect();
        let secs = keep.iter().map(|&k| route.seconds[k]).collect();
        (pts, secs)
    }
}

fn reconstruct(best: &dyn Scores, from: usize, to: usize) -> Route {
    let mut cells = Vec::new();
    let mut seconds = Vec::new();
    let mut cur = to as u32;
    while let Some((g, parent)) = best.get(cur) {
        cells.push(cur);
        seconds.push(g);
        if cur as usize == from || parent == u32::MAX {
            break;
        }
        cur = parent;
    }
    cells.reverse();
    seconds.reverse();
    Route { cells, seconds }
}

/// Indices of the points kept by Douglas–Peucker simplification (always the first and last).
pub fn simplify_indices(points: &[(f32, f32)], tolerance: f32) -> Vec<usize> {
    if points.len() <= 2 {
        return (0..points.len()).collect();
    }
    let mut keep = vec![false; points.len()];
    keep[0] = true;
    keep[points.len() - 1] = true;
    let mut stack = vec![(0usize, points.len() - 1)];
    while let Some((a, b)) = stack.pop() {
        if b <= a + 1 {
            continue;
        }
        let (mut worst, mut worst_d) = (a, 0.0f32);
        for (k, &p) in points.iter().enumerate().take(b).skip(a + 1) {
            let d = segment_distance(p, points[a], points[b]);
            if d > worst_d {
                worst = k;
                worst_d = d;
            }
        }
        if worst_d > tolerance {
            keep[worst] = true;
            stack.push((a, worst));
            stack.push((worst, b));
        }
    }
    keep.iter()
        .enumerate()
        .filter_map(|(i, &k)| k.then_some(i))
        .collect()
}

fn segment_distance(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len2 = dx * dx + dy * dy;
    if len2 == 0.0 {
        return ((p.0 - a.0).powi(2) + (p.1 - a.1).powi(2)).sqrt();
    }
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len2).clamp(0.0, 1.0);
    let (cx, cy) = (a.0 + t * dx, a.1 + t * dy);
    ((p.0 - cx).powi(2) + (p.1 - cy).powi(2)).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Climate, RiverReach, Terminus, WATER_LAND};
    use civ_core::Rng64;

    pub(crate) fn params() -> NavParams {
        NavParams {
            top_speed_kmh: 6.0,
            slope_sensitivity: 3.5,
            best_slope_offset: 0.05,
            offtrail_factor: 0.6,
            wading_factor: 0.25,
            ford_max_discharge_m3s: 2.0,
            max_slope: 1.0,
            climb_factor: 0.05,
        }
    }

    fn flat(w: u32, h: u32) -> WorldMap {
        let n = (w * h) as usize;
        WorldMap {
            width: w,
            height: h,
            cell_size_m: 8.0,
            sea_level_m: 0.0,
            elevation: vec![100.0; n],
            receivers: vec![8; n],
            water: vec![WATER_LAND; n],
            lake_id: vec![0; n],
            lakes: Vec::new(),
            reaches: Vec::new(),
            inflows: Vec::new(),
            climate: Climate {
                precipitation_mm_per_yr: 800.0,
                evapotranspiration_mm_per_yr: 500.0,
                lake_evaporation_mm_per_yr: 900.0,
            },
            drainage_area_m2: vec![64.0; n],
        }
    }

    fn found(r: RouteResult) -> Route {
        match r {
            RouteResult::Found(route) => route,
            other => panic!("expected a route, got {other:?}"),
        }
    }

    #[test]
    fn tobler_is_fastest_slightly_downhill() {
        let p = params();
        assert!((p.tobler_ms(-0.05) - 6.0 / 3.6).abs() < 1e-9);
        assert!(
            (p.tobler_ms(0.0) * 3.6 - 5.04).abs() < 0.01,
            "about 5 km/h on the flat"
        );
        assert!(p.tobler_ms(0.3) < p.tobler_ms(0.0));
        assert!(p.tobler_ms(-0.3) < p.tobler_ms(-0.05));
    }

    #[test]
    fn a_flat_straight_walk_takes_distance_over_speed() {
        let map = flat(64, 64);
        let nav = NavGrid::new(&map, params());
        let off = |_| 0.0;
        let route = found(nav.route(&map.elevation, 0, 40, &off, 100_000));
        let metres = 40.0 * 8.0;
        let expected = metres / (params().tobler_ms(0.0) * 0.6);
        assert!((f64::from(route.total_seconds()) - expected).abs() < 0.01 * expected);
        assert_eq!(route.cells.first(), Some(&0));
        assert_eq!(route.cells.last(), Some(&40));
        assert!(route.seconds.windows(2).all(|w| w[1] > w[0]));
    }

    #[test]
    fn a_thread_counts_the_tables_its_own_searches_hold() {
        // Threads of their own: another test may have searched on this one.
        let tables = |side: u32, fill: bool| {
            std::thread::spawn(move || {
                let map = flat(side, side);
                let nav = NavGrid::new(&map, params());
                let before = search_tables_heap_bytes();
                found(nav.route(&map.elevation, 0, 40, &|_| 0.0, 100_000));
                let routed = search_tables_heap_bytes();
                if fill {
                    assert!(nav.joined(&map.elevation, 0, 40));
                }
                (before, routed, search_tables_heap_bytes())
            })
            .join()
            .expect("searches")
        };
        let cells = 64 * 64;
        let (before, routed, filled) = tables(64, true);
        assert_eq!(before, 0, "nothing until it searches");
        assert_eq!(routed, 76 * cells, "a time and way back, and eight speeds");
        assert!(filled >= routed + 2 * cells / 8, "both sides of the fill");
        assert!(filled <= routed + cells, "a few bits a cell");
        // A table for each cell, whatever part of the ground was walked.
        assert_eq!(tables(128, false).1, 4 * routed);
    }

    #[test]
    fn trails_are_faster_but_never_beat_the_top_speed() {
        let map = flat(64, 64);
        let nav = NavGrid::new(&map, params());
        let off = nav.route(&map.elevation, 0, 40, &|_| 0.0, 100_000);
        let on = nav.route(&map.elevation, 0, 40, &|_| 1.0, 100_000);
        let (off, on) = (found(off), found(on));
        assert!(on.total_seconds() < off.total_seconds());
        let metres = 40.0 * 8.0;
        assert!(f64::from(on.total_seconds()) >= metres / params().top_speed_ms() - 1e-3);
    }

    #[test]
    fn lakes_force_a_detour_and_islands_are_unreachable() {
        let mut map = flat(32, 32);
        // A wall of lake across the middle with a gap at the bottom.
        for y in 0..28 {
            map.water[y * 32 + 16] = WATER_LAKE;
        }
        let nav = NavGrid::new(&map, params());
        let route = found(nav.route(&map.elevation, 10 * 32 + 8, 10 * 32 + 24, &|_| 0.0, 100_000));
        assert!(
            route
                .cells
                .iter()
                .all(|&c| map.water[c as usize] == WATER_LAND)
        );
        assert!(route.cells.len() > 17, "the route goes around the lake");

        // Close the gap: the far side becomes unreachable.
        for y in 28..32 {
            map.water[y * 32 + 16] = WATER_LAKE;
        }
        let nav = NavGrid::new(&map, params());
        assert_eq!(
            nav.route(&map.elevation, 10 * 32 + 8, 10 * 32 + 24, &|_| 0.0, 100_000),
            RouteResult::Unreachable
        );
        assert_eq!(
            nav.route(&map.elevation, 0, 31 * 32 + 31, &|_| 0.0, 10),
            RouteResult::BudgetExhausted
        );
    }

    #[test]
    fn small_rivers_are_waded_and_big_ones_are_not() {
        let mut map = flat(32, 32);
        let cells: Vec<u32> = (0..32).map(|y| y * 32 + 16).collect();
        for &c in &cells {
            map.water[c as usize] = WATER_RIVER;
        }
        map.reaches.push(RiverReach {
            id: 0,
            cells,
            downstream: None,
            terminus: Terminus::Outlet,
            order: 1,
            discharge_m3s: 1.0,
            width_m: 4.0,
            drainage_area_km2: 50.0,
        });
        let nav = NavGrid::new(&map, params());
        assert!(matches!(
            nav.route(&map.elevation, 5 * 32 + 8, 5 * 32 + 24, &|_| 0.0, 100_000),
            RouteResult::Found(_)
        ));
        map.reaches[0].discharge_m3s = 40.0;
        let nav = NavGrid::new(&map, params());
        assert_eq!(
            nav.route(&map.elevation, 5 * 32 + 8, 5 * 32 + 24, &|_| 0.0, 100_000),
            RouteResult::Unreachable
        );
    }

    #[test]
    fn a_brook_that_can_be_waded_opens_no_ford_across_the_river_it_joins() {
        // A big river runs north to south down column 16; a brook from the west joins it at
        // row 15. The brook's reach lists the confluence cell last, as extracted.
        let mut map = flat(32, 32);
        let river = |rows: std::ops::RangeInclusive<u32>| -> Vec<u32> {
            rows.map(|y| y * 32 + 16).collect()
        };
        let brook: Vec<u32> = (0..16).map(|x| 15 * 32 + x).chain([15 * 32 + 16]).collect();
        for &c in river(0..=31).iter().chain(&brook) {
            map.water[c as usize] = WATER_RIVER;
        }
        let reach = |id, cells, downstream, terminus, q| RiverReach {
            id,
            cells,
            downstream,
            terminus,
            order: 1,
            discharge_m3s: q,
            width_m: 4.0,
            drainage_area_km2: 50.0,
        };
        map.reaches = vec![
            reach(0, brook, Some(2), Terminus::Junction, 0.5),
            reach(1, river(0..=15), Some(2), Terminus::Junction, 40.0),
            reach(2, river(15..=31), None, Terminus::Outlet, 41.0),
        ];
        let nav = NavGrid::new(&map, params());
        let confluence = 15 * 32 + 16;
        assert!(!nav.walkable(confluence), "the confluence is the river's");
        assert_eq!(nav.ground(15 * 32 + 15), 0.25, "the brook is waded");
        // Across the brook on its own bank of the river, and never across the river.
        assert!(matches!(
            nav.route(&map.elevation, 10 * 32 + 8, 20 * 32 + 8, &|_| 0.0, 100_000),
            RouteResult::Found(_)
        ));
        assert_eq!(
            nav.route(&map.elevation, 10 * 32 + 8, 10 * 32 + 24, &|_| 0.0, 100_000),
            RouteResult::Unreachable
        );
    }

    /// A 32-cell map with a river carrying `discharge` m³/s that enters from beyond its edge at
    /// `entry` (on the second ring, as generation places an inflow) and runs `step` by `step` to
    /// the opposite edge, where it leaves.
    fn entering_river(entry: (u32, u32), step: (i32, i32), discharge: f32) -> WorldMap {
        let mut map = flat(32, 32);
        let mut cells = Vec::new();
        let (mut x, mut y) = (entry.0 as i32, entry.1 as i32);
        while (0..32).contains(&x) && (0..32).contains(&y) {
            cells.push(y as u32 * 32 + x as u32);
            (x, y) = (x + step.0, y + step.1);
        }
        for &c in &cells {
            map.water[c as usize] = WATER_RIVER;
        }
        map.inflows.push(crate::Inflow {
            cell: cells[0],
            area_m2: 1.0e9,
        });
        map.reaches.push(RiverReach {
            id: 0,
            cells,
            downstream: None,
            terminus: Terminus::Outlet,
            order: 3,
            discharge_m3s: discharge,
            width_m: 12.0,
            drainage_area_km2: 1000.0,
        });
        map
    }

    #[test]
    fn a_river_too_big_to_wade_entering_from_beyond_the_map_is_not_walked_round() {
        // From the east: it enters at (30, 10), one cell short of the edge, and runs west along
        // row 10. Beyond the map it runs on, so the cell between it and the edge is its water.
        let east = entering_river((30, 10), (-1, 0), 40.0);
        let (north, south) = (5 * 32 + 15, 15 * 32 + 15);
        let nav = NavGrid::new(&east, params());
        assert!(!nav.walkable(10 * 32 + 31), "the river runs on to the edge");
        assert!(nav.walkable(9 * 32 + 31) && nav.walkable(11 * 32 + 31));
        assert_eq!(
            nav.route(&east.elevation, north, south, &|_| 0.0, 100_000),
            RouteResult::Unreachable,
            "no way round the river's end"
        );
        // Swollen today beyond a ford, it is not walked round either.
        let mut low = east.clone();
        low.reaches[0].discharge_m3s = 1.0;
        let swollen = NavGrid::with_decks_and_flood(&low, params(), &[], 0, Some(&[10.0]), None, 1);
        assert_eq!(
            swollen.route(&low.elevation, north, south, &|_| 0.0, 100_000),
            RouteResult::Unreachable
        );
        // A river small enough to wade is waded, and the ground beside its end is dry ground.
        let nav = NavGrid::new(&low, params());
        assert_eq!(nav.ground(10 * 32 + 31), 1.0);
        assert!(matches!(
            nav.route(&low.elevation, north, south, &|_| 0.0, 100_000),
            RouteResult::Found(_)
        ));
        // A crossing over it is a way across.
        let decked = NavGrid::with_decks(&east, params(), &[(10 * 32 + 15, 1.0)], 1);
        let route = found(decked.route(&east.elevation, north, south, &|_| 0.0, 100_000));
        assert!(route.cells.contains(&(10 * 32 + 15)));

        // From the north: it enters at (20, 1) and runs south down column 20.
        let from_north = entering_river((20, 1), (0, 1), 40.0);
        let nav = NavGrid::new(&from_north, params());
        assert!(!nav.walkable(20));
        assert_eq!(
            nav.route(
                &from_north.elevation,
                5 * 32 + 10,
                5 * 32 + 28,
                &|_| 0.0,
                100_000
            ),
            RouteResult::Unreachable
        );
    }

    /// A 32-cell map crossed by a river running corner to corner, from the north-west to the
    /// south-east, carrying `discharge` m³/s.
    fn diagonal_river(discharge: f32) -> WorldMap {
        let mut map = flat(32, 32);
        let cells: Vec<u32> = (0..32).map(|i| i * 32 + i).collect();
        for &c in &cells {
            map.water[c as usize] = WATER_RIVER;
        }
        map.reaches.push(RiverReach {
            id: 0,
            cells,
            downstream: None,
            terminus: Terminus::Outlet,
            order: 1,
            discharge_m3s: discharge,
            width_m: 4.0,
            drainage_area_km2: 50.0,
        });
        map
    }

    #[test]
    fn a_river_running_corner_to_corner_is_waded_or_not_crossed_never_stepped_past() {
        // Either side of the river, diagonally next to each other: (11, 10) and (10, 11).
        let (east, west) = (10 * 32 + 11, 11 * 32 + 10);
        let deep = diagonal_river(40.0);
        let nav = NavGrid::new(&deep, params());
        assert!(nav.walkable(east) && nav.walkable(west));
        assert_eq!(
            nav.step_seconds(&deep.elevation, east, west, std::f64::consts::SQRT_2, 0.0),
            None,
            "no step between the river's cells"
        );
        assert_eq!(
            nav.route(&deep.elevation, east, west, &|_| 0.0, 100_000),
            RouteResult::Unreachable
        );
        let field = nav.travel_field(&deep.elevation, east, 3600.0, &|_| 0.0);
        assert_eq!(field.seconds_to(west), None);
        let c = |i: usize| (((i % 32) as f32 + 0.5) * 8.0, ((i / 32) as f32 + 0.5) * 8.0);
        assert_eq!(
            nav.segment_seconds(&deep.elevation, c(east), c(west), &|_| 0.0),
            None,
            "nor a straight line through its corner"
        );
        // A river small enough to wade is waded: the step costs as the water does.
        let shallow = diagonal_river(1.0);
        let nav = NavGrid::new(&shallow, params());
        let dry = nav
            .step_seconds(
                &shallow.elevation,
                5 * 32 + 20,
                6 * 32 + 21,
                std::f64::consts::SQRT_2,
                0.0,
            )
            .expect("dry ground");
        let wet = nav
            .step_seconds(
                &shallow.elevation,
                east,
                west,
                std::f64::consts::SQRT_2,
                0.0,
            )
            .expect("waded");
        assert!((wet / dry - 4.0).abs() < 1e-3, "{wet} s waded, {dry} s dry");
        // The way across wades at least one of the river's cells, whichever way it goes.
        let wade = nav
            .step_seconds(&shallow.elevation, east, 10 * 32 + 10, 1.0, 0.0)
            .expect("into the water");
        let route = found(nav.route(&shallow.elevation, east, west, &|_| 0.0, 100_000));
        assert!(
            route.total_seconds() >= wade - 1e-3,
            "{}",
            route.total_seconds()
        );
        assert!(wade > 3.0 * dry / std::f32::consts::SQRT_2);
        // A diagonal step alongside the river, past the corner of one of its cells with the
        // other cell at the corner dry, goes round by the dry one.
        let (a, b) = (3 * 32 + 4, 4 * 32 + 5);
        let past = nav
            .step_seconds(&shallow.elevation, a, b, std::f64::consts::SQRT_2, 0.0)
            .expect("past the corner");
        assert!((past - dry).abs() < 1e-3);
    }

    #[test]
    fn a_star_matches_dijkstra_on_rough_ground() {
        let mut map = flat(48, 48);
        let mut rng = Rng64::seed_from_u64(7);
        for z in &mut map.elevation {
            *z = 100.0 + (rng.next_f64() * 6.0) as f32;
        }
        for _ in 0..200 {
            let c = (rng.next_u64() % 2304) as usize;
            map.water[c] = WATER_LAKE;
        }
        let nav = NavGrid::new(&map, params());
        let trail = |c: usize| if c.is_multiple_of(7) { 1.0 } else { 0.0 };
        let mut checked = 0;
        for _ in 0..60 {
            let a = (rng.next_u64() % 2304) as usize;
            let b = (rng.next_u64() % 2304) as usize;
            if !nav.walkable(a) || !nav.walkable(b) {
                continue;
            }
            let field = nav.travel_field(&map.elevation, a, f32::MAX, &trail);
            match nav.route(&map.elevation, a, b, &trail, 1_000_000) {
                RouteResult::Found(r) => {
                    let exact = field.seconds_to(b).expect("dijkstra reached it");
                    assert!((r.total_seconds() - exact).abs() <= 1e-3 * exact.max(1.0));
                    checked += 1;
                }
                RouteResult::Unreachable => assert!(field.seconds_to(b).is_none()),
                RouteResult::BudgetExhausted => panic!("budget too small"),
            }
        }
        assert!(checked > 20);
    }

    #[test]
    fn landmark_cells_in_one_pass_are_those_of_a_scan_for_each() {
        // Water scattered over the map, so some corners stand in it and their nearest walkable
        // cells lie at equal distances in several directions; areas whole, in part, a row, a
        // column, one cell, and one wholly under water.
        let mut map = flat(40, 30);
        let mut rng = Rng64::seed_from_u64(5);
        for _ in 0..500 {
            let c = (rng.next_u64() % 1200) as usize;
            map.water[c] = WATER_LAKE;
        }
        for y in 20..25usize {
            for x in 30..36usize {
                map.water[y * 40 + x] = WATER_LAKE;
            }
        }
        let nav = NavGrid::new(&map, params());
        let areas = [
            ((0, 0), (39, 29)),
            ((3, 4), (27, 19)),
            ((0, 7), (39, 7)),
            ((11, 0), (11, 29)),
            ((5, 5), (5, 5)),
            ((31, 21), (34, 23)),
        ];
        for (a, b) in areas {
            let one = nav.landmark_cells(a, b);
            assert_eq!(one, nav.landmark_cells_by_scans(a, b), "{a:?} to {b:?}");
            assert!(one.iter().all(|&c| nav.walkable(c)));
        }
        assert!(nav.landmark_cells((31, 21), (34, 23)).is_empty());
        assert_eq!(nav.landmark_cells((0, 0), (39, 29)).len(), 8);
    }

    #[test]
    fn landmarks_bound_searches_without_changing_route_times() {
        // Hills (uphill and downhill differ), lakes, an island and trails; landmarks over part
        // of the map only, with a time cap short enough that some cells are not worked out.
        let mut map = flat(64, 64);
        let mut rng = Rng64::seed_from_u64(11);
        for (c, z) in map.elevation.iter_mut().enumerate() {
            let (x, y) = ((c % 64) as f32, (c / 64) as f32);
            *z = 100.0 + 8.0 * (x / 9.0).sin() * (y / 7.0).cos() + (rng.next_f64() * 2.0) as f32;
        }
        for _ in 0..300 {
            let c = (rng.next_u64() % 4096) as usize;
            map.water[c] = WATER_LAKE;
        }
        // A ring of water round an island at (50, 50).
        for y in 44..57usize {
            for x in 44..57usize {
                let ring = x == 44 || x == 56 || y == 44 || y == 56;
                if ring {
                    map.water[y * 64 + x] = WATER_LAKE;
                } else {
                    map.water[y * 64 + x] = WATER_LAND;
                }
            }
        }
        let nav = NavGrid::new(&map, params());
        let trail = |c: usize| if (c / 64) % 9 == 3 { 1.0 } else { 0.0 };
        let whole = nav.landmarks(&map.elevation, &trail, ((0, 0), (63, 63)));
        let part = nav.landmarks(&map.elevation, &trail, ((10, 5), (60, 58)));
        let mut capped = part.clone();
        // Pretend the far cells were never worked out: at least their time's half.
        for t in &mut capped.seconds {
            if t.is_finite() && *t > 200.0 {
                *t = -*t * 0.5;
            }
        }
        let (mut checked, mut unreachable) = (0, 0);
        for _ in 0..400 {
            let a = (rng.next_u64() % 4096) as usize;
            let b = (rng.next_u64() % 4096) as usize;
            if !nav.walkable(b) {
                continue;
            }
            let plain = nav.route(&map.elevation, a, b, &trail, 1_000_000);
            for lm in [&whole, &part, &capped] {
                let bounded =
                    nav.route_with(&map.elevation, (a, b), &trail, 1.0, 1_000_000, Some(lm));
                match (&plain, &bounded) {
                    (RouteResult::Found(p), RouteResult::Found(q)) => {
                        assert_eq!(
                            p.total_seconds(),
                            q.total_seconds(),
                            "{a} to {b} with {lm:?}"
                        );
                        assert_eq!(q.cells.first(), Some(&(a as u32)));
                        assert_eq!(q.cells.last(), Some(&(b as u32)));
                    }
                    (RouteResult::Unreachable, RouteResult::Unreachable) => {}
                    (p, q) => panic!("{a} to {b} with {lm:?}: {p:?} against {q:?}"),
                }
            }
            match plain {
                RouteResult::Found(_) => checked += 1,
                _ => unreachable += 1,
            }
        }
        assert!(
            checked > 100 && unreachable > 5,
            "{checked} found, {unreachable} not"
        );
        // The bounds pay: fewer cells looked at for the same route.
        let before = cells_searched();
        let _ = nav.route(&map.elevation, 64 + 1, 62 * 64 + 2, &trail, 1_000_000);
        let plain = cells_searched() - before;
        let before = cells_searched();
        let _ = nav.route_with(
            &map.elevation,
            (64 + 1, 62 * 64 + 2),
            &trail,
            1.0,
            1_000_000,
            Some(&whole),
        );
        let bounded = cells_searched() - before;
        assert!(
            bounded < plain,
            "{bounded} cells with landmarks, {plain} without"
        );
    }

    #[test]
    fn walking_outside_a_fields_box_or_landmarks_reach_changes_neither() {
        // Hills and trails; a field and landmarks worked out, then ground changed outside the
        // boxes they read (M10a slice DO): both come out the same to the bit, and the change
        // shows in the digest of its own tile only.
        const N: usize = 192;
        let mut map = flat(N as u32, N as u32);
        let mut rng = Rng64::seed_from_u64(5);
        for (c, z) in map.elevation.iter_mut().enumerate() {
            let (x, y) = ((c % N) as f32, (c / N) as f32);
            *z = 100.0 + 6.0 * (x / 8.0).sin() * (y / 11.0).cos() + (rng.next_f64() * 2.0) as f32;
        }
        let trail = |c: usize| if (c % N) % 7 == 2 { 1.0 } else { 0.0 };
        let nav = NavGrid::new(&map, params());
        let from = 20 * N + 20;
        let field = nav.travel_field(&map.elevation, from, 120.0, &trail);
        let area = ((10, 10), (13, 13));
        let lm = nav.landmarks(&map.elevation, &trail, area);
        let ((fx0, fy0), (fx1, fy1)) = field.reach_box().expect("a field");
        let ((_, _), (lx1, ly1)) = nav.landmark_reach(area);
        assert!(
            fx1 + 1 < N && lx1 < N - 1,
            "boxes short of the map's edge: {fx1}, {lx1}"
        );
        // Every cell of the ring just outside the field's box made unwalkable and raised, on a
        // fresh grid (its own step-speed table): the field is the same.
        let mut changed = NavGrid::new(&map, params());
        let mut raised = map.elevation.clone();
        for y in fy0.saturating_sub(1)..=fy1 + 1 {
            for x in fx0.saturating_sub(1)..=fx1 + 1 {
                if x < fx0 || x > fx1 || y < fy0 || y > fy1 {
                    changed.ground[y * N + x] = 0.0;
                    raised[y * N + x] += 9.0;
                }
            }
        }
        let field2 = changed.travel_field(&raised, from, 120.0, &trail);
        assert_eq!(field.seconds, field2.seconds);
        assert_eq!(field.reached, field2.reached);
        // The border of the reached cells' own box made unwalkable changes it: the box is no
        // wider than it must be.
        let mut inner = NavGrid::new(&map, params());
        let ((rx0, ry0), (rx1, ry1)) = ((fx0 + 1, fy0 + 1), (fx1 - 1, fy1 - 1));
        for y in ry0..=ry1 {
            for x in rx0..=rx1 {
                if x == rx0 || x == rx1 || y == ry0 || y == ry1 {
                    inner.ground[y * N + x] = 0.0;
                }
            }
        }
        let field3 = inner.travel_field(&map.elevation, from, 120.0, &trail);
        assert_ne!(field.reached, field3.reached);
        // The far corner made unwalkable: landmarks are the same, and only its tile's digest moves.
        let mut far_off = NavGrid::new(&map, params());
        let far = (N - 1) * N + N - 1;
        assert!(far % N > fx1.max(lx1) && far / N > fy1.max(ly1));
        far_off.ground[far] = 0.0;
        let lm2 = far_off.landmarks(&map.elevation, &trail, area);
        assert_eq!(
            lm.seconds.iter().map(|t| t.to_bits()).collect::<Vec<_>>(),
            lm2.seconds.iter().map(|t| t.to_bits()).collect::<Vec<_>>()
        );
        let before = nav.tile_digests(64, &map.elevation, &trail);
        let after = far_off.tile_digests(64, &map.elevation, &trail);
        let differ: Vec<usize> = (0..before.len())
            .filter(|&k| before[k] != after[k])
            .collect();
        assert_eq!(differ, vec![8], "only the far corner's tile of 3 x 3");
    }

    #[test]
    fn kept_step_speeds_give_the_times_each_step_takes() {
        let mut map = flat(48, 48);
        let mut rng = civ_core::Rng64::seed_from_u64(5);
        for (i, z) in map.elevation.iter_mut().enumerate() {
            *z = (i % 48) as f32 * 0.9 + (rng.next_f64() as f32) * 4.0;
        }
        let trail = |c: usize| ((c * 7) % 11) as f32 / 10.0;
        let (a, b) = (3 * 48 + 2, 44 * 48 + 45);
        // A fresh grid fills its table; the second search reads it; a second grid starts anew.
        let nav = NavGrid::new(&map, params());
        let first = nav.route(&map.elevation, a, b, &trail, 1_000_000);
        let again = nav.route(&map.elevation, a, b, &trail, 1_000_000);
        let other = NavGrid::new(&map, params()).route(&map.elevation, a, b, &trail, 1_000_000);
        assert_eq!(first, again);
        assert_eq!(first, other);
        let RouteResult::Found(r) = first else {
            panic!("a route across open ground");
        };
        // Each time is the one before plus the step as `step_seconds` works it out, exactly.
        for k in 1..r.cells.len() {
            let (i, j) = (r.cells[k - 1] as usize, r.cells[k] as usize);
            let diagonal = i % 48 != j % 48 && i / 48 != j / 48;
            let dist = if diagonal {
                std::f64::consts::SQRT_2
            } else {
                1.0
            };
            let step = nav
                .step_seconds(&map.elevation, i, j, dist, trail(j))
                .expect("a walked step can be walked");
            assert_eq!(r.seconds[k].to_bits(), (r.seconds[k - 1] + step).to_bits());
        }
        // A travel field gives the same time to the goal.
        let field = nav.travel_field(&map.elevation, a, f32::MAX, &trail);
        let exact = field.seconds_to(b).expect("reached");
        assert!((r.total_seconds() - exact).abs() <= 1e-3 * exact);
    }

    #[test]
    fn the_cells_within_a_time_by_cell_are_the_nearest_first_ones_sorted() {
        // Hills, trails and unwalkable patches, fields from several cells near and at the
        // map's edges: for limits short of, at and beyond the field's own, the cells read row by
        // row are those read nearest first up to the limit, sorted by cell, times to the bit.
        const N: usize = 96;
        let mut map = flat(N as u32, N as u32);
        let mut rng = Rng64::seed_from_u64(9);
        for (c, z) in map.elevation.iter_mut().enumerate() {
            let (x, y) = ((c % N) as f32, (c / N) as f32);
            *z = 100.0 + 5.0 * (x / 7.0).sin() * (y / 9.0).cos() + (rng.next_f64() * 2.0) as f32;
        }
        let mut nav = NavGrid::new(&map, params());
        for c in 0..N * N {
            if rng.next_u64().is_multiple_of(9) {
                nav.ground[c] = 0.0;
            }
        }
        let trail = |c: usize| if (c / N) % 5 == 1 { 1.0 } else { 0.0 };
        for from in [0, N / 2 * N + N / 2, 3 * N + N - 2, (N - 1) * N + 7] {
            let field = nav.travel_field(&map.elevation, from, 300.0, &trail);
            for max_s in [0.0, 30.0, 120.0, 299.5, 300.0, f32::INFINITY] {
                let mut sorted: Vec<(u32, f32)> = field
                    .iter()
                    .take_while(|&(_, s)| s <= max_s)
                    .map(|(c, s)| (c as u32, s))
                    .collect();
                sorted.sort_unstable_by_key(|c| c.0);
                let bits = |v: &[(u32, f32)]| -> Vec<(u32, u32)> {
                    v.iter().map(|&(c, s)| (c, s.to_bits())).collect()
                };
                assert_eq!(
                    bits(&field.within_by_cell(max_s)),
                    bits(&sorted),
                    "from {from} within {max_s}"
                );
                let all = field.iter().filter(|&(_, s)| s <= max_s).count();
                assert_eq!(sorted.len(), all, "nearest first, so none further on");
            }
        }
        assert!(TravelField::default().within_by_cell(60.0).is_empty());
    }

    #[test]
    fn a_bounded_search_without_trails_is_still_exact() {
        let mut map = flat(48, 48);
        let mut rng = civ_core::Rng64::seed_from_u64(11);
        for (i, z) in map.elevation.iter_mut().enumerate() {
            *z = (i % 48) as f32 * 0.7 + (rng.next_f64() as f32) * 3.0;
        }
        let nav = NavGrid::new(&map, params());
        let none = |_: usize| 0.0;
        for _ in 0..30 {
            let a = (rng.next_u64() % 2304) as usize;
            let b = (rng.next_u64() % 2304) as usize;
            let field = nav.travel_field(&map.elevation, a, f32::MAX, &none);
            if let RouteResult::Found(r) =
                nav.route_bounded(&map.elevation, a, b, &none, 0.0, 1_000_000)
            {
                let exact = field.seconds_to(b).expect("dijkstra reached it");
                assert!((r.total_seconds() - exact).abs() <= 1e-3 * exact.max(1.0));
            }
        }
    }

    #[test]
    fn open_ground_is_walked_straight_and_faster_than_the_grid_allows() {
        let map = flat(64, 64);
        let nav = NavGrid::new(&map, params());
        let off = |_: usize| 0.0;
        let route = found(nav.route(&map.elevation, 0, 20 * 64 + 40, &off, 1_000_000));
        let (pts, secs) = nav.straighten(&map.elevation, &route, &off);
        assert_eq!(pts.len(), 2, "one straight line: {pts:?}");
        let metres = ((40.0f64).powi(2) + 20.0f64.powi(2)).sqrt() * 8.0;
        let expected = metres / (params().tobler_ms(0.0) * 0.6);
        let total = f64::from(*secs.last().expect("non-empty"));
        assert!(
            (total - expected).abs() < 0.01 * expected,
            "{total} against {expected}"
        );
        assert!(
            secs.last() < route.seconds.last(),
            "shorter than the grid's route"
        );
    }

    #[test]
    fn straightened_routes_keep_out_of_water_and_to_trails_that_pay() {
        let mut map = flat(48, 48);
        for y in 0..40 {
            map.water[y * 48 + 24] = WATER_LAKE;
        }
        let nav = NavGrid::new(&map, params());
        let off = |_: usize| 0.0;
        let route = found(nav.route(&map.elevation, 10 * 48 + 8, 10 * 48 + 40, &off, 1_000_000));
        let (pts, secs) = nav.straighten(&map.elevation, &route, &off);
        assert!(pts.len() >= 3, "round the end of the lake: {pts:?}");
        for w in pts.windows(2) {
            assert!(
                nav.segment_seconds(&map.elevation, w[0], w[1], &off)
                    .is_some()
            );
        }
        assert!(secs.last() <= route.seconds.last());

        // An L-shaped trail: the corner is cut only if leaving the trail is not slower.
        let map = flat(64, 64);
        let nav = NavGrid::new(&map, params());
        let on_l = |c: usize| {
            let (x, y) = (c % 64, c / 64);
            if (y == 5 && x <= 45) || (x == 45 && y >= 5) {
                1.0
            } else {
                0.0
            }
        };
        let route = found(nav.route(&map.elevation, 5 * 64 + 5, 45 * 64 + 45, &on_l, 1_000_000));
        let (pts, secs) = nav.straighten(&map.elevation, &route, &on_l);
        let total = *secs.last().expect("non-empty");
        assert!(total <= *route.seconds.last().expect("non-empty") * 1.001);
        assert!(
            pts.iter()
                .any(|&(x, y)| (x - 45.5 * 8.0).abs() < 9.0 && (y - 5.5 * 8.0).abs() < 9.0),
            "keeps to the trail round its corner: {pts:?}"
        );
    }

    #[test]
    fn polylines_keep_timings_at_their_vertices() {
        let map = flat(64, 64);
        let nav = NavGrid::new(&map, params());
        let route = found(nav.route(&map.elevation, 0, 63 * 64 + 40, &|_| 0.0, 1_000_000));
        let (pts, secs) = nav.polyline(&route, 4.0);
        assert!(pts.len() >= 2 && pts.len() < route.cells.len());
        assert_eq!(pts.len(), secs.len());
        assert_eq!(secs[0], 0.0);
        assert_eq!(*secs.last().expect("non-empty"), route.total_seconds());
        assert!(secs.windows(2).all(|w| w[1] >= w[0]));
    }

    #[test]
    fn flood_depths_and_swollen_rivers_alter_walkability() {
        let mut map = flat(10, 10);
        map.water[15] = WATER_RIVER;
        map.reaches.push(RiverReach {
            id: 0,
            cells: vec![15],
            downstream: None,
            terminus: Terminus::Outlet,
            order: 1,
            discharge_m3s: 1.0,
            width_m: 5.0,
            drainage_area_km2: 10.0,
        });

        // Normally fordable river reach (discharge 1.0 <= ford_max 2.0).
        let p = params();
        let nav = NavGrid::new(&map, p);
        assert!(nav.walkable(15));
        assert_eq!(nav.ground(15), p.wading_factor as f32);

        // When reach discharge swells to 10.0 > ford_max 2.0, reach is unwalkable.
        let nav_swollen = NavGrid::with_decks_and_flood(&map, p, &[], 0, Some(&[10.0]), None, 1);
        assert!(!nav_swollen.walkable(15));
        assert_eq!(nav_swollen.ground(15), 0.0);
        assert_eq!(nav_swollen.flood_revision(), 1);

        // Flow changed without changing fordability: hydraulic reporting advances, but the
        // effective walking grid and its route/step caches remain the same.
        let mut lower = NavGrid::with_decks_and_flood(&map, p, &[], 0, Some(&[1.5]), None, 10);
        assert_eq!(lower.travel_revision(), nav.travel_revision());
        lower.reuse_unchanged_ground(&nav);
        assert_eq!(lower.id, nav.id);
        assert_eq!(lower.flood_revision(), 10);
        assert_ne!(nav_swollen.travel_revision(), nav.travel_revision());
        // The ground hashed in blocks is the ground hashed a cell at a time, bit for bit.
        for n in [0usize, 1, 1023, 1024, 1025, 5000] {
            let ground: Vec<f32> = (0..n).map(|i| (i % 7) as f32 * 0.25).collect();
            let (mut one, mut blocks) = (DefaultHasher::new(), DefaultHasher::new());
            for v in &ground {
                v.to_bits().hash(&mut one);
            }
            hash_ground(&mut blocks, &ground);
            assert_eq!(one.finish(), blocks.finish(), "{n} cells");
        }

        // Dry ground cell 20: flooded with 0.3 m is waded; flooded with 0.8 m is impassable.
        let mut flood_depths = vec![0.0f32; 100];
        flood_depths[20] = 0.3;
        flood_depths[21] = 0.8;
        let nav_flooded =
            NavGrid::with_decks_and_flood(&map, p, &[], 0, None, Some(&flood_depths), 2);
        assert!(nav_flooded.walkable(20));
        assert_eq!(nav_flooded.ground(20), p.wading_factor as f32);
        assert!(!nav_flooded.walkable(21));
        assert_eq!(nav_flooded.ground(21), 0.0);

        let mut similar_depths = flood_depths.clone();
        similar_depths[20] = 0.4;
        similar_depths[21] = 1.0;
        let mut similar =
            NavGrid::with_decks_and_flood(&map, p, &[], 0, None, Some(&similar_depths), 30);
        assert_eq!(similar.travel_revision(), nav_flooded.travel_revision());
        similar.reuse_unchanged_ground(&nav_flooded);
        assert_eq!(similar.id, nav_flooded.id);
        let rebuilt = NavGrid::with_decks_and_flood(&map, p, &[], 0, None, Some(&flood_depths), 2);
        assert_eq!(rebuilt.travel_revision(), nav_flooded.travel_revision());
        assert_ne!(nav_flooded.travel_revision(), nav.travel_revision());

        // A bridge deck across flooded cell 21 makes it walkable at deck factor.
        let nav_deck =
            NavGrid::with_decks_and_flood(&map, p, &[(21, 1.0)], 1, None, Some(&flood_depths), 2);
        assert!(nav_deck.walkable(21));
        assert_eq!(nav_deck.ground(21), 1.0);
    }

    #[test]
    fn kept_steps_find_the_same_routes() {
        // Hills, lakes and trails: every route worked out with a table of step times kept across
        // many searches is the one worked out without it, bit for bit, with landmarks or without,
        // and so after the trail changes and the table is let go.
        let mut map = flat(64, 64);
        let mut rng = Rng64::seed_from_u64(5);
        for (c, z) in map.elevation.iter_mut().enumerate() {
            let (x, y) = ((c % 64) as f32, (c / 64) as f32);
            *z = 100.0 + 9.0 * (x / 8.0).sin() * (y / 6.0).cos() + (rng.next_f64() * 2.0) as f32;
        }
        for _ in 0..250 {
            let c = (rng.next_u64() % 4096) as usize;
            map.water[c] = WATER_LAKE;
        }
        let nav = NavGrid::new(&map, params());
        let mut kept = StepSeconds::default();
        for stripe in [3usize, 5] {
            kept.forget();
            let trail = move |c: usize| if (c / 64) % 9 == stripe { 1.0 } else { 0.2 };
            let lm = nav.landmarks(&map.elevation, &trail, ((8, 8), (56, 56)));
            for k in 0..300 {
                let a = (rng.next_u64() % 4096) as usize;
                let b = (rng.next_u64() % 4096) as usize;
                let landmarks = (k % 2 == 0).then_some(&lm);
                let plain =
                    nav.route_with(&map.elevation, (a, b), &trail, 1.0, 1_000_000, landmarks);
                let fast = nav.route_kept(
                    &map.elevation,
                    (a, b),
                    &trail,
                    1.0,
                    1_000_000,
                    landmarks,
                    &mut kept,
                );
                assert_eq!(plain, fast, "{a} to {b}");
            }
            assert!(kept.seconds.iter().filter(|&&s| s != 0.0).count() > 1000);
        }
        // Another grid's steps are not this one's: the table empties itself.
        let other = NavGrid::new(&map, params());
        let trail = |_: usize| 0.0;
        for _ in 0..20 {
            let a = (rng.next_u64() % 4096) as usize;
            let b = (rng.next_u64() % 4096) as usize;
            let plain = other.route_with(&map.elevation, (a, b), &trail, 0.0, 1_000_000, None);
            let fast = other.route_kept(
                &map.elevation,
                (a, b),
                &trail,
                0.0,
                1_000_000,
                None,
                &mut kept,
            );
            assert_eq!(plain, fast, "{a} to {b}");
        }
    }

    /// Hills with steps too steep to walk and small lakes over two fifths of the ground, from
    /// `seed`: many parts that do not join, with gaps that open only from corner to corner.
    fn broken_ground(side: usize, seed: u64) -> WorldMap {
        let mut map = flat(side as u32, side as u32);
        let mut rng = Rng64::seed_from_u64(seed);
        for (c, z) in map.elevation.iter_mut().enumerate() {
            let (x, y) = ((c % side) as f32, (c / side) as f32);
            *z = 100.0 + 6.0 * (x / 5.0).sin() * (y / 4.0).cos() + (rng.next_f64() * 6.0) as f32;
        }
        for _ in 0..side * side / 2 {
            let c = (rng.next_u64() % (side * side) as u64) as usize;
            map.water[c] = WATER_LAKE;
        }
        map
    }

    #[test]
    fn whether_ends_join_is_what_a_search_without_a_budget_finds() {
        let side = 40;
        let (mut joined, mut apart, mut from_water) = (0, 0, 0);
        for seed in 0..12 {
            let map = broken_ground(side, seed);
            let nav = NavGrid::new(&map, params());
            let mut rng = Rng64::seed_from_u64(900 + seed);
            let cell = |rng: &mut Rng64| (rng.next_u64() % (side * side) as u64) as usize;
            for _ in 0..150 {
                let (a, b) = (cell(&mut rng), cell(&mut rng));
                // A search of so small a map never asks, unless parts are known already: none are
                // on a grid of its own.
                let alone = NavGrid::new(&map, params());
                let want = match alone.route(&map.elevation, a, b, &|_| 0.0, 1_000_000) {
                    RouteResult::Found(_) => true,
                    RouteResult::Unreachable => false,
                    RouteResult::BudgetExhausted => panic!("budget too small"),
                };
                assert_eq!(nav.joined(&map.elevation, a, b), want, "{a} to {b}, {seed}");
                // Asked again, by the parts found, and by a search told by them.
                assert_eq!(nav.joined(&map.elevation, a, b), want, "{a} to {b}, {seed}");
                let told = nav.route(&map.elevation, a, b, &|_| 0.0, 1_000_000);
                assert_eq!(matches!(told, RouteResult::Found(_)), want);
                joined += usize::from(want);
                apart += usize::from(!want && nav.walkable(b));
                from_water += usize::from(!nav.walkable(a) && nav.walkable(b));
            }
        }
        assert!(
            joined > 100 && apart > 100 && from_water > 100,
            "{joined} joined, {apart} apart, {from_water} from water"
        );
    }

    #[test]
    fn a_far_bank_cut_off_is_known_before_the_budget_runs_out() {
        // A river in flood parts a map in two; the near bank is wider than the budget reaches.
        let side = 400usize;
        let mut map = flat(side as u32, side as u32);
        let river: Vec<u32> = (0..side as u32).map(|y| y * side as u32 + 300).collect();
        for &c in &river {
            map.water[c as usize] = WATER_RIVER;
        }
        map.reaches = vec![RiverReach {
            id: 0,
            cells: river,
            downstream: None,
            terminus: Terminus::Outlet,
            order: 1,
            discharge_m3s: 1.0,
            width_m: 5.0,
            drainage_area_km2: 10.0,
        }];
        let nav = NavGrid::with_decks_and_flood(&map, params(), &[], 0, Some(&[50.0]), None, 1);
        let (near, far) = (200 * side + 20, 200 * side + 380);
        let budget = 40_000;
        let before = route_work();
        assert_eq!(
            nav.route(&map.elevation, near, far, &|_| 0.0, budget),
            RouteResult::Unreachable
        );
        let first = route_work().since(before);
        assert_eq!((first.fills, first.cut_off, first.gave_up), (1, 1, 0));
        assert_eq!(first.cells as usize, ASK_JOINED_AFTER);
        // The far bank is 99 columns: about twice that was looked at.
        assert!(first.filled <= 2 * 99 * side as u64 + 2, "{}", first.filled);
        // The next asks nothing more, either way across.
        let before = route_work();
        for (a, b) in [(near + 7, far), (far, near), (far - 9, near + 3)] {
            let r = nav.route(&map.elevation, a, b, &|_| 0.0, budget);
            assert_eq!(r, RouteResult::Unreachable);
        }
        let then = route_work().since(before);
        assert_eq!((then.cells, then.fills, then.cut_off), (0, 0, 3));
        // With the river down it is a walk, though the parts of the flooded grid are kept.
        let dry = NavGrid::new(&map, params());
        assert!(dry.joined(&map.elevation, near, far));
        assert!(matches!(
            dry.route(&map.elevation, near, far, &|_| 0.0, 600_000),
            RouteResult::Found(_)
        ));
        assert!(!nav.joined(&map.elevation, near, far));
        // Ends that join still end at a budget too small for them.
        assert_eq!(
            dry.route(&map.elevation, 0, side * side - 1, &|_| 0.0, 30_000),
            RouteResult::BudgetExhausted
        );
    }

    /// Hills with a river that can be waded at its mean flow, decks over it, worn trails and a
    /// fence with a gate, 64 cells a side; the map, the decks and the fence's cells.
    fn valley_with_a_ford() -> (WorldMap, Vec<(u32, f32)>, Vec<u32>) {
        let mut map = flat(64, 64);
        let mut rng = Rng64::seed_from_u64(11);
        for (c, z) in map.elevation.iter_mut().enumerate() {
            let (x, y) = ((c % 64) as f32, (c / 64) as f32);
            *z = 100.0 + 9.0 * (x / 8.0).sin() * (y / 6.0).cos() + (rng.next_f64() * 2.0) as f32;
        }
        let river: Vec<u32> = (0..64u32).map(|y| y * 64 + 30).collect();
        for &c in &river {
            map.water[c as usize] = WATER_RIVER;
        }
        map.reaches = vec![RiverReach {
            id: 0,
            cells: river,
            downstream: None,
            terminus: Terminus::Outlet,
            order: 1,
            discharge_m3s: 1.0,
            width_m: 5.0,
            drainage_area_km2: 10.0,
        }];
        let decks = vec![(10 * 64 + 30, 0.9), (50 * 64 + 30, 0.9)];
        // Round a field east of the river, twelve cells a side.
        let fence = (20..32u32)
            .flat_map(|y| (40..52u32).map(move |x| (x, y)))
            .filter(|&(x, y)| x == 40 || x == 51 || y == 20 || y == 31)
            .map(|(x, y)| y * 64 + x)
            .collect();
        (map, decks, fence)
    }

    #[test]
    fn landmarks_on_the_fastest_ground_bound_searches_on_every_day() {
        let (map, decks, fence) = valley_with_a_ford();
        let p = params();
        let trail = |c: usize| if (c / 64) % 7 == 3 { 1.0 } else { 0.2 };
        let area = ((8, 8), (56, 56));
        let mut rng = Rng64::seed_from_u64(5);
        // The fence is climbed slowly; a shut gate is not passed at all.
        let shut: Vec<(u32, f32)> = fence.iter().map(|&c| (c, 0.0)).collect();
        let climbed: Vec<(u32, f32)> = fence.iter().map(|&c| (c, 0.1)).collect();
        let (mut found, mut unreachable, mut slowed, mut as_dry, mut tied) = (0, 0, 0, 0, 0);
        for day in 0..24 {
            let (open, bars) = [
                (&decks[..], &shut[..]),
                (&decks[..1], &climbed[..]),
                (&[][..], &climbed[..]),
                (&decks[..], &[][..]),
            ][day % 4];
            // The river down, up over its ford, and out over its banks.
            let (flow, wet) = [(1.0, false), (50.0, false), (50.0, true)][day % 3];
            let mut depths = vec![0.0f32; 4096];
            for _ in 0..if wet { 25 } else { 0 } {
                let (cx, cy) = ((rng.next_u64() % 64) as i64, (rng.next_u64() % 64) as i64);
                let d = if rng.next_f64() < 0.5 { 0.2 } else { 0.8 };
                for (dx, dy) in (-3..=3i64).flat_map(|y| (-3..=3i64).map(move |x| (x, y))) {
                    let (x, y) = (cx + dx, cy + dy);
                    if (0..64).contains(&x) && (0..64).contains(&y) {
                        depths[(y * 64 + x) as usize] = d;
                    }
                }
            }
            let today =
                NavGrid::with_barriers(&map, p, open, 1, Some(&[flow]), Some(&depths), 1, bars, 1);
            let fastest = today.fastest_ground();
            assert_eq!(fastest.ground, NavGrid::with_decks(&map, p, open, 1).ground);
            assert!((0..4096).all(|c| fastest.ground[c] >= today.ground[c]));
            let slower = (0..4096).any(|c| fastest.ground[c] > today.ground[c]);
            assert_eq!(slower, wet || flow > 1.0 || !bars.is_empty());
            let landmarks = fastest.landmarks(&map.elevation, &trail, area);
            // As they were laid before: on the day's own ground.
            let days_own = today.landmarks(&map.elevation, &trail, area);
            for _ in 0..200 {
                let a = (rng.next_u64() % 4096) as usize;
                let b = (rng.next_u64() % 4096) as usize;
                let go = |grid: &NavGrid, lm: Option<&Landmarks>| {
                    grid.route_with(&map.elevation, (a, b), &trail, 1.0, 1_000_000, lm)
                };
                match (
                    go(&today, None),
                    go(&today, Some(&landmarks)),
                    go(&today, Some(&days_own)),
                ) {
                    (
                        RouteResult::Found(plain),
                        RouteResult::Found(bounded),
                        RouteResult::Found(before),
                    ) => {
                        found += 1;
                        let p = plain.total_seconds();
                        for r in [&bounded, &before] {
                            assert_eq!(
                                r.total_seconds().to_bits(),
                                p.to_bits(),
                                "{a} to {b}, day {day}: {p} s, {} s bounded by landmarks",
                                r.total_seconds()
                            );
                        }
                        tied += usize::from(bounded.cells != before.cells);
                        let RouteResult::Found(dry) = go(&fastest, None) else {
                            panic!("a way today is a way on the fastest ground");
                        };
                        assert!(dry.total_seconds() <= p, "{a} to {b}");
                        slowed += usize::from(dry.total_seconds() < p * 0.99);
                        as_dry += usize::from(dry.total_seconds() == p);
                    }
                    (RouteResult::Unreachable, RouteResult::Unreachable, before) => {
                        assert_eq!(before, RouteResult::Unreachable);
                        unreachable += 1;
                    }
                    other => panic!("{a} to {b}: {other:?}"),
                }
            }
        }
        println!(
            "{found} found, {tied} by another equally quick way than the day's landmarks gave"
        );
        assert!(
            found > 2000 && unreachable > 200 && slowed > 200 && as_dry > 200,
            "{found} found, {unreachable} unreachable, {slowed} slower than on the fastest              ground, {as_dry} as quick"
        );
    }

    #[test]
    fn landmarks_laid_before_a_deck_opened_lead_searches_astray() {
        // Why the key names the open decks: over a river nobody wades, a deck makes far banks
        // near, and times from before it are no lower bounds any more.
        let (mut map, _, _) = valley_with_a_ford();
        map.reaches[0].discharge_m3s = 50.0;
        let trail = |_: usize| 0.0;
        let decks = [(32 * 64 + 30, 1.0)];
        let before = NavGrid::with_decks(&map, params(), &[], 0);
        let after = NavGrid::with_decks(&map, params(), &decks, 1);
        assert_ne!(before.fastest_revision(), after.fastest_revision());
        let stale = before.landmarks(&map.elevation, &trail, ((0, 0), (63, 63)));
        let fresh = after.landmarks(&map.elevation, &trail, ((0, 0), (63, 63)));
        let go = |lm| {
            after.route_with(
                &map.elevation,
                (32 * 64 + 20, 32 * 64 + 40),
                &trail,
                0.0,
                100_000,
                lm,
            )
        };
        assert!(matches!(go(None), RouteResult::Found(_)));
        assert!(matches!(go(Some(&fresh)), RouteResult::Found(_)));
        assert_eq!(go(Some(&stale)), RouteResult::Unreachable);
    }

    #[test]
    fn floods_fences_and_gates_leave_the_fastest_ground_as_it_was_and_decks_do_not() {
        let (mut map, decks, fence) = valley_with_a_ford();
        let p = params();
        let bars: Vec<(u32, f32)> = fence.iter().map(|&c| (c, 0.0)).collect();
        let depths = vec![0.8f32; 4096];
        let lay = |map: &WorldMap, decks: &[(u32, f32)], flow: f32, wet: bool, shut: bool| {
            let depths = wet.then_some(&depths[..]);
            let bars = if shut { &bars[..] } else { &[] };
            NavGrid::with_barriers(map, p, decks, 1, Some(&[flow]), depths, 1, bars, 1)
        };
        let dry = lay(&map, &decks, 1.0, false, false);
        for (flow, wet, shut) in [
            (50.0, false, false),
            (1.0, true, false),
            (1.0, false, true),
            (50.0, true, true),
        ] {
            let day = lay(&map, &decks, flow, wet, shut);
            assert_ne!(day.travel_revision(), dry.travel_revision());
            assert_eq!(day.fastest_revision(), dry.fastest_revision());
            assert_eq!(day.fastest_ground().ground, dry.ground);
        }
        // A deck that opened, and one that fell.
        assert_ne!(
            lay(&map, &decks[..1], 50.0, true, true).fastest_revision(),
            dry.fastest_revision()
        );
        // A map changed under a grid already laid leaves what the grid knows of its ground alone;
        // the next grid laid is another ground.
        map.water[5] = WATER_LAKE;
        assert_eq!(dry.fastest_ground().ground, dry.ground);
        assert_ne!(
            lay(&map, &decks, 1.0, false, false).fastest_revision(),
            dry.fastest_revision()
        );
    }

    /// Landmarks as they were worked out before each search had only its reach to work in (until
    /// live-scale slice L05a): scores over the whole map and a table of times for each search,
    /// each step worked out as it is taken. What [`NavGrid::landmarks`] is held to, bit for bit.
    fn landmarks_by_whole_map_scores(
        nav: &NavGrid,
        elevation: &[f32],
        trail: &dyn Fn(usize) -> f32,
        area: ((usize, usize), (usize, usize)),
        cap: Option<f32>,
    ) -> Vec<f32> {
        let ((x0, y0), (x1, y1)) = nav.clip(area);
        let (aw, ah) = (x1 - x0 + 1, y1 - y0 + 1);
        let sites = nav.landmark_cells((x0, y0), (x1, y1));
        let cap = cap.unwrap_or(nav.landmark_cap(aw, ah));
        let mut seconds = vec![f32::INFINITY; aw * ah * 2 * sites.len()];
        let mut scores = DenseScores::default();
        for (j, (source, reverse)) in sites
            .iter()
            .flat_map(|&site| [(site, false), (site, true)])
            .enumerate()
        {
            let mut out = vec![f32::INFINITY; aw * ah];
            let inside = |c: usize| {
                let (x, y) = (c % nav.width, c / nav.width);
                (x >= x0 && y >= y0 && x <= x1 && y <= y1).then(|| (y - y0) * aw + (x - x0))
            };
            let mut left = (0..nav.width * nav.height)
                .filter(|&c| inside(c).is_some() && nav.walkable(c))
                .count();
            const FINAL: u32 = 1;
            scores.begin(nav.width * nav.height);
            let key = |g: f32, cell: u32| Reverse((u64::from(g.to_bits()) << 32) | u64::from(cell));
            let mut open = BinaryHeap::new();
            scores.set(source as u32, 0.0, 0);
            open.push(key(0.0, source as u32));
            let mut stopped_at = None;
            while let Some(Reverse(packed)) = open.pop() {
                let (g, cell) = (f32::from_bits((packed >> 32) as u32), packed as u32);
                let i = cell as usize;
                match scores.get(cell) {
                    Some((bg, done)) if done == FINAL || g > bg => continue,
                    _ => {}
                }
                if g > cap {
                    stopped_at = Some(g);
                    break;
                }
                scores.set(cell, g, FINAL);
                if let Some(k) = inside(i) {
                    out[k] = g;
                    if nav.walkable(i) {
                        left -= 1;
                        if left == 0 {
                            break;
                        }
                    }
                }
                let (x, y) = ((i % nav.width) as i64, (i / nav.width) as i64);
                for (&(dx, dy), dist) in D8.iter().zip(D8_DIST) {
                    let (nx, ny) = (x + i64::from(dx), y + i64::from(dy));
                    if nx < 0 || ny < 0 || nx >= nav.width as i64 || ny >= nav.height as i64 {
                        continue;
                    }
                    let j = ny as usize * nav.width + nx as usize;
                    if scores.get(j as u32).is_some_and(|(_, done)| done == FINAL) {
                        continue;
                    }
                    let (a, b) = if reverse { (j, i) } else { (i, j) };
                    let Some(step) = nav.step_seconds(elevation, a, b, dist, trail(b)) else {
                        continue;
                    };
                    let ng = g + step;
                    if scores.get(j as u32).is_none_or(|(bg, _)| ng < bg) {
                        scores.set(j as u32, ng, 0);
                        open.push(key(ng, j as u32));
                    }
                }
            }
            if let Some(g) = stopped_at {
                for (k, t) in out.iter_mut().enumerate() {
                    let c = (y0 + k / aw) * nav.width + x0 + k % aw;
                    if t.is_infinite() && nav.walkable(c) {
                        *t = -g;
                    }
                }
            }
            for (c, &t) in out.iter().enumerate() {
                seconds[c * 2 * sites.len() + j] = t;
            }
        }
        seconds
    }

    #[test]
    fn landmarks_in_less_room_are_the_same_bit_for_bit() {
        // Hills, lakes and islands; areas in the middle and at the edges, small in a large map so
        // that the searches' ground is a box of it, and paces so uneven that some searches stop at
        // their cap with cells still to come, and others end while the water beside the last cell
        // has a time that is not final.
        let side = 150;
        let (mut capped, mut never, mut boxed, mut water) = (0, 0, 0, 0);
        for seed in 0..5u64 {
            let mut map = broken_ground(side, 40 + seed);
            let mut rng = Rng64::seed_from_u64(70 + seed);
            for c in 0..side * side {
                // Fewer lakes than broken ground has, but whole ones.
                if rng.next_f64() < 0.7 {
                    map.water[c] = WATER_LAND;
                }
            }
            for _ in 0..10 {
                let (cx, cy) = (
                    rng.next_u64() as usize % side,
                    rng.next_u64() as usize % side,
                );
                for c in 0..side * side {
                    if (c % side).abs_diff(cx) < 5 && (c / side).abs_diff(cy) < 5 {
                        map.water[c] = WATER_LAKE;
                    }
                }
            }
            // An island in a lake.
            map.water[75 * side + 75] = WATER_LAND;
            for c in 0..side * side {
                let d = (c % side).abs_diff(75).max((c / side).abs_diff(75));
                if d == 1 || d == 2 {
                    map.water[c] = WATER_LAKE;
                }
            }
            // Ground walked at a tenth of the pace in places: a walk across takes longer than
            // three times what the cap reckons.
            let bars: Vec<(u32, f32)> = (0..(side * side) as u32)
                .filter(|&c| (c as usize / side) % 20 < 14)
                .map(|c| (c, 0.05))
                .collect();
            let bars = if seed % 2 == 0 { &bars[..] } else { &[] };
            let nav = NavGrid::with_barriers(&map, params(), &[], 0, None, None, 0, bars, 1);
            let trail = |c: usize| if c % 13 == 4 { 1.0 } else { 0.3 };
            for area in [
                ((60, 60), (80, 78)),
                ((0, 0), (12, 9)),
                ((140, 100), (149, 149)),
                ((0, 0), (149, 149)),
                ((70, 70), (76, 76)),
            ] {
                let ((rx0, ry0), (rx1, ry1)) = nav.landmark_reach(area);
                boxed += usize::from((rx1 - rx0 + 1, ry1 - ry0 + 1) != (side, side));
                let now = nav.landmarks(&map.elevation, &trail, area);
                let then = landmarks_by_whole_map_scores(&nav, &map.elevation, &trail, area, None);
                assert_eq!(now.seconds.len(), then.len());
                for (at, (a, b)) in now.seconds.iter().zip(&then).enumerate() {
                    assert_eq!(
                        a.to_bits(),
                        b.to_bits(),
                        "{at} of {area:?}, {seed}: {a} {b}"
                    );
                    let c = at / (2 * now.count);
                    let cell = (now.y0 + c / now.w) * side + now.x0 + c % now.w;
                    capped += usize::from(*a < 0.0);
                    never += usize::from(a.is_infinite() && nav.walkable(cell));
                    // Water no walk leaves in time: neither a time nor a bound.
                    water += usize::from(at % 2 == 1 && a.is_infinite() && !nav.walkable(cell));
                }
            }
        }
        assert!(
            capped > 100 && never > 10 && boxed > 5 && water > 10,
            "{capped} stopped at the cap, {never} with no way, {boxed} boxes, {water} in water"
        );
    }

    #[test]
    fn a_travel_field_keeps_only_the_ground_it_reached_and_answers_the_same() {
        let side = 120;
        let mut smaller = 0;
        for seed in 0..6u64 {
            let map = broken_ground(side, seed);
            let nav = NavGrid::new(&map, params());
            let trail = |c: usize| if c.is_multiple_of(11) { 1.0 } else { 0.0 };
            let mut rng = Rng64::seed_from_u64(seed);
            let mut last: Option<(TravelField, TravelField)> = None;
            // Corners and edges of the map, then anywhere.
            let corners = [0, side - 1, side * (side - 1), side * side - 1, side / 2];
            let anywhere: Vec<usize> = (0..20)
                .map(|_| rng.next_u64() as usize % (side * side))
                .collect();
            for from in corners.into_iter().chain(anywhere) {
                let limit = 60.0 + (rng.next_f64() * 500.0) as f32;
                let trimmed = nav.travel_field(&map.elevation, from, limit, &trail);
                let whole = nav.travel_field_untrimmed(&map.elevation, from, limit, &trail);
                let check = |a: &TravelField, b: &TravelField| {
                    assert_eq!(a.cells(), b.cells());
                    assert_eq!(a.reach_box(), b.reach_box());
                    for c in 0..side * side {
                        let bits = |f: &TravelField| f.seconds_to(c).map(f32::to_bits);
                        assert_eq!(bits(a), bits(b), "cell {c}");
                    }
                    assert!(a.iter().eq(b.iter()));
                    for within in [0.0, limit * 0.5, limit * 2.0] {
                        assert_eq!(a.within_by_cell(within), b.within_by_cell(within));
                    }
                    // Its box is the ground it reached and a cell more each way, if so much.
                    let ((x0, y0), (x1, y1)) = a.reach_box().expect("it reaches its start");
                    assert_eq!((a.x0, a.y0), (x0, y0));
                    assert_eq!((a.w, a.h), (x1 - x0 + 1, y1 - y0 + 1));
                    assert_eq!(a.reached.capacity(), a.reached.len());
                };
                check(&trimmed, &whole);
                smaller += usize::from(trimmed.seconds.len() < whole.seconds.len());
                if let Some((near, near_whole)) = &last {
                    check(
                        &near.composed(&trimmed, 90.0),
                        &near_whole.composed(&whole, 90.0),
                    );
                    check(&TravelField::default().composed(&trimmed, 5.0), &{
                        TravelField::default().composed(&whole, 5.0)
                    });
                }
                last = Some((trimmed, whole));
            }
        }
        assert!(smaller > 50, "{smaller} fields took less room");
    }
}
