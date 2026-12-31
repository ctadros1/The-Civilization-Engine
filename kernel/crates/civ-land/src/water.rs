//! Water under the ground, and rivers by the day (M6a slice AY; ADR-0021 §1–§2; research 03-02
//! §1.1, §1.3, §2.2, §5.1–5.2).
//!
//! What the reference soil cannot hold on a day (its surplus, [`crate::weather::DayWater`]) is
//! split: a share drains down to the shallow aquifer and the rest runs off at once. The aquifer
//! keeps one head per habitat patch (128 m at 8 m cells, inside 03-02 §5.1's 64–128 m) on 03-02
//! §1.3's storage equation: `Sy A dh/dt = R A + Σ C (h_j − h) + C_w (stage − h)`, with recharge,
//! exchange with the four neighbouring patches, and exchange with the river, lake or sea in a
//! patch. Where the head reaches the lowest ground of a patch, the water seeps out there. What
//! reaches the water and what runs off enter one runoff store for the world, which drains by a
//! recession; its outflow against the landscape's mean surplus is the day's flow factor, which
//! scales each reach's mean discharge (a simplification of 03-02 §1.1: one store and one weather
//! for the map). The heads and the store are saved; everything else is derived from the map,
//! the content and the world's seed. Each unit of ground (alluvium, weathered rock) draws its
//! conductivity and specific yield once for a world, within 03-02 §2.2's priors. Springs are
//! derived from the heads, never saved.
//!
//! Volumes are cubic metres, heads and elevations metres above the map's datum, time in days.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::thread::JoinHandle;

use civ_core::rng::Rng64;
use civ_core::time::DAYS_PER_YEAR;
use civ_world::{WATER_LAKE, WATER_LAND, WATER_OCEAN, WorldMap};

use crate::weather::month_of;
use crate::{HabitatRule, Patches};

/// Purpose tag for the aquifer's draws.
const PURPOSE_AQUIFER: u64 = 0x0061_7175_6966_6572; // "aquifer"

/// The most explicit sub-steps a day is split into; a world whose ground would need more is
/// stepped with this many, each as large as is stable for the fastest patch.
const MAX_SUBSTEPS: u32 = 2000;

/// Gauss–Seidel over-relaxation for settling the heads (projected SOR).
const SETTLE_OMEGA: f64 = 1.85;

/// Settling stops once no head moves more than this in a sweep, metres.
const SETTLE_TOLERANCE_M: f64 = 1e-5;

/// Settling stops after this many sweeps whatever is left.
const SETTLE_SWEEPS: u32 = 50_000;

/// How high terrain cell `cell` stands to one who looks at it, metres: a lake's surface, the
/// sea's, and elsewhere the ground or the river on it. Never a lake's bed.
pub fn surface_m(map: &WorldMap, cell: usize) -> f64 {
    let ground = map.elevation.get(cell).map_or(0.0, |&z| f64::from(z));
    match map.water.get(cell) {
        Some(&WATER_OCEAN) => f64::from(map.sea_level_m),
        Some(&WATER_LAKE) => map
            .lake_id
            .get(cell)
            .and_then(|&id| map.lakes.get((id as usize).checked_sub(1)?))
            .map_or(ground, |l| f64::from(l.level_m)),
        _ => ground,
    }
}

/// One unit of ground the aquifer lies in, by the habitats over it (ADR-0021 §2).
#[derive(Clone, Debug, PartialEq)]
pub struct AquiferUnit {
    /// What it is, for the observer: "alluvial sand".
    pub name: String,
    /// Habitat ids it lies under; empty for every habitat no earlier unit names.
    pub habitats: Vec<String>,
    /// Least and most hydraulic conductivity, m/day: a world's is drawn between them, evenly in
    /// its logarithm (03-02 §2.2).
    pub k_m_day: [f64; 2],
    /// Least and most specific yield: a world's is drawn evenly between them (03-02 §2.2).
    pub specific_yield: [f64; 2],
    /// Its saturated thickness, metres: its transmissivity is its conductivity times this.
    pub thickness_m: f64,
}

/// How what is shed from people moves through a landscape's ground and water (M6a slice AZ,
/// step two; ADR-0021 §4; research 12-02 §5.2-§5.3, 03-02 §1.6). Every share is a tuning value:
/// the research gives the structure (sparse links with a travel time and decay, runoff off the
/// ground, concentration as load over litres), not the numbers for this landscape.
#[derive(Clone, Debug, PartialEq)]
pub struct ContaminationParams {
    /// The share of a heap's load a day's surplus washes off, per mm of surplus, and the most it
    /// washes off in a day.
    pub wash_per_mm: f64,
    pub wash_max: f64,
    /// How far downslope what washes off a heap reaches a wellhead or a bank, metres.
    pub runoff_radius_m: f64,
    /// The share of a heap's load that soaks into the ground a day.
    pub seep_per_day: f64,
    /// How far down the water table's slope what soaks in may reach a well or a river, metres,
    /// and the share of it that does (the rest is held or lost in the ground).
    pub link_radius_m: f64,
    pub capture_share: f64,
    /// The least slope taken for the water table, so ground that is level at the map's grain
    /// still carries water along (03-02 §1.6's illustration takes 0.01).
    pub min_gradient: f64,
    /// Litres of their household's water each person drinks a day: what carries a dose of it.
    pub drink_l_per_day: f64,
    /// The share of what someone shedding sheds over an hour of making food that goes onto the
    /// food they make (ADR-0045); 0, none.
    pub food_share: f64,
}

impl Default for ContaminationParams {
    fn default() -> ContaminationParams {
        ContaminationParams {
            wash_per_mm: 0.01,
            wash_max: 0.5,
            runoff_radius_m: 30.0,
            seep_per_day: 0.02,
            link_radius_m: 30.0,
            capture_share: 0.1,
            min_gradient: 0.005,
            drink_l_per_day: 3.0,
            food_share: 0.0,
        }
    }
}

/// How a landscape's water moves under the ground and down its rivers (ADR-0021 §1–§2).
#[derive(Clone, Debug, PartialEq)]
pub struct WaterParams {
    /// The share of the reference soil's surplus that drains down to the aquifer; the rest runs
    /// off at once (03-02 §1.1).
    pub recharge_share: f64,
    /// The runoff store's recession, days: each day it lets go `1 − e^(−1/k)` of what it holds.
    pub recession_days: f64,
    /// The least a spring flows to be a source, m³ a day.
    pub spring_min_m3_day: f64,
    /// Units of ground, first match wins; the last should name no habitats.
    pub units: Vec<AquiferUnit>,
}

impl Default for WaterParams {
    /// A landscape of one unit of ground, an alluvial sand under everything, for tests and
    /// profiles that give none.
    fn default() -> WaterParams {
        WaterParams {
            recharge_share: 0.5,
            recession_days: 3.0,
            spring_min_m3_day: 0.5,
            units: vec![AquiferUnit {
                name: "alluvial sand".to_owned(),
                habitats: Vec::new(),
                k_m_day: [1.0, 10.0],
                specific_yield: [0.15, 0.3],
                thickness_m: 10.0,
            }],
        }
    }
}

impl WaterParams {
    /// The unit of ground under habitat `class` of `habitats`: the first that names it, or the
    /// first that names none.
    pub fn unit_of(&self, habitats: &[HabitatRule], class: u8) -> usize {
        let id = habitats.get(usize::from(class)).map(|h| h.id.as_str());
        self.units
            .iter()
            .position(|u| id.is_some_and(|id| u.habitats.iter().any(|h| h == id)))
            .or_else(|| self.units.iter().position(|u| u.habitats.is_empty()))
            .unwrap_or(0)
    }
}

/// The aquifer as a world's ground makes it: derived from the map, the content and the seed,
/// never saved.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Aquifer {
    /// Patches west–east and north–south.
    pub cols: u32,
    pub rows: u32,
    /// Each unit's conductivity, m/day, and specific yield, as drawn for this world.
    pub unit_k_m_day: Vec<f64>,
    pub unit_sy: Vec<f64>,
    /// Each patch's unit of ground.
    pub unit: Vec<u8>,
    /// Each patch's transmissivity, m²/day: its unit's conductivity times its thickness.
    pub t: Vec<f64>,
    /// Each patch's land area, m²: recharge falls on it and its head stores water over it.
    pub land_m2: Vec<f64>,
    /// Each patch's specific yield times its land area, m² (what a metre of head holds).
    pub storage_m2: Vec<f64>,
    /// The lowest land cell of each patch, and its elevation: where the head reaches the ground
    /// first. `None` for a patch of water alone.
    pub seep: Vec<Option<(u32, f32)>>,
    /// The water level in each patch with water cells, metres: the mean of its river beds, lake
    /// levels and the sea level over its water cells.
    pub stage: Vec<Option<f64>>,
    /// Conductance to the patch east and the patch south, m²/day (0 at the map's edge).
    pub c_east: Vec<f64>,
    pub c_south: Vec<f64>,
    /// Conductance between a patch and its water, m²/day.
    pub c_water: Vec<f64>,
    /// Explicit sub-steps a day is lived in.
    pub substeps: u32,
    /// The map's land area, m².
    pub total_land_m2: f64,
}

impl Aquifer {
    /// Derives a world's aquifer: each unit's conductivity and specific yield drawn from `seed`,
    /// each patch's unit from its habitat, its lowest land, its water and the conductances
    /// between them.
    pub fn derive(
        map: &WorldMap,
        patches: &Patches,
        habitats: &[HabitatRule],
        params: &WaterParams,
        seed: u64,
    ) -> Aquifer {
        let (cols, rows) = (patches.cols as usize, patches.rows as usize);
        let n = cols * rows;
        let mut unit_k = Vec::with_capacity(params.units.len());
        let mut unit_sy = Vec::with_capacity(params.units.len());
        for (u, unit) in params.units.iter().enumerate() {
            let mut rng = Rng64::from_key(&[seed, PURPOSE_AQUIFER, u as u64]);
            let (lo, hi) = (unit.k_m_day[0].max(1e-12), unit.k_m_day[1].max(1e-12));
            let k = (lo.ln() + (hi.ln() - lo.ln()) * rng.next_f64()).exp();
            let (a, b) = (unit.specific_yield[0], unit.specific_yield[1]);
            let sy = (a + (b - a) * rng.next_f64()).max(1e-4);
            unit_k.push(k);
            unit_sy.push(sy);
        }
        let unit: Vec<u8> = (0..n)
            .map(|p| {
                let class = patches.class.get(p).copied().unwrap_or(0);
                params.unit_of(habitats, class).min(usize::from(u8::MAX)) as u8
            })
            .collect();
        let cell_m2 = f64::from(map.cell_size_m) * f64::from(map.cell_size_m);
        let mut land_cells = vec![0u32; n];
        let mut seep: Vec<Option<(u32, f32)>> = vec![None; n];
        let mut stage_sum = vec![0.0f64; n];
        let mut water_cells = vec![0u32; n];
        for i in 0..map.cell_count() {
            let p = patches.of_cell(i, map.width);
            if p >= n {
                continue;
            }
            let z = map.elevation[i];
            match map.water[i] {
                WATER_LAND => {
                    land_cells[p] += 1;
                    if seep[p].is_none_or(|(_, s)| z < s) {
                        seep[p] = Some((i as u32, z));
                    }
                }
                _ => {
                    water_cells[p] += 1;
                    stage_sum[p] += surface_m(map, i);
                }
            }
        }
        let t: Vec<f64> = unit
            .iter()
            .map(|&u| {
                let u = usize::from(u);
                unit_k.get(u).copied().unwrap_or(0.0)
                    * params.units.get(u).map_or(0.0, |x| x.thickness_m.max(0.0))
            })
            .collect();
        // Between square patches the interface is as wide as the patches are apart, so a
        // conductance is a transmissivity: the harmonic mean of the two (03-02 §1.3).
        let between = |a: f64, b: f64| {
            if a + b > 0.0 {
                2.0 * a * b / (a + b)
            } else {
                0.0
            }
        };
        let mut c_east = vec![0.0; n];
        let mut c_south = vec![0.0; n];
        for y in 0..rows {
            for x in 0..cols {
                let p = y * cols + x;
                if x + 1 < cols {
                    c_east[p] = between(t[p], t[p + 1]);
                }
                if y + 1 < rows {
                    c_south[p] = between(t[p], t[p + cols]);
                }
            }
        }
        let patch_m = f64::from(patches.patch_cells) * f64::from(map.cell_size_m);
        let stage: Vec<Option<f64>> = (0..n)
            .map(|p| (water_cells[p] > 0).then(|| stage_sum[p] / f64::from(water_cells[p])))
            .collect();
        // Water crossing a patch lies about half a patch from its middle: a channel the patch's
        // length across exchanges with it as two of its own interfaces would (a design prior).
        let c_water: Vec<f64> = (0..n)
            .map(|p| {
                if water_cells[p] == 0 {
                    return 0.0;
                }
                let length = f64::from(water_cells[p]) * f64::from(map.cell_size_m);
                t[p] * (2.0 * length / patch_m.max(1e-9)).min(4.0)
            })
            .collect();
        let land_m2: Vec<f64> = land_cells.iter().map(|&c| f64::from(c) * cell_m2).collect();
        let storage_m2: Vec<f64> = (0..n)
            .map(|p| land_m2[p] * unit_sy.get(usize::from(unit[p])).copied().unwrap_or(0.1))
            .collect();
        // The largest stable sub-step of the explicit update, from the patch whose storage
        // empties fastest into its neighbours and its water.
        let mut fastest: f64 = 0.0;
        for y in 0..rows {
            for x in 0..cols {
                let p = y * cols + x;
                if storage_m2[p] <= 0.0 {
                    continue;
                }
                let mut c = c_east[p] + c_south[p] + c_water[p];
                if x > 0 {
                    c += c_east[p - 1];
                }
                if y > 0 {
                    c += c_south[p - cols];
                }
                fastest = fastest.max(c / storage_m2[p]);
            }
        }
        let substeps = ((fastest / 0.9).ceil() as u32).clamp(1, MAX_SUBSTEPS);
        Aquifer {
            cols: patches.cols,
            rows: patches.rows,
            unit_k_m_day: unit_k,
            unit_sy,
            unit,
            t,
            total_land_m2: land_m2.iter().sum(),
            land_m2,
            storage_m2,
            seep,
            stage,
            c_east,
            c_south,
            c_water,
            substeps,
        }
    }

    /// Number of patches.
    pub fn len(&self) -> usize {
        self.unit.len()
    }

    /// Whether there are no patches.
    pub fn is_empty(&self) -> bool {
        self.unit.is_empty()
    }

    /// Whether patch `p`'s head is fixed at its water's level: a patch of water alone.
    fn fixed(&self, p: usize) -> bool {
        self.storage_m2[p] <= 0.0
    }

    /// The flow into patch `p` from its neighbours and its water at heads `h`, m³/day, and the
    /// part of it from its water (negative when the patch gives water to the river).
    fn inflow(&self, h: &[f64], p: usize) -> (f64, f64) {
        let cols = self.cols as usize;
        let (x, y) = (p % cols, p / cols);
        let mut q = 0.0;
        if x + 1 < cols {
            q += self.c_east[p] * (h[p + 1] - h[p]);
        }
        if x > 0 {
            q += self.c_east[p - 1] * (h[p - 1] - h[p]);
        }
        if y + 1 < self.rows as usize {
            q += self.c_south[p] * (h[p + cols] - h[p]);
        }
        if y > 0 {
            q += self.c_south[p - cols] * (h[p - cols] - h[p]);
        }
        let from_water = self.stage[p].map_or(0.0, |s| self.c_water[p] * (s - h[p]));
        (q + from_water, from_water)
    }
}

/// An aquifer laid out for the many sub-steps of a day: what each patch's sub-step reads, a number
/// a patch, so that a row of patches is worked through without a question asked of each. It gives
/// the very heads and volumes, to the bit, that asking every patch would ([`Aquifer::inflow`]).
struct Bed {
    /// Conductance to the patch's water, and that water's level: nothing where it has none.
    c_water: Vec<f64>,
    stage: Vec<f64>,
    /// What a metre of head holds, the head the water seeps out over, and 1. A patch of water alone
    /// has no head to move: 1, no height, and nothing.
    storage_m2: Vec<f64>,
    top: Vec<f64>,
    moves: Vec<f64>,
    /// The patches that trade with water, in order.
    wet: Vec<u32>,
    /// A row's conductance over the map's edge.
    none: Vec<f64>,
}

impl Bed {
    fn of(aq: &Aquifer) -> Bed {
        let each = |f: &dyn Fn(usize) -> f64| (0..aq.len()).map(f).collect::<Vec<f64>>();
        Bed {
            c_water: each(&|p| aq.stage[p].map_or(0.0, |_| aq.c_water[p])),
            stage: each(&|p| aq.stage[p].unwrap_or(0.0)),
            storage_m2: each(&|p| if aq.fixed(p) { 1.0 } else { aq.storage_m2[p] }),
            top: each(&|p| match aq.seep[p] {
                Some((_, z)) if !aq.fixed(p) => f64::from(z),
                _ => f64::INFINITY,
            }),
            moves: each(&|p| if aq.fixed(p) { 0.0 } else { 1.0 }),
            wet: (0..aq.len())
                .filter(|&p| aq.fixed(p) || aq.stage[p].is_some())
                .map(|p| p as u32)
                .collect(),
            none: vec![0.0; aq.cols as usize],
        }
    }

    /// What each patch of `aq` gains a day at heads `h` under `r` metres of recharge, m³, into
    /// `gain`.
    fn gains(&self, aq: &Aquifer, h: &[f64], r: f64, gain: &mut [f64]) {
        let cols = aq.cols as usize;
        for at in (0..h.len()).step_by(cols.max(1)) {
            // The first and the last of a row have a map's edge beside them.
            for p in [at, at + cols - 1] {
                gain[p] = (aq.inflow(h, p).0 + r * aq.land_m2[p]) * self.moves[p];
            }
            if cols < 3 {
                continue;
            }
            let row = at + 1..at + cols - 1;
            let n = row.len();
            let (above, north) = if at == 0 {
                (&h[row.clone()], &self.none[..n])
            } else {
                let up = row.start - cols..row.end - cols;
                (&h[up.clone()], &aq.c_south[up])
            };
            let (below, south) = if at + cols == h.len() {
                (&h[row.clone()], &self.none[..n])
            } else {
                (
                    &h[row.start + cols..row.end + cols],
                    &aq.c_south[row.clone()],
                )
            };
            let (here, west, east) = (&h[row.clone()], &h[at..][..n], &h[at + 2..][..n]);
            let (c_west, c_east) = (&aq.c_east[at..][..n], &aq.c_east[row.clone()]);
            let (c_water, stage) = (&self.c_water[row.clone()], &self.stage[row.clone()]);
            let (land, moves) = (&aq.land_m2[row.clone()], &self.moves[row.clone()]);
            for (i, gain) in gain[row].iter_mut().enumerate() {
                // In the order of [`Aquifer::inflow`], so that the sums round as it does.
                let q = 0.0
                    + c_east[i] * (east[i] - here[i])
                    + c_west[i] * (west[i] - here[i])
                    + south[i] * (below[i] - here[i])
                    + north[i] * (above[i] - here[i])
                    + c_water[i] * (stage[i] - here[i]);
                *gain = (q + r * land[i]) * moves[i];
            }
        }
    }

    /// Moves the heads `h` by `dt` days of `gain`, and adds what seeps out where they would stand
    /// over the ground to `seeped_m3`.
    fn rise(&self, dt: f64, gain: &[f64], h: &mut [f64], seeped_m3: &mut f64) {
        /// Patches moved at once: few of them seep, and most lots hold none that does.
        const LOT: usize = 64;
        let lots = h.chunks_mut(LOT).zip(gain.chunks(LOT));
        let ground = self.storage_m2.chunks(LOT).zip(self.top.chunks(LOT));
        for ((h, gain), (storage, top)) in lots.zip(ground) {
            let mut over = 0;
            for (((h, gain), storage), top) in h.iter_mut().zip(gain).zip(storage).zip(top) {
                *h += gain * dt / storage;
                over |= u64::from(*h > *top);
            }
            if over == 0 {
                continue;
            }
            for ((h, storage), top) in h.iter_mut().zip(storage).zip(top) {
                if *h > *top {
                    *seeped_m3 += (*h - top) * storage;
                    *h = *top;
                }
            }
        }
    }
}

/// What a day did to the world's water.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WaterDay {
    /// Recharge reaching the aquifer, m³.
    pub recharge_m3: f64,
    /// Groundwater reaching rivers, lakes and the sea, net of what they lost to it, m³.
    pub to_water_m3: f64,
    /// Groundwater seeping out where heads reached the ground, m³.
    pub seeped_m3: f64,
    /// What the runoff store let go, mm over the map's land.
    pub flow_mm: f64,
}

/// A spring: where the head stands at the lowest ground of a patch off the water, and what
/// flows to it (derived from the heads, never saved).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spring {
    /// Its patch.
    pub patch: u32,
    /// The terrain cell it rises at.
    pub cell: u32,
    /// What flows to it from the patches round it at today's heads, m³ a day.
    pub flow_m3_day: f64,
}

/// The world's water under the ground and in its runoff store.
#[derive(Clone, Debug, Default)]
pub struct Water {
    /// The aquifer as the ground makes it. Derived: rebuilt by [`Water::derive`].
    pub aquifer: Aquifer,
    /// The water table's head in each patch, metres. Saved.
    pub heads: Vec<f64>,
    /// Water in the runoff store, mm over the map's land, after today's outflow. Saved.
    pub runoff_mm: f64,
    /// What the reference soil could not hold on the last day lived, mm: what washed off the
    /// ground that day (M6a slice AZ). Set as each day is lived; neither saved nor compared.
    pub last_surplus_mm: f64,
    /// Scratch for a sub-step's inflows. Neither saved nor compared.
    scratch: Vec<f64>,
    /// [`Water::low_flow_share`], once somebody has asked. Neither saved nor compared: it follows
    /// from the ground and the landscape's weather, whatever day it is asked on.
    low: OnceLock<f64>,
    /// The same being worked out before anybody asks ([`Water::work_low_flow_ahead`]).
    ahead: Option<Arc<Ahead>>,
}

/// The rivers' low flow being worked out on a thread of its own, so that no world stands still for
/// it. Whoever asks before it is done waits for what is left; a world let go of stops it.
#[derive(Debug)]
struct Ahead {
    /// The landscape's mean surplus and its years' that it reckons by.
    mean_surplus_mm: f64,
    surpluses: Arc<[f64]>,
    stop: Arc<AtomicBool>,
    work: Mutex<Option<JoinHandle<Option<f64>>>>,
    /// What came of it, once somebody has waited for it.
    done: OnceLock<Option<f64>>,
}

impl Ahead {
    /// What came of it, waited for: `None` if it could not be worked out.
    fn found(&self) -> Option<f64> {
        *self.done.get_or_init(|| {
            let mut work = self.work.lock().unwrap_or_else(PoisonError::into_inner);
            work.take()?.join().ok()?
        })
    }
}

impl Drop for Ahead {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        self.found();
    }
}

impl PartialEq for Water {
    /// Equal when the aquifer, the heads and the store are; the scratch is not compared.
    fn eq(&self, other: &Water) -> bool {
        self.aquifer == other.aquifer
            && self.heads == other.heads
            && self.runoff_mm == other.runoff_mm
    }
}

impl Water {
    /// The aquifer of a world with no heads yet: call [`Water::settle`] to give it some.
    pub fn derive(
        map: &WorldMap,
        patches: &Patches,
        habitats: &[HabitatRule],
        params: &WaterParams,
        seed: u64,
    ) -> Water {
        Water {
            aquifer: Aquifer::derive(map, patches, habitats, params, seed),
            heads: Vec::new(),
            runoff_mm: 0.0,
            last_surplus_mm: 0.0,
            scratch: Vec::new(),
            low: OnceLock::new(),
            ahead: None,
        }
    }

    /// Settles the heads to where a steady mean recharge, `mean_surplus_mm` of surplus a day,
    /// would hold them, and fills the runoff store to what that mean keeps in it. Used when a
    /// world is made and when a save from before groundwater loads (ADR-0021 §2): a world then
    /// lives on from the long-run mean. Returns the sweeps it took.
    pub fn settle(&mut self, params: &WaterParams, mean_surplus_mm: f64) -> u32 {
        self.settle_while(params, mean_surplus_mm, &|| true)
    }

    /// [`Water::settle`], for as long as `go_on` says so.
    fn settle_while(
        &mut self,
        params: &WaterParams,
        mean_surplus_mm: f64,
        go_on: &dyn Fn() -> bool,
    ) -> u32 {
        let aq = &self.aquifer;
        let n = aq.len();
        let r = (mean_surplus_mm.max(0.0) * params.recharge_share.clamp(0.0, 1.0)) / 1000.0;
        // Start full, each head at its lowest ground (or its water), and let it drain.
        let mut h: Vec<f64> = (0..n)
            .map(|p| match (aq.seep[p], aq.stage[p]) {
                (_, Some(s)) if aq.fixed(p) => s,
                (Some((_, z)), _) => f64::from(z),
                (None, Some(s)) => s,
                (None, None) => 0.0,
            })
            .collect();
        let cols = aq.cols as usize;
        let mut sweeps = 0;
        while sweeps < SETTLE_SWEEPS && go_on() {
            sweeps += 1;
            let mut moved: f64 = 0.0;
            for p in 0..n {
                if aq.fixed(p) {
                    continue;
                }
                let (x, y) = (p % cols, p / cols);
                let (mut c, mut ch) = (0.0, r * aq.land_m2[p]);
                if x + 1 < cols {
                    c += aq.c_east[p];
                    ch += aq.c_east[p] * h[p + 1];
                }
                if x > 0 {
                    c += aq.c_east[p - 1];
                    ch += aq.c_east[p - 1] * h[p - 1];
                }
                if y + 1 < aq.rows as usize {
                    c += aq.c_south[p];
                    ch += aq.c_south[p] * h[p + cols];
                }
                if y > 0 {
                    c += aq.c_south[p - cols];
                    ch += aq.c_south[p - cols] * h[p - cols];
                }
                if let Some(s) = aq.stage[p] {
                    c += aq.c_water[p];
                    ch += aq.c_water[p] * s;
                }
                let ground = aq.seep[p].map_or(f64::INFINITY, |(_, z)| f64::from(z));
                // Where nothing drains it, a patch fills to its lowest ground.
                let target = if c > 0.0 { ch / c } else { ground };
                let next = (h[p] + SETTLE_OMEGA * (target - h[p])).min(ground);
                moved = moved.max((next - h[p]).abs());
                h[p] = next;
            }
            if moved < SETTLE_TOLERANCE_M {
                break;
            }
        }
        self.heads = h;
        // In the long run the store lets go its mean input each day: S (e^(1/k) − 1) = mean.
        let k = params.recession_days.max(1e-3);
        self.runoff_mm = mean_surplus_mm.max(0.0) / ((1.0 / k).exp() - 1.0);
        sweeps
    }

    /// Lives a day with `surplus_mm` of surplus from the reference soil: recharge, flow between
    /// patches and to the water, seepage, then the runoff store. Every volume is accounted for:
    /// what the aquifer gains is recharge less what reached the water and what seeped out.
    pub fn day(&mut self, params: &WaterParams, surplus_mm: f64) -> WaterDay {
        let bed = Bed::of(&self.aquifer);
        self.day_over(&bed, params, surplus_mm)
    }

    /// [`Water::day`] over `bed`, its own aquifer's.
    fn day_over(&mut self, bed: &Bed, params: &WaterParams, surplus_mm: f64) -> WaterDay {
        self.last_surplus_mm = surplus_mm.max(0.0);
        let aq = &self.aquifer;
        let n = aq.len();
        let mut out = WaterDay::default();
        if self.heads.len() != n {
            return out;
        }
        let surplus = surplus_mm.max(0.0);
        let share = params.recharge_share.clamp(0.0, 1.0);
        let r = surplus * share / 1000.0;
        let dt = 1.0 / f64::from(aq.substeps.max(1));
        self.scratch.resize(n, 0.0);
        for _ in 0..aq.substeps.max(1) {
            // Every flow from the heads at the start of the sub-step, then every head moves.
            for &p in &bed.wet {
                let p = p as usize;
                if aq.fixed(p) {
                    // A patch of water alone takes in what its neighbours give it.
                    out.to_water_m3 += aq.inflow(&self.heads, p).0 * dt;
                } else {
                    out.to_water_m3 -= bed.c_water[p] * (bed.stage[p] - self.heads[p]) * dt;
                }
            }
            bed.gains(aq, &self.heads, r, &mut self.scratch);
            bed.rise(dt, &self.scratch, &mut self.heads, &mut out.seeped_m3);
        }
        let taking = (0..n).filter(|&p| !aq.fixed(p));
        out.recharge_m3 = taking.map(|p| r * aq.land_m2[p]).sum();
        let land = aq.total_land_m2.max(1.0);
        let input = surplus * (1.0 - share) + (out.to_water_m3 + out.seeped_m3) / land * 1000.0;
        let k = params.recession_days.max(1e-3);
        let held = (self.runoff_mm + input).max(0.0);
        let keep = (-1.0 / k).exp();
        out.flow_mm = held * (1.0 - keep);
        self.runoff_mm = held * keep;
        out
    }

    /// `m3` of water seeping into the ground of patch `p` from a ditch (M6b slice BG): the head
    /// rises by it over the patch's storage. A patch of water alone takes it into its water, and
    /// its head is unchanged.
    pub fn recharge(&mut self, p: usize, m3: f64) {
        if p >= self.heads.len() || self.aquifer.fixed(p) || m3 <= 0.0 {
            return;
        }
        if let Some(&storage) = self.aquifer.storage_m2.get(p)
            && storage > 0.0
        {
            self.heads[p] += m3 / storage;
        }
    }

    /// What the runoff store let go today, mm over the map's land: derived from what it holds
    /// after letting it go.
    pub fn flow_mm(&self, params: &WaterParams) -> f64 {
        let k = params.recession_days.max(1e-3);
        self.runoff_mm * ((1.0 / k).exp() - 1.0)
    }

    /// Today's flow against the landscape's mean: each reach carries its mean discharge times
    /// this. 1 when the landscape has no mean surplus to measure against.
    pub fn flow_factor(&self, params: &WaterParams, mean_surplus_mm: f64) -> f64 {
        if mean_surplus_mm > 0.0 {
            self.flow_mm(params) / mean_surplus_mm
        } else {
            1.0
        }
    }

    /// The flow, against the mean, of the leanest month of a middling year (slice B29): what
    /// `surpluses`, whole years of the landscape's daily surplus, mm, of mean `mean_surplus_mm`,
    /// send down the rivers through this ground from where the mean settles it, a year lived first
    /// to leave the mean behind. The world's own water is neither moved nor read, so a world
    /// loaded says what the world it was saved from did. Worked out once, for whoever asks first,
    /// unless it is being worked out already ([`Water::work_low_flow_ahead`]): years of the map's
    /// ground water, seconds on a large map, and many where one patch is nearly all water and its
    /// few cells of land ask for hundreds of sub-steps a day. 1 with no surplus, or no whole year,
    /// to reckon by.
    pub fn low_flow_share(
        &self,
        params: &WaterParams,
        mean_surplus_mm: f64,
        surpluses: &[f64],
    ) -> f64 {
        *self.low.get_or_init(|| {
            let ahead = self
                .ahead
                .as_ref()
                .filter(|a| a.mean_surplus_mm == mean_surplus_mm && a.surpluses[..] == *surpluses);
            ahead.and_then(|a| a.found()).unwrap_or_else(|| {
                let aquifer = self.aquifer.clone();
                low_flow(aquifer, params, mean_surplus_mm, surpluses, &|| true).unwrap_or(1.0)
            })
        })
    }

    /// Begins to work out [`Water::low_flow_share`] on a thread of its own, unless it is known or
    /// begun. When it is done changes nothing: who asks has the same answer, sooner or later.
    pub fn work_low_flow_ahead(
        &mut self,
        params: &WaterParams,
        mean_surplus_mm: f64,
        surpluses: &[f64],
    ) {
        if self.low.get().is_some() || self.ahead.is_some() {
            return;
        }
        let stop = Arc::new(AtomicBool::new(false));
        let (aquifer, params) = (self.aquifer.clone(), params.clone());
        let (surpluses, stopped) = (Arc::<[f64]>::from(surpluses), Arc::clone(&stop));
        let years = Arc::clone(&surpluses);
        let work = std::thread::Builder::new()
            .name("low-flow".to_owned())
            .spawn(move || {
                let go_on = || !stopped.load(Ordering::Relaxed);
                low_flow(aquifer, &params, mean_surplus_mm, &years, &go_on)
            });
        // Without a thread to spare, whoever asks first works it out.
        self.ahead = work.ok().map(|work| {
            Arc::new(Ahead {
                mean_surplus_mm,
                surpluses,
                stop,
                work: Mutex::new(Some(work)),
                done: OnceLock::new(),
            })
        });
    }

    /// Waits for what [`Water::work_low_flow_ahead`] began, and asks nothing: a save says no more for
    /// it.
    pub fn wait_for_low_flow(&self) {
        if let Some(ahead) = &self.ahead {
            ahead.found();
        }
    }

    /// Whether the rivers' low flow is known, or has been waited for, so that whoever asks waits for
    /// nothing: for tests.
    #[doc(hidden)]
    pub fn low_flow_at_hand(&self) -> bool {
        let done = |a: &Arc<Ahead>| a.done.get().is_some();
        self.low.get().is_some() || self.ahead.as_ref().is_some_and(done)
    }

    /// The rivers' low flow, if somebody has asked for it: what a save keeps, so that a world loaded
    /// does not work it out again. Never what is still, or already, worked out ahead unasked: that
    /// would have a save say how fast its machine was.
    pub fn low_flow_asked(&self) -> Option<f64> {
        self.low.get().copied()
    }

    /// Whether the rivers' low flow is known or being worked out, so that whoever asks waits for
    /// what is left of it at most: for tests.
    #[doc(hidden)]
    pub fn low_flow_begun(&self) -> bool {
        self.low.get().is_some() || self.ahead.is_some()
    }

    /// Takes `share`, a save's [`Water::low_flow_asked`], for the rivers' low flow.
    pub fn know_low_flow(&mut self, share: f64) {
        self.low = OnceLock::from(share);
    }

    /// Forgets the rivers' low flow, a save's of other content: the ground and the weather it was
    /// worked out from may be others now.
    pub fn forget_low_flow(&mut self) {
        self.low = OnceLock::new();
    }

    /// The head under patch `p`, metres, if the aquifer has heads.
    pub fn head(&self, p: usize) -> Option<f64> {
        self.heads.get(p).copied()
    }

    /// The spring in patch `p` today, if it has one: a patch off the water whose head stands at
    /// its lowest ground, where what flows to it from the patches round it at today's heads is at
    /// least `spring_min_m3_day`.
    pub fn spring_at(&self, params: &WaterParams, p: usize) -> Option<Spring> {
        let aq = &self.aquifer;
        if self.heads.len() != aq.len() || p >= aq.len() {
            return None;
        }
        let (Some((cell, z)), None) = (aq.seep[p], aq.stage[p]) else {
            return None;
        };
        if self.heads[p] < f64::from(z) - 1e-6 {
            return None;
        }
        let cols = aq.cols as usize;
        let (x, y) = (p % cols, p / cols);
        let mut q = 0.0;
        let mut add = |c: f64, other: usize| {
            q += (c * (self.heads[other] - self.heads[p])).max(0.0);
        };
        if x + 1 < cols {
            add(aq.c_east[p], p + 1);
        }
        if x > 0 {
            add(aq.c_east[p - 1], p - 1);
        }
        if y + 1 < aq.rows as usize {
            add(aq.c_south[p], p + cols);
        }
        if y > 0 {
            add(aq.c_south[p - cols], p - cols);
        }
        (q >= params.spring_min_m3_day).then_some(Spring {
            patch: p as u32,
            cell,
            flow_m3_day: q,
        })
    }

    /// The springs today, in patch order ([`Water::spring_at`]).
    pub fn springs(&self, params: &WaterParams) -> Vec<Spring> {
        (0..self.aquifer.len())
            .filter_map(|p| self.spring_at(params, p))
            .collect()
    }

    /// What is wrong with saved water state for the aquifer, if anything.
    pub fn problems(&self) -> Vec<String> {
        let mut out = Vec::new();
        if !self.heads.is_empty() && self.heads.len() != self.aquifer.len() {
            out.push(format!(
                "the water table has {} heads for {} patches",
                self.heads.len(),
                self.aquifer.len()
            ));
        }
        if self.heads.iter().any(|h| !h.is_finite()) {
            out.push("the water table has a head that is not a number".to_owned());
        }
        if !(self.runoff_mm.is_finite() && self.runoff_mm >= 0.0) {
            out.push("the runoff store holds an invalid amount".to_owned());
        }
        out
    }
}

/// [`Water::low_flow_share`] over `aquifer`, for as long as `go_on` says so; `None` if it stopped.
fn low_flow(
    aquifer: Aquifer,
    params: &WaterParams,
    mean_surplus_mm: f64,
    surpluses: &[f64],
    go_on: &dyn Fn() -> bool,
) -> Option<f64> {
    let year = DAYS_PER_YEAR as usize;
    if mean_surplus_mm <= 0.0 || surpluses.len() < year {
        return Some(1.0);
    }
    let bed = Bed::of(&aquifer);
    let mut water = Water {
        aquifer,
        ..Water::default()
    };
    water.settle_while(params, mean_surplus_mm, go_on);
    for &mm in &surpluses[..year] {
        if !go_on() {
            return None;
        }
        water.day_over(&bed, params, mm);
    }
    let mut leanest = Vec::with_capacity(surpluses.len() / year);
    for days in surpluses.chunks_exact(year) {
        let mut months = [(0.0f64, 0.0f64); 12];
        for (d, &mm) in days.iter().enumerate() {
            if !go_on() {
                return None;
            }
            water.day_over(&bed, params, mm);
            let (sum, n) = &mut months[month_of(d as i64)];
            *sum += water.flow_factor(params, mean_surplus_mm);
            *n += 1.0;
        }
        let means = months.iter().filter(|m| m.1 > 0.0).map(|m| m.0 / m.1);
        leanest.push(means.fold(f64::INFINITY, f64::min));
    }
    leanest.sort_by(f64::total_cmp);
    Some((leanest[(leanest.len() - 1) / 2] + leanest[leanest.len() / 2]) / 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An aquifer of `cols` × `rows` patches of 128 m, every patch of one unit with conductance
    /// `c` to each neighbour and specific yield `sy`, its lowest ground at `ground`; patches in
    /// `water` hold a river at `stage` and exchange with it at `c`.
    fn aquifer(
        cols: u32,
        rows: u32,
        c: f64,
        sy: f64,
        ground: impl Fn(usize) -> f32,
        water: &[(usize, f64)],
    ) -> Aquifer {
        let n = (cols * rows) as usize;
        let area = 128.0 * 128.0;
        let mut aq = Aquifer {
            cols,
            rows,
            unit_k_m_day: vec![c / 10.0],
            unit_sy: vec![sy],
            unit: vec![0; n],
            t: vec![c; n],
            land_m2: vec![area; n],
            storage_m2: vec![area * sy; n],
            seep: (0..n).map(|p| Some((p as u32, ground(p)))).collect(),
            stage: vec![None; n],
            c_east: vec![0.0; n],
            c_south: vec![0.0; n],
            c_water: vec![0.0; n],
            substeps: 1,
            total_land_m2: area * n as f64,
        };
        let (cols, rows) = (cols as usize, rows as usize);
        for y in 0..rows {
            for x in 0..cols {
                let p = y * cols + x;
                if x + 1 < cols {
                    aq.c_east[p] = c;
                }
                if y + 1 < rows {
                    aq.c_south[p] = c;
                }
            }
        }
        for &(p, s) in water {
            aq.stage[p] = Some(s);
            aq.c_water[p] = c;
        }
        let fastest = (0..n)
            .map(|p| {
                let (x, y) = (p % cols, p / cols);
                let mut k = aq.c_east[p] + aq.c_south[p] + aq.c_water[p];
                if x > 0 {
                    k += aq.c_east[p - 1];
                }
                if y > 0 {
                    k += aq.c_south[p - cols];
                }
                k / aq.storage_m2[p]
            })
            .fold(0.0, f64::max);
        aq.substeps = ((fastest / 0.9).ceil() as u32).clamp(1, MAX_SUBSTEPS);
        aq
    }

    fn params(share: f64) -> WaterParams {
        WaterParams {
            recharge_share: share,
            ..WaterParams::default()
        }
    }

    fn water(aq: Aquifer, heads: Vec<f64>) -> Water {
        Water {
            aquifer: aq,
            heads,
            runoff_mm: 0.0,
            last_surplus_mm: 0.0,
            scratch: Vec::new(),
            low: OnceLock::new(),
            ahead: None,
        }
    }

    /// Ten years of `rain(day of the year)` millimetres of surplus.
    fn ten_years(rain: impl Fn(i64) -> f64) -> Vec<f64> {
        (0..10 * DAYS_PER_YEAR)
            .map(|d| rain(d % DAYS_PER_YEAR))
            .collect()
    }

    /// Slice B29: a stream strong in spring and near dry in late summer is weighed at its low
    /// flow, not at its mean, and the asking moves no water.
    #[test]
    fn the_leanest_month_of_a_stream_fed_in_spring_is_far_below_one_fed_all_year() {
        let ground = |p: usize| 30.0 - 2.0 * (p % 6) as f32;
        let river: Vec<(usize, f64)> = (0..5).map(|y| (y * 6 + 5, 18.0)).collect();
        let settled = || {
            let mut w = water(aquifer(6, 5, 20.0, 0.15, ground, &river), Vec::new());
            w.settle(&params(0.5), 1.0);
            w
        };
        let p = params(0.5);
        let even = settled();
        let of_even = even.low_flow_share(&p, 1.0, &ten_years(|_| 1.0));
        assert!(
            (of_even - 1.0).abs() < 1e-2,
            "even rain, even flow: {of_even}"
        );
        // The same water a year, all of it in ninety days of spring.
        let spring = |d: i64| {
            let wet = (60..150).contains(&d);
            if wet {
                DAYS_PER_YEAR as f64 / 90.0
            } else {
                0.0
            }
        };
        let fed = settled();
        let low = fed.low_flow_share(&p, 1.0, &ten_years(spring));
        assert!(low > 0.0 && low < 0.5 * of_even, "{low} against {of_even}");
        assert!(fed == settled(), "the asking moved the water");
        // It is the landscape's, not the day's: asked in a flood it says the same.
        let mut later = settled();
        for _ in 0..20 {
            later.day(&p, 30.0);
        }
        assert_eq!(later.low_flow_share(&p, 1.0, &ten_years(spring)), low);
        // With nothing to reckon by, the mean.
        assert_eq!(settled().low_flow_share(&p, 0.0, &ten_years(spring)), 1.0);
        assert_eq!(settled().low_flow_share(&p, 1.0, &[]), 1.0);
    }

    /// A day asked patch by patch, as [`Water::day`] was worked before [`Bed`] (2026-12-31): the
    /// heads after it, and what reached the water and what seeped out.
    fn day_by_patches(aq: &Aquifer, h: &mut [f64], r: f64) -> (f64, f64) {
        let dt = 1.0 / f64::from(aq.substeps);
        let mut gain = vec![0.0; aq.len()];
        let (mut to_water, mut seeped) = (0.0, 0.0);
        for _ in 0..aq.substeps {
            for (p, gain) in gain.iter_mut().enumerate() {
                let (q, from_water) = aq.inflow(h, p);
                *gain = if aq.fixed(p) {
                    to_water += q * dt;
                    0.0
                } else {
                    to_water -= from_water * dt;
                    q + r * aq.land_m2[p]
                };
            }
            for p in (0..aq.len()).filter(|&p| !aq.fixed(p)) {
                h[p] += gain[p] * dt / aq.storage_m2[p];
                if let Some((_, z)) = aq.seep[p]
                    && h[p] > f64::from(z)
                {
                    seeped += (h[p] - f64::from(z)) * aq.storage_m2[p];
                    h[p] = f64::from(z);
                }
            }
        }
        (to_water, seeped)
    }

    /// Slice B29, the reading of 2026-12-31: a row of patches worked through at once comes to the
    /// very heads and volumes that asking each does, whatever the map's shape, its water and its
    /// edges; the save's heads, and all that lives by them, are not moved by it.
    #[test]
    fn a_day_by_rows_is_the_day_by_patches_to_the_bit() {
        for (cols, rows) in [(1, 1), (1, 7), (2, 5), (3, 3), (9, 6), (70, 4)] {
            let ground = |p: usize| 30.0 - 0.7 * (p % 9) as f32 + 0.31 * (p % 4) as f32;
            let n = (cols * rows) as usize;
            let wet: Vec<(usize, f64)> = (0..n).step_by(4).map(|p| (p, 24.0)).collect();
            let mut aq = aquifer(cols, rows, 37.0, 0.13, ground, &wet);
            // Some of it is water alone, and one patch has a few cells of land.
            for p in (0..n).step_by(8) {
                aq.land_m2[p] = 0.0;
                aq.storage_m2[p] = 0.0;
                aq.seep[p] = None;
            }
            if n > 4 {
                aq.storage_m2[4] = 20.0;
                aq.substeps = 12;
            }
            let mut heads: Vec<f64> = (0..n).map(|p| f64::from(ground(p)) - 0.4).collect();
            let mut w = water(aq, heads.clone());
            let mut any = 0.0;
            for d in 0..40 {
                let mm = if d % 9 == 0 { 25.0 } else { 0.3 };
                let (to_water, seeped) = day_by_patches(&w.aquifer, &mut heads, mm * 0.5 / 1000.0);
                let day = w.day(&params(0.5), mm);
                let at = format!("{cols} by {rows}, day {d}");
                assert_eq!(day.to_water_m3.to_bits(), to_water.to_bits(), "{at}");
                assert_eq!(day.seeped_m3.to_bits(), seeped.to_bits(), "{at}");
                let same = heads.iter().zip(&w.heads);
                assert!(
                    same.clone().all(|(a, b)| a.to_bits() == b.to_bits()),
                    "{at}"
                );
                any += seeped;
            }
            assert!(n == 1 || any > 0.0, "{cols} by {rows}: nothing seeped");
        }
    }

    /// Slice B29, the reading of 2026-12-31: what the rivers' low flow asks may be worked out before
    /// anybody asks for it, on a thread of its own, and is the same; what is not asked for is not
    /// known, so that no save says how fast its machine was; and a world let go of stops the work.
    #[test]
    fn the_low_flow_worked_out_ahead_is_the_low_flow_and_is_known_only_once_asked() {
        let ground = |p: usize| 30.0 - 2.0 * (p % 6) as f32;
        let river: Vec<(usize, f64)> = (0..5).map(|y| (y * 6 + 5, 18.0)).collect();
        let settled = || {
            let mut w = water(aquifer(6, 5, 20.0, 0.15, ground, &river), Vec::new());
            w.settle(&params(0.5), 1.0);
            w
        };
        let (p, rain) = (params(0.5), ten_years(|d| if d < 90 { 4.0 } else { 0.0 }));
        let asked = settled().low_flow_share(&p, 1.0, &rain);
        let mut ahead = settled();
        ahead.work_low_flow_ahead(&p, 1.0, &rain);
        let work = ahead.ahead.clone().expect("begun");
        assert_eq!(ahead.low_flow_asked(), None, "nobody has asked");
        // Whoever asks has what the thread found: nothing is left there after.
        assert_eq!(
            ahead.low_flow_share(&p, 1.0, &rain).to_bits(),
            asked.to_bits()
        );
        assert_eq!(ahead.low_flow_asked(), Some(asked));
        assert!(
            work.work.lock().expect("whole").is_none(),
            "it was waited for"
        );
        // Nor does it answer for another landscape's years.
        let mut other = settled();
        other.work_low_flow_ahead(&p, 1.0, &ten_years(|_| 1.0));
        assert_eq!(
            other.low_flow_share(&p, 1.0, &rain).to_bits(),
            asked.to_bits()
        );
        // What a save kept is taken at its word, and nothing is worked out for it.
        let mut loaded = settled();
        loaded.know_low_flow(0.25);
        loaded.work_low_flow_ahead(&p, 1.0, &rain);
        assert!(loaded.ahead.is_none());
        assert_eq!(loaded.low_flow_share(&p, 1.0, &rain), 0.25);
        // A world let go of: years of it, and it ends within a day of them.
        let mut long = settled();
        long.aquifer.substeps = MAX_SUBSTEPS;
        long.work_low_flow_ahead(&p, 1.0, &rain);
        let stop = Arc::clone(&long.ahead.as_ref().expect("begun").stop);
        drop(long);
        assert!(stop.load(Ordering::Relaxed));
        assert_eq!(Arc::strong_count(&stop), 1, "the thread has ended");
    }

    #[test]
    fn fifty_millimetres_of_recharge_raise_a_closed_aquifer_of_specific_yield_a_fifth_by_a_quarter_metre()
     {
        // 03-02 §4's storage-equation test: 50 mm of net recharge, Sy 0.20, nothing else.
        let aq = aquifer(1, 1, 0.0, 0.2, |_| 100.0, &[]);
        let mut w = water(aq, vec![10.0]);
        let day = w.day(&params(1.0), 50.0);
        assert!((w.heads[0] - 10.25).abs() < 1e-12, "{}", w.heads[0]);
        assert!((day.recharge_m3 - 0.05 * 128.0 * 128.0).abs() < 1e-9);
        assert_eq!(day.to_water_m3, 0.0);
        assert_eq!(day.seeped_m3, 0.0);
    }

    #[test]
    fn every_cubic_metre_is_accounted_for() {
        // A slope of 5 x 4 patches draining to a river along its foot, wet enough to seep at
        // the top: what the aquifer gains is what was recharged, less what reached the river
        // and what seeped out.
        let ground = |p: usize| 40.0 - 8.0 * (p / 5) as f32;
        let river: Vec<(usize, f64)> = (15..20).map(|p| (p, 15.0)).collect();
        let aq = aquifer(5, 4, 50.0, 0.1, ground, &river);
        let start: Vec<f64> = (0..20).map(|p| f64::from(ground(p)) - 1.0).collect();
        let mut w = water(aq, start);
        let p = params(0.6);
        let (mut recharge, mut out) = (0.0, 0.0);
        for d in 0..60 {
            let stored =
                |w: &Water| -> f64 { (0..20).map(|i| w.heads[i] * w.aquifer.storage_m2[i]).sum() };
            let before = stored(&w);
            let day = w.day(&p, if d % 7 == 0 { 40.0 } else { 0.5 });
            let gained = stored(&w) - before;
            assert!(
                (gained - (day.recharge_m3 - day.to_water_m3 - day.seeped_m3)).abs() < 1e-6,
                "day {d}: gained {gained}, accounted {day:?}"
            );
            recharge += day.recharge_m3;
            out += day.to_water_m3 + day.seeped_m3;
        }
        assert!(recharge > 0.0 && out > 0.0);
    }

    #[test]
    fn settled_heads_hold_under_the_mean_and_the_store_lets_go_the_mean() {
        let ground = |p: usize| 30.0 - 2.0 * (p % 6) as f32;
        let river: Vec<(usize, f64)> = (0..5).map(|y| (y * 6 + 5, 18.0)).collect();
        let aq = aquifer(6, 5, 20.0, 0.15, ground, &river);
        let mut w = water(aq, Vec::new());
        let p = params(0.5);
        let mean = 0.8;
        w.settle(&p, mean);
        assert!((w.flow_factor(&p, mean) - 1.0).abs() < 1e-12);
        let settled = w.heads.clone();
        for (i, h) in settled.iter().enumerate() {
            assert!(
                *h <= f64::from(ground(i)) + 1e-9,
                "patch {i} stands above its ground"
            );
        }
        for _ in 0..30 {
            w.day(&p, mean);
        }
        for (a, b) in settled.iter().zip(&w.heads) {
            assert!(
                (a - b).abs() < 1e-3,
                "settled {a}, after a month at the mean {b}"
            );
        }
        assert!((w.flow_factor(&p, mean) - 1.0).abs() < 1e-3);
    }

    #[test]
    fn a_dry_spell_lowers_the_heads_and_the_flow_and_rain_raises_them() {
        let ground = |p: usize| 30.0 - 2.0 * (p % 6) as f32;
        let river: Vec<(usize, f64)> = (0..5).map(|y| (y * 6 + 5, 18.0)).collect();
        let aq = aquifer(6, 5, 20.0, 0.15, ground, &river);
        let mut w = water(aq, Vec::new());
        let p = params(0.5);
        w.settle(&p, 1.0);
        let wet = w.heads.clone();
        for _ in 0..90 {
            w.day(&p, 0.0);
        }
        let factor = w.flow_factor(&p, 1.0);
        assert!(
            factor < 0.5,
            "after three dry months the rivers run at {factor} of the mean"
        );
        assert!(factor > 0.0, "the ground still feeds them");
        assert!(w.heads.iter().zip(&wet).all(|(d, h)| d <= h));
        assert!(w.heads.iter().zip(&wet).any(|(d, h)| d < &(h - 0.1)));
        w.day(&p, 60.0);
        assert!(
            w.flow_factor(&p, 1.0) > 5.0,
            "a storm's runoff passes at once"
        );
    }

    #[test]
    fn a_spring_rises_where_the_head_meets_the_lowest_ground_off_the_water() {
        // Recharge on a high patch flows to a low one with nothing to drain it but seepage.
        let ground = |p: usize| if p == 0 { 50.0 } else { 20.0 };
        let aq = aquifer(2, 1, 100.0, 0.1, ground, &[]);
        let mut w = water(aq, Vec::new());
        let p = params(1.0);
        w.settle(&p, 1.0);
        assert!(
            (w.heads[1] - 20.0).abs() < 1e-9,
            "the low patch fills to its ground"
        );
        let springs = w.springs(&p);
        assert_eq!(springs.len(), 1);
        assert_eq!(springs[0].patch, 1);
        // What reaches it is the high patch's recharge: 1 mm a day over 128 m square.
        assert!(
            (springs[0].flow_m3_day - 16.384).abs() < 0.01,
            "{springs:?}"
        );
        // A spring below the least flow is no source.
        let p = WaterParams {
            spring_min_m3_day: 20.0,
            ..p
        };
        assert!(w.springs(&p).is_empty());
    }

    #[test]
    fn fast_ground_is_stepped_stably() {
        // Open gravel, 1,000 m/day over 10 m: the explicit step needs many sub-steps a day.
        let ground = |p: usize| 30.0 - (p % 8) as f32;
        let river: Vec<(usize, f64)> = (0..8).map(|y| (y * 8 + 7, 20.0)).collect();
        let aq = aquifer(8, 8, 10_000.0, 0.2, ground, &river);
        assert!(aq.substeps > 1);
        let mut w = water(aq, (0..64).map(|p| f64::from(ground(p))).collect());
        let p = params(0.5);
        for d in 0..200 {
            w.day(&p, if d % 10 == 0 { 30.0 } else { 0.0 });
            assert!(
                w.heads
                    .iter()
                    .all(|h| h.is_finite() && *h > 0.0 && *h < 31.0)
            );
        }
    }
}
