//! Land state that changes over time (ADR-0004).
//!
//! - **Habitat patches**: the map is divided into square patches (128 m at 8 m cells). Each gets a
//!   habitat class from authored rules (the first rule a patch meets wins) and a richness from
//!   seeded noise. Computed once when a world is created and saved, so content edits never remap
//!   a saved world's stocks.
//! - **Stocks**: every wild resource has a standing stock per patch. Plant-like stocks (wild plant
//!   food, fallen wood) gain a seasonal production each day and lose a fixed fraction (rot,
//!   wildlife); animal stocks (game, fish) grow logistically toward their habitat's capacity and
//!   spread to neighbouring patches each month. Harvesting takes from the stock at a rate that
//!   falls as it empties. Nothing respawns (research 03-06 §1.1–1.3).
//! - **Weather**: one daily series for the whole map, with temperature by height ([`weather`],
//!   ADR-0012). Each growing field keeps a root-zone water balance that sets its harvest; wild
//!   plant food follows the soil water under the wild cover.
//! - **Settlements**: the places people found.
//! - **Fields, plots and buildings**: ground people crop, ground they claim for their homes, and
//!   what they build there ([`fields`], [`buildings`]).
//!
//! This crate knows nothing about people: it is told what is gathered and where.

#![forbid(unsafe_code)]

pub mod banks;
pub mod boating;
pub mod boats;
pub mod buildings;
mod by_id;
pub mod carting;
pub mod crossings;
pub mod deposits;
pub mod ditches;
pub mod earth;
pub mod enclosures;
pub mod fields;
pub mod gas;
pub mod haul;
pub mod paths;
pub mod pits;
pub mod plans;
pub mod power;
pub mod rail;
pub mod sewers;
pub mod soil;
pub mod tips;
pub mod trains;
pub mod ward;
pub mod water;
pub mod ways;
pub mod weather;
pub mod wells;
pub mod wire;

pub use buildings::{
    AllotRule, Allotment, BuildWork, Building, BuildingState, GroupCondition, GroupState,
    MATERIAL_SLACK_KG, MendWork, Plot, PlotUse, Repair, STAGE_DONE_SLACK_H, SiteReceipt,
    workable_h,
};
pub use fields::{
    Allowance, CropAid, CropParams, Field, FieldStage, FieldTask, KEPT_SOWING_H, Lease, Party,
    RectCm, WorkDone, calendar_year,
};
pub use paths::{PathParams, Trail, ViewTile, Wear, WearTile};
pub use soil::{FieldSoil, HarvestRecord, Limit, SoilParams};
pub use water::{AquiferUnit, ContaminationParams, Water, WaterParams};
pub use weather::{
    Climatology, Forcing, MonthRecord, Unworkable, Weather, WeatherDay, WeatherParams,
};

use civ_core::time::{DAYS_PER_YEAR, MONTH_STARTS};
use civ_core::{PermanentId, SimTime};
use civ_world::noise::Noise;
use civ_world::{ManningParams, WATER_LAND, WorldFloodplain, WorldMap, terrain};

/// Purpose tag for patch richness noise.
const PURPOSE_RICHNESS: u64 = 0x7269_6368_6e65_7373; // "richness"

/// A habitat class rule. A patch belongs to the first rule whose conditions it meets; a rule
/// without conditions matches every patch.
#[derive(Clone, Debug, PartialEq)]
pub struct HabitatRule {
    /// Short id, for example `floodplain`.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Matches if at least this share of the patch's cells is water.
    pub min_water_fraction: Option<f64>,
    /// Matches if the median height above drainage of the patch's land cells is at most this, m.
    pub max_median_hand_m: Option<f64>,
    /// Matches if the mean slope of the patch's land cells is at most this, rise over run.
    pub max_mean_slope: Option<f64>,
    /// Whether ground of this class can be cleared and cultivated.
    pub arable: bool,
    /// Work to clear a hectare of what grows on it before it is first broken for a field
    /// (woodland), person-hours; 0 for open ground.
    pub clear_h_per_ha: f64,
    /// How wet its ground keeps what is set in it: posts rot at their foot this many times as
    /// fast as on average ground (ADR-0009 §4).
    pub wetness: f64,
}

/// How a resource's stock grows.
#[derive(Clone, Debug, PartialEq)]
pub enum Growth {
    /// Plant food, fallen wood: a seasonal production each day, and a share of the standing stock
    /// lost each day.
    Plant {
        /// Production per hectare per year at richness 1 in an average year, by habitat class
        /// (in the order of [`LandParams::habitats`]).
        production_per_ha_yr: Vec<f64>,
        /// Share of the standing stock lost per day.
        loss_per_day: f64,
        /// Production weight by month, January first; the mean over the year should be 1.
        season: [f64; 12],
        /// Its production follows the soil water under the wild cover, month by month, around
        /// what the month usually has (ADR-0012 §5); otherwise the weather leaves it as it is.
        follows_water: bool,
    },
    /// Stone, flint, clay: a stock laid down once that never grows back (M3a; geology arrives
    /// with M3b).
    Deposit {
        /// Workable stock per hectare at richness 1, by habitat class.
        stock_per_ha: Vec<f64>,
    },
    /// Animals: logistic growth toward a carrying capacity, and a monthly spread to neighbouring
    /// patches in proportion to their capacity.
    Animal {
        /// Carrying capacity per hectare at richness 1, by habitat class.
        capacity_per_ha: Vec<f64>,
        /// Intrinsic growth rate per year.
        growth_per_year: f64,
        /// Share of each patch's stock that moves to its neighbours on the first of each month.
        spread_per_month: f64,
    },
}

/// A wild resource that lives in habitat patches.
#[derive(Clone, Debug, PartialEq)]
pub struct ResourceParams {
    /// Short id, for example `wild_plants`.
    pub id: String,
    /// Display name.
    pub name: String,
    /// The good a harvest yields, by index in the content's goods.
    pub good: usize,
    /// Kilograms of the good per unit of stock (1 for stocks counted in kilograms; a deer's meat
    /// for stocks counted in animals).
    pub unit_kg: f64,
    /// Harvests are whole units, drawn from the expected count (animals).
    pub discrete: bool,
    /// The resource lives in water: production and capacity scale with a patch's water area
    /// instead of its land area.
    pub in_water: bool,
    /// Patches on each side of the target patch that one trip ranges over (1 = a 3 × 3 block).
    pub range_patches: u32,
    /// How the stock grows.
    pub growth: Growth,
    /// Harvest rate on a saturated patch, units per person-hour.
    pub max_rate_per_hour: f64,
    /// Standing stock at which harvesting runs at half its maximum rate, units per hectare of
    /// the resource's area.
    pub half_rate_stock_per_ha: f64,
    /// What reaping leaves of a crop whose good this is: its stock is laid down on the field's
    /// patch as the crop is reaped (research 08-22: gleanings), beside any it grows.
    pub reaped: bool,
}

/// How land is classified and how its resources grow. Authored in content.
#[derive(Clone, Debug, PartialEq)]
pub struct LandParams {
    /// Terrain cells per patch side.
    pub patch_cells: u32,
    /// Drainage area that counts as a channel when measuring height above drainage, km².
    pub channel_area_km2: f64,
    /// Habitat rules, in matching order. The last one should have no conditions.
    pub habitats: Vec<HabitatRule>,
    /// Lowest and highest patch richness.
    pub richness_min: f64,
    /// Highest patch richness.
    pub richness_max: f64,
    /// Typical size of rich and poor areas, metres.
    pub richness_feature_m: f64,
    /// Wild resources.
    pub resources: Vec<ResourceParams>,
    /// How the weather is drawn (ADR-0012 §1).
    pub weather: WeatherParams,
    /// How the soils hold nitrogen (ADR-0012 §3).
    pub soil: SoilParams,
    /// How walking wears the ground.
    pub paths: PathParams,
    /// Where deposits of clay, stone and flint lie, by kind (ADR-0010 §1).
    pub deposits: Vec<deposits::DepositRule>,
    /// How water moves under the ground and down the rivers (ADR-0021 §1–§2).
    pub water: WaterParams,
    /// Conditional bank damage under actual hydraulic load.
    pub banks: banks::BankParams,
    /// Irrigation ditches' hydraulics (M6b slice BG).
    pub ditches: ditches::DitchParams,
    /// What works on ways take (M8b slice CQ).
    pub way_works: ways::WayWorkParams,
    /// What laying track takes (M10b slice DV, second part); `None` where no track can be laid.
    pub track: Option<rail::TrackParams>,
    /// What laying a gas main takes (M10b slice DY, third part); `None` where no main is laid.
    pub gas_main: Option<gas::MainParams>,
    /// What laying a line of current takes and how it carries (M11a, third part); `None` where no
    /// line is laid.
    pub wire: Option<wire::WireParams>,
    /// How what people shed moves through the ground and water (ADR-0021 §4).
    pub contamination: ContaminationParams,
}

impl ResourceParams {
    /// Days the resource takes to renew: the time constant of its loss for plant-like stocks,
    /// of its growth for animals. What gatherers learn about a worked patch fades over this time
    /// (research 03-06 §5.3: imperfect ecological information).
    pub fn renewal_days(&self) -> f64 {
        let days = match &self.growth {
            Growth::Plant { loss_per_day, .. } => 1.0 / loss_per_day,
            Growth::Deposit { .. } => f64::INFINITY,
            Growth::Animal {
                growth_per_year, ..
            } => DAYS_PER_YEAR as f64 / growth_per_year,
        };
        if days.is_finite() {
            days.clamp(1.0, 10.0 * DAYS_PER_YEAR as f64)
        } else {
            10.0 * DAYS_PER_YEAR as f64
        }
    }

    /// Whether ground of habitat class `class` holds any of it.
    pub fn lives_in(&self, class: usize) -> bool {
        let per_ha = match &self.growth {
            Growth::Plant {
                production_per_ha_yr,
                ..
            } => production_per_ha_yr,
            Growth::Deposit { stock_per_ha } => stock_per_ha,
            Growth::Animal {
                capacity_per_ha, ..
            } => capacity_per_ha,
        };
        per_ha.get(class).is_some_and(|&v| v > 0.0)
    }

    /// Whether what is taken of the resource grows back: not for a stock laid down once (stone,
    /// ore), which only falls.
    pub fn renews(&self) -> bool {
        !matches!(self.growth, Growth::Deposit { .. })
    }

    /// Days over which what gatherers saw of a place fades back to what they would expect of
    /// land of its kind: the renewal time for a stock that renews, and never for one that only
    /// falls, whose last sight stands until it is seen again (ADR-0043 §1).
    pub fn memory_days(&self) -> f64 {
        if self.renews() {
            self.renewal_days()
        } else {
            f64::INFINITY
        }
    }
}

impl LandParams {
    /// The resource with this id.
    pub fn resource(&self, id: &str) -> Option<usize> {
        self.resources.iter().position(|r| r.id == id)
    }
}

/// The patch grid: habitat class and richness per patch.
#[derive(Clone, Debug, PartialEq)]
pub struct Patches {
    /// Patches west–east.
    pub cols: u32,
    /// Patches north–south.
    pub rows: u32,
    /// Terrain cells per patch side.
    pub patch_cells: u32,
    /// Terrain cell size, metres.
    pub cell_size_m: f32,
    /// Habitat class per patch: an index into [`LandParams::habitats`].
    pub class: Vec<u8>,
    /// Richness per patch, between the authored minimum and maximum.
    pub richness: Vec<f32>,
    /// Share of each patch's cells that is water (river, lake or sea). Derived from the map:
    /// rebuilt on load with [`Patches::measure_water`], never saved.
    pub water: Vec<f32>,
}

impl Patches {
    /// Number of patches.
    pub fn len(&self) -> usize {
        self.class.len()
    }

    /// Whether there are no patches.
    pub fn is_empty(&self) -> bool {
        self.class.is_empty()
    }

    /// Patch side, metres.
    pub fn side_m(&self) -> f32 {
        self.patch_cells as f32 * self.cell_size_m
    }

    /// Area of one patch, hectares.
    pub fn area_ha(&self) -> f64 {
        let side = f64::from(self.side_m());
        side * side / 10_000.0
    }

    /// The patch containing terrain cell `cell` of a map `map_width` cells wide.
    pub fn of_cell(&self, cell: usize, map_width: u32) -> usize {
        let (x, y) = (cell as u32 % map_width, cell as u32 / map_width);
        ((y / self.patch_cells) * self.cols + x / self.patch_cells) as usize
    }

    /// The patch containing the point `(x, y)` in metres, clamped to the grid.
    pub fn of_point(&self, x: f32, y: f32) -> usize {
        let side = self.side_m();
        let px = ((x / side).floor().max(0.0) as u32).min(self.cols - 1);
        let py = ((y / side).floor().max(0.0) as u32).min(self.rows - 1);
        (py * self.cols + px) as usize
    }

    /// Centre of patch `p`, metres.
    pub fn centre_m(&self, p: usize) -> (f32, f32) {
        let side = self.side_m();
        let (px, py) = (p as u32 % self.cols, p as u32 / self.cols);
        ((px as f32 + 0.5) * side, (py as f32 + 0.5) * side)
    }

    /// Measures each patch's water share on `map` (the derived [`Patches::water`]).
    pub fn measure_water(&mut self, map: &WorldMap) {
        let n = self.cols as usize * self.rows as usize;
        let mut water = vec![0u32; n];
        let mut cells = vec![0u32; n];
        for i in 0..map.cell_count() {
            let p = self.of_cell(i, map.width);
            if p < n {
                cells[p] += 1;
                if map.water[i] != WATER_LAND {
                    water[p] += 1;
                }
            }
        }
        self.water = water
            .iter()
            .zip(&cells)
            .map(|(&w, &c)| if c == 0 { 0.0 } else { w as f32 / c as f32 })
            .collect();
    }

    /// The area resource `res` lives on in patch `p`, hectares: its water or its land.
    pub fn resource_ha(&self, res: &ResourceParams, p: usize) -> f64 {
        let water = f64::from(self.water.get(p).copied().unwrap_or(0.0));
        let share = if res.in_water { water } else { 1.0 - water };
        self.area_ha() * share
    }
}

/// How a settlement came to be founded (ADR-0018 §1). Numeric in saves: append only.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Founding {
    /// By one of the founding groups the world was made with.
    #[default]
    Setup,
    /// By a family, or an agitator, the observer sent.
    Sent,
    /// By households of a migration wave.
    Wave,
    /// By a coalition of households already in the world.
    Coalition,
}

impl Founding {
    /// Every way of founding, in code order.
    pub const ALL: [Founding; 4] = [
        Founding::Setup,
        Founding::Sent,
        Founding::Wave,
        Founding::Coalition,
    ];

    /// Its code in saves.
    pub fn code(self) -> u8 {
        self as u8
    }

    /// The way of founding with a code.
    pub fn from_code(code: u8) -> Option<Founding> {
        Founding::ALL.get(usize::from(code)).copied()
    }
}

/// A place people founded. Its record is kept for good, abandoned or not (ADR-0018 §1).
#[derive(Clone, Debug, PartialEq)]
pub struct Settlement {
    /// Permanent id.
    pub id: PermanentId,
    /// Name, from the naming event that founded it.
    pub name: String,
    /// When it was founded.
    pub founded: SimTime,
    /// Where its hearth is, metres from the map's north-west corner.
    pub hearth_m: (f32, f32),
    /// Its food has run short and not yet recovered (for the chronicle).
    pub food_short: bool,
    /// Grain threshed from its fields since its last harvest was noted, kilograms.
    pub harvest_kg: f64,
    /// The settlement its founders came from, if they came from one.
    pub parent: Option<PermanentId>,
    /// How it was founded.
    pub founding: Founding,
    /// When its last resident died or left, if they have.
    pub abandoned: Option<SimTime>,
}

/// All land state of one world.
#[derive(Clone, Debug, PartialEq)]
pub struct Land {
    /// The patch grid. Saved.
    pub patches: Patches,
    /// Standing stock per resource per patch. Saved.
    pub stocks: Vec<Vec<f32>>,
    /// The last day whose growth has been applied. Saved.
    pub stock_day: i64,
    /// The weather: today's, what tomorrow depends on, and each month's record. Saved.
    pub weather: Weather,
    /// What many years of the landscape's weather say about it (the long-run means harvests and
    /// wild plants are measured against). Derived: computed when the world is made or loaded,
    /// never saved.
    pub climatology: Climatology,
    /// Settlements, oldest first. Saved.
    pub settlements: Vec<Settlement>,
    /// Fields, in the order they were marked out. Saved.
    pub fields: Vec<Field>,
    /// Plots, in the order they were claimed. Saved.
    pub plots: Vec<Plot>,
    /// Buildings, in the order they were begun. Saved.
    pub buildings: Vec<Building>,
    /// Ground worn by walking. Saved.
    pub wear: Wear,
    /// Deposits in the ground, in the order they were placed (ADR-0010 §1). Saved.
    pub deposits: Vec<deposits::Deposit>,
    /// How many of the land profile's deposit rules, from the first, have laid down their bodies
    /// in this world; 0 for a world saved before they were counted (save 235). Saved.
    pub deposit_rules: u32,
    /// Earthworks, in the order they were begun (ADR-0010 §2). Saved.
    pub earthworks: Vec<earth::Earthwork>,
    /// Sub-grid bank crests, linked to their earthwork and borrow pit. Saved.
    pub banks: Vec<banks::BankSegment>,
    /// Irrigation ditches, linked to their earthwork, in the order begun (M6b slice BG). Saved.
    pub ditches: Vec<ditches::DitchSegment>,
    /// Water-power installations, in the order built (M10a slice DR; ADR-0033 §5). Saved; their
    /// power is worked out from the day's discharge ([`Land::installation_kw`]) and never saved.
    pub installations: Vec<power::Installation>,
    /// Water standing in pits, as last worked out, by pit (M10a slice DS; ADR-0033 §7). Saved;
    /// a pit with none has no record.
    pub pit_water: Vec<pits::PitWater>,
    /// Engines set at pits to pump them, in the order set (M10a slice DS, third part). Saved.
    pub engines: Vec<power::Engine>,
    /// Hours bailed by hand at pits, by pit (M10a slice DS, fourth part). Saved; a pit never
    /// bailed has no record.
    pub pit_bailing: Vec<pits::Bailed>,
    /// Today's water the ditches took from their reaches and returned below them, as changes to
    /// a reach's flow passed on down the river, m³/s (M6b slice BG). Saved.
    pub ditch_flows: Vec<(u32, f32)>,
    /// What earthworks have done to the ground (ADR-0010 §3). Saved.
    pub ground: earth::GroundDelta,
    /// Crossings over water, in the order begun (M5c slice AW). Saved.
    pub crossings: crossings::Crossings,
    /// Enclosures, in the order begun (M6c slice BK, ADR-0023 §6). Saved.
    pub enclosures: enclosures::Enclosures,
    /// Ways people have worked on, in the order begun (M8b slice CM, ADR-0029 §1). Saved.
    pub ways: ways::Ways,
    /// Boats, oldest first (M8b slice CO, ADR-0029 §2). Saved.
    pub boats: boats::Boats,
    /// Carts, oldest first (M8b slice CP, ADR-0029 §2): records of the boat's shape, each
    /// standing on the cell where it was left. Saved.
    pub carts: boats::Boats,
    /// Wagons, oldest first (M10b slice DV, ADR-0034 §3): records of the boat's shape, each
    /// standing at an end of a line. Saved.
    pub wagons: boats::Boats,
    /// Lines' passing loops and train runs (M10b slice DW, ADR-0034 §4): each run its line's own
    /// event chain, moved on with the clock. Saved.
    pub runs: trains::Runs,
    /// Gas mains and the buildings connected to them (M10b slice DY, third part; ADR-0034 §8),
    /// with each connection's last evening. Saved.
    pub gas: gas::Gas,
    /// Lines of current and the buildings hooked up to them (M11a; ADR-0036 §3).
    pub wires: wire::Wires,
    /// Water under the ground and the rivers' runoff store (M6a slice AY, ADR-0021 §1–§2): the
    /// heads and the store saved, the aquifer derived.
    pub water: Water,
    /// Wells, in the order begun (M6a slice AY, step three; ADR-0021 §3). Saved.
    pub wells: wells::Wells,
    /// The ground refuse tips lie on, in the order opened (ADR-0038's amendment of 2026-11-18).
    /// Saved.
    pub tips: tips::Tips,
    /// River hydraulics and precomputed floodplain storage curves (M6b slice BF). Derived.
    pub floodplain: WorldFloodplain,
    /// The rivers as a graph a boat goes on, and their banks (M8b slice CO). Derived.
    pub rivers: boating::RiverGraph,
    /// Today's discharge per reach, m³/s. Derived.
    pub reach_discharges: Vec<f32>,
    /// Today's flood depth per map cell, metres. Derived.
    pub flood_depths: Vec<f32>,
    /// Revision bumped each day flood depths or reach discharges change.
    pub flood_revision: u32,
    /// Active observer runoff, routed with the day's natural flow. Saved.
    pub river_forcings: Vec<RiverForcing>,
    /// Covering groups already evaluated under each storm pulse today. Saved.
    pub storm_checks: Vec<StormCheck>,
}

/// Summary of a patch's terrain, for classification.
#[derive(Clone, Copy, Debug, Default)]
struct PatchTerrain {
    water_fraction: f64,
    median_hand_m: f64,
    mean_slope: f64,
}

/// The `u`-quantile of a Poisson distribution with mean `mean`: a whole-number draw from a
/// uniform.
pub fn poisson_quantile(mean: f64, u: f64) -> u32 {
    if mean.is_nan() || mean <= 0.0 {
        return 0;
    }
    let mut k = 0u32;
    let mut p = (-mean).exp();
    let mut cdf = p;
    while u > cdf && k < 1000 {
        k += 1;
        p *= mean / f64::from(k);
        cdf += p;
    }
    k
}

/// Day of the year, 0–364, of a day index.
pub fn day_of_year(day: i64) -> i64 {
    day.rem_euclid(DAYS_PER_YEAR)
}

/// The seasonal weight of a resource on a day, interpolated between mid-month values.
pub fn season_weight(season: &[f64; 12], day: i64) -> f64 {
    let d = day_of_year(day) as f64 + 0.5;
    // Mid-points of each month, in days from January 1.
    let mid = |m: usize| (MONTH_STARTS[m] + MONTH_STARTS[m + 1]) as f64 / 2.0;
    let mut m = 0usize;
    while m < 12 && mid(m) <= d {
        m += 1;
    }
    let (a, b) = if m == 0 { (11, 0) } else { (m - 1, m % 12) };
    let (ma, mut mb) = (mid(a), mid(b));
    let mut x = d;
    if mb <= ma {
        mb += DAYS_PER_YEAR as f64;
        if x < ma {
            x += DAYS_PER_YEAR as f64;
        }
    }
    let t = ((x - ma) / (mb - ma)).clamp(0.0, 1.0);
    season[a] * (1.0 - t) + season[b] * t
}

/// What stands of a plant-like resource on `day` once its stock has settled into the yearly cycle,
/// as a multiple of what would stand if it grew at an even rate all year. Production follows the
/// season and a share `loss_per_day` of the stock goes each day ([`Land::advance_to_day`]), so
/// what stands lags what grows: a resource that lasts most of a year (reeds) still stands in late
/// winter from last summer's growth, while one that rots in weeks follows the season closely. The
/// exact periodic solution of the daily step, summed over a year; 1 for an even season.
pub fn standing_weight(season: &[f64; 12], loss_per_day: f64, day: i64) -> f64 {
    if loss_per_day <= 0.0 {
        return season_weight(season, day);
    }
    let keep = (-loss_per_day).exp();
    let mut sum = 0.0;
    let mut decay = 1.0;
    for k in 0..DAYS_PER_YEAR {
        sum += decay * season_weight(season, day - k);
        decay *= keep;
    }
    sum * (1.0 - keep) / (1.0 - decay)
}

fn classify(params: &LandParams, t: &PatchTerrain) -> u8 {
    for (i, rule) in params.habitats.iter().enumerate() {
        let ok = rule
            .min_water_fraction
            .is_none_or(|v| t.water_fraction >= v)
            && rule.max_median_hand_m.is_none_or(|v| t.median_hand_m <= v)
            && rule.max_mean_slope.is_none_or(|v| t.mean_slope <= v);
        if ok {
            return i as u8;
        }
    }
    params.habitats.len().saturating_sub(1) as u8
}

/// The lowest and highest ground of `map`, metres: the heights its weather's snow bands cover.
pub fn height_range(map: &WorldMap) -> (f64, f64) {
    let (lo, hi) = map
        .elevation
        .iter()
        .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), &z| {
            (lo.min(z), hi.max(z))
        });
    if lo.is_finite() && hi.is_finite() {
        (f64::from(lo), f64::from(hi))
    } else {
        (0.0, 0.0)
    }
}

/// The ground's height under the point `(x, y)`, metres from the map's north-west corner.
pub fn height_at(map: &WorldMap, x: f32, y: f32) -> f64 {
    let size = map.cell_size_m.max(1e-6);
    let cx = ((x / size).floor().max(0.0) as u32).min(map.width.saturating_sub(1));
    let cy = ((y / size).floor().max(0.0) as u32).min(map.height.saturating_sub(1));
    map.elevation
        .get(cy as usize * map.width as usize + cx as usize)
        .map_or(0.0, |&z| f64::from(z))
}

impl Land {
    /// Bytes what the land keeps of the whole map holds, by structure, and its fields, plots and
    /// buildings ([`civ_core::heap`]).
    pub fn heap_bytes(&self) -> Vec<(&'static str, usize)> {
        use civ_core::heap::{list, lists};
        let a = &self.water.aquifer;
        let patches = list(&self.patches.class)
            + list(&self.patches.richness)
            + list(&self.patches.water)
            + lists(&self.stocks);
        let ground = list(&self.water.heads)
            + [
                &a.t,
                &a.land_m2,
                &a.storage_m2,
                &a.c_east,
                &a.c_south,
                &a.c_water,
            ]
            .into_iter()
            .map(list)
            .sum::<usize>()
            + list(&a.unit)
            + list(&a.seep)
            + list(&a.stage);
        let mut out = vec![
            ("land: patches and wild stocks", patches),
            ("land: ground water", ground),
            ("land: flood depths", list(&self.flood_depths)),
            ("land: floodplain", self.floodplain.heap_bytes()),
            ("land: river graph", self.rivers.heap_bytes()),
        ];
        out.extend(self.wear.heap_bytes());
        out.push((
            "land: fields, plots, buildings",
            list(&self.fields) + list(&self.plots) + list(&self.buildings),
        ));
        out
    }

    /// The ground people plan routes on, as one number: the paths' survey and the crossings'
    /// revision, with the navigation grid's effective walking conditions (M6b slice BF).
    /// Routes and travel times worked out on another are not to be trusted.
    pub fn route_revision(&self, travel_revision: u64) -> u64 {
        let base = (u64::from(self.crossings.revision()) << 32) | u64::from(self.wear.rev());
        base ^ travel_revision
    }

    /// Classifies a map's patches and lives a year of weather and stocks so a new world starts
    /// in season. `climatology` is the landscape's ([`Climatology::new`]).
    pub fn create(
        map: &WorldMap,
        params: &LandParams,
        seed: u64,
        today: i64,
        climatology: Climatology,
    ) -> Land {
        let pc = params.patch_cells.max(1);
        let cols = map.width.div_ceil(pc);
        let rows = map.height.div_ceil(pc);
        let slope = terrain::slopes(map);
        let hand = terrain::height_above_drainage(map, (params.channel_area_km2 * 1e6) as f32);
        let noise = Noise::new(civ_core::rng::key(&[seed, PURPOSE_RICHNESS]));
        let feature_patches =
            (params.richness_feature_m / (f64::from(pc) * f64::from(map.cell_size_m))).max(1.0);
        let mut class = Vec::with_capacity((cols * rows) as usize);
        let mut richness = Vec::with_capacity((cols * rows) as usize);
        let w = map.width as usize;
        let mut hands = Vec::new();
        for py in 0..rows {
            for px in 0..cols {
                let (mut cells, mut water, mut slope_sum) = (0usize, 0usize, 0.0f64);
                hands.clear();
                for y in py * pc..((py + 1) * pc).min(map.height) {
                    for x in px * pc..((px + 1) * pc).min(map.width) {
                        let i = y as usize * w + x as usize;
                        cells += 1;
                        if map.water[i] == WATER_LAND {
                            slope_sum += f64::from(slope[i]);
                            hands.push(hand[i]);
                        } else {
                            water += 1;
                        }
                    }
                }
                let land = hands.len();
                hands.sort_by(f32::total_cmp);
                let t = PatchTerrain {
                    water_fraction: water as f64 / cells.max(1) as f64,
                    median_hand_m: hands.get(land / 2).map_or(0.0, |&h| f64::from(h)),
                    mean_slope: if land > 0 {
                        slope_sum / land as f64
                    } else {
                        0.0
                    },
                };
                class.push(classify(params, &t));
                let n = noise.fbm(
                    f64::from(px) / feature_patches,
                    f64::from(py) / feature_patches,
                    3,
                );
                let r = params.richness_min
                    + (params.richness_max - params.richness_min) * (0.5 + 0.5 * n).clamp(0.0, 1.0);
                richness.push(r as f32);
            }
        }
        let mut patches = Patches {
            cols,
            rows,
            patch_cells: pc,
            cell_size_m: map.cell_size_m,
            class,
            richness,
            water: Vec::new(),
        };
        patches.measure_water(map);
        let (low, high) = height_range(map);
        let stock_day = today - DAYS_PER_YEAR - 1;
        let weather = Weather::new(&params.weather, &climatology, low, high, stock_day + 1);
        let floodplain = WorldFloodplain::new(map, &manning(&climatology));
        let mut land = Land {
            stocks: vec![vec![0.0; patches.len()]; params.resources.len()],
            patches,
            stock_day,
            weather,
            climatology,
            settlements: Vec::new(),
            fields: Vec::new(),
            plots: Vec::new(),
            buildings: Vec::new(),
            wear: Wear::new(map.width, map.height, map.cell_size_m),
            deposits: Vec::new(),
            deposit_rules: 0,
            earthworks: Vec::new(),
            banks: Vec::new(),
            ditches: Vec::new(),
            installations: Vec::new(),
            pit_water: Vec::new(),
            engines: Vec::new(),
            pit_bailing: Vec::new(),
            ditch_flows: Vec::new(),
            ground: earth::GroundDelta::new(map.width, map.height, map.cell_size_m),
            crossings: crossings::Crossings::default(),
            ways: ways::Ways::default(),
            boats: boats::Boats::default(),
            carts: boats::Boats::default(),
            wagons: boats::Boats::default(),
            runs: Default::default(),
            gas: Default::default(),
            wires: Default::default(),
            enclosures: enclosures::Enclosures::default(),
            water: Water::default(),
            wells: wells::Wells::default(),
            tips: tips::Tips::default(),
            floodplain,
            rivers: boating::RiverGraph::new(map),
            reach_discharges: map.reaches.iter().map(|r| r.discharge_m3s).collect(),
            flood_depths: vec![0.0; map.cell_count()],
            flood_revision: 0,
            river_forcings: Vec::new(),
            storm_checks: Vec::new(),
        };
        // Start each stock at its equilibrium for the season a year ago, and the water table
        // where the mean recharge holds it, then live a year.
        for r in 0..params.resources.len() {
            land.fill_equilibrium(params, r, land.stock_day);
        }
        land.derive_water(map, params, seed);
        land.water
            .settle(&params.water, land.climatology.surplus_mm_per_day);
        land.advance_to_day(params, map, today - 1);
        land.reach_discharges = map.reaches.iter().map(|r| r.discharge_m3s).collect();
        land.flood_depths = vec![0.0; map.cell_count()];
        land.flood_revision = 0;
        land
    }

    /// Derives the precomputed floodplain and river hydraulics from `map`.
    pub fn derive_floodplain(&mut self, map: &WorldMap, params: &LandParams) {
        self.floodplain = WorldFloodplain::new(map, &manning(&self.climatology));
        let flow_factor = self.flow_factor(params);
        let reaches = map
            .reaches
            .iter()
            .map(|r| (f64::from(r.discharge_m3s) * flow_factor) as f32)
            .collect();
        self.update_floods(map, reaches);
    }

    /// The day's river flow, including active observer runoff. Only added flow is passed
    /// downstream: natural downstream discharge already contains its tributaries' water.
    pub fn river_flows(&self, map: &WorldMap, params: &LandParams, day: i64) -> Vec<f32> {
        self.river_flow_state(map, params, day).0
    }

    /// Flow and the actual observer inputs routed into each reach; an override below the
    /// unforced or upstream flow adds neither water nor attribution.
    pub fn river_flow_state(
        &self,
        map: &WorldMap,
        params: &LandParams,
        day: i64,
    ) -> (Vec<f32>, Vec<Vec<u32>>) {
        let factor = self.flow_factor(params);
        let mut flows: Vec<f32> = map
            .reaches
            .iter()
            .map(|r| (f64::from(r.discharge_m3s) * factor) as f32)
            .collect();
        let mut origins: Vec<Vec<u32>> = vec![Vec::new(); flows.len()];
        let mut inputs = vec![0usize; flows.len()];
        for r in &map.reaches {
            if let Some(d) = r.downstream {
                inputs[d as usize] += 1;
            }
        }
        let mut ready: std::collections::VecDeque<usize> = inputs
            .iter()
            .enumerate()
            .filter(|(_, n)| **n == 0)
            .map(|(i, _)| i)
            .collect();
        let mut added = vec![0.0f32; flows.len()];
        while let Some(i) = ready.pop_front() {
            flows[i] += added[i];
            let before = flows[i];
            for f in self
                .river_forcings
                .iter()
                .filter(|f| f.reach as usize == i && day < f.until_day)
            {
                if f.discharge_m3s > flows[i] {
                    flows[i] = f.discharge_m3s;
                    origins[i].push(f.influence);
                }
            }
            if let Some(d) = map.reaches[i].downstream {
                let d = d as usize;
                added[d] += added[i] + flows[i] - before;
                let incoming = origins[i].clone();
                origins[d].extend(incoming);
                origins[d].sort_unstable();
                origins[d].dedup();
                inputs[d] -= 1;
                if inputs[d] == 0 {
                    ready.push_back(d);
                }
            }
        }
        // What ditches took and gave back, passed on down the river (M6b slice BG).
        for &(r, q) in &self.ditch_flows {
            let mut at = Some(r as usize);
            while let Some(i) = at.filter(|&i| i < flows.len()) {
                flows[i] = (flows[i] + q).max(0.0);
                at = map.reaches[i].downstream.map(|d| d as usize);
            }
        }
        (flows, origins)
    }

    /// Updates today's reach discharges and derived depths without advancing exposure time.
    pub fn update_floods(&mut self, map: &WorldMap, reach_discharges: Vec<f32>) {
        self.reach_discharges = reach_discharges;
        let barriers: Vec<_> = self
            .banks
            .iter()
            .flat_map(|b| b.barriers(map, &self.earthworks, &self.floodplain.cell_hand))
            .collect();
        let changes = banks::ground_changes(&self.banks, &self.earthworks, map, &self.ground);
        self.flood_depths = self.floodplain.flood_depths_with_ground(
            map,
            &self.reach_discharges,
            &barriers,
            &changes,
        );
        self.flood_revision = self.flood_revision.wrapping_add(1);
    }

    /// The deepest water today over any building or field (at its centre's cell), metres; 0
    /// when none is under water. A flood episode keeps the deepest of its days (the record of
    /// its peak depth).
    pub fn deepest_flood_over_works(&self, map: &WorldMap) -> f32 {
        let depths = &self.flood_depths;
        let buildings = self.buildings.iter().map(|b| {
            let (bx, by) = b.spec.footprint.centre();
            flood_depth_at(depths, map, f64::from(bx) / 100.0, f64::from(by) / 100.0)
        });
        let fields = self.fields.iter().map(|f| {
            let (fx, fy) = f.rect.centre_m();
            flood_depth_at(depths, map, f64::from(fx), f64::from(fy))
        });
        buildings.chain(fields).fold(0.0, f32::max)
    }

    /// Advances wet-building and submerged-crop exposure once per calendar day.
    fn flood_exposure_day(&mut self, map: &WorldMap) {
        let depths = &self.flood_depths;
        for b in &mut self.buildings {
            let (bx, by) = b.spec.footprint.centre();
            let depth_m = flood_depth_at(depths, map, f64::from(bx) / 100.0, f64::from(by) / 100.0);
            if depth_m > 0.0 {
                let depth_cm = (depth_m * 100.0).round().min(u16::MAX as f32) as u16;
                b.last_flood_depth_cm = b.last_flood_depth_cm.max(depth_cm);
                b.days_wet = b.days_wet.saturating_add(1);
            } else if b.days_wet > 0 {
                b.days_wet -= 1;
            }
        }

        for f in &mut self.fields {
            let (fx, fy) = f.rect.centre_m();
            let depth_m = flood_depth_at(depths, map, f64::from(fx), f64::from(fy));
            if depth_m > 0.0 {
                let depth_cm = (depth_m * 100.0).round().min(u16::MAX as f32) as u16;
                f.last_flood_depth_cm = f.last_flood_depth_cm.max(depth_cm);
                if f.stage == FieldStage::Sown {
                    f.submerged_days = f.submerged_days.saturating_add(1);
                }
            }
        }
    }

    /// What is wrong with saved land state for a map, if anything. A save holding any of these
    /// is refused (ADR-0002).
    /// Derives the world's aquifer from the map, the patches' habitats and the seed, keeping
    /// any heads and runoff the water already has (ADR-0021 §2). A world does this when it is
    /// made and when it is loaded.
    pub fn derive_water(&mut self, map: &WorldMap, params: &LandParams, seed: u64) {
        let mut water = Water::derive(map, &self.patches, &params.habitats, &params.water, seed);
        water.heads = std::mem::take(&mut self.water.heads);
        water.runoff_mm = self.water.runoff_mm;
        self.water = water;
    }

    /// Today's flow in the rivers against their mean (ADR-0021 §1): each reach carries its mean
    /// discharge times this.
    pub fn flow_factor(&self, params: &LandParams) -> f64 {
        self.water
            .flow_factor(&params.water, self.climatology.surplus_mm_per_day)
    }

    /// The rivers' flow against their mean in the leanest month of a middling year of the
    /// landscape's weather ([`Water::low_flow_share`]; slice B29): what a wheel is lived with.
    pub fn low_flow_share(&self, params: &LandParams) -> f64 {
        let c = &self.climatology;
        self.water
            .low_flow_share(&params.water, c.surplus_mm_per_day, &c.years_surplus_mm)
    }

    /// The water table's head under terrain cell `cell` of a map `map_width` cells wide, metres,
    /// and the rate a well's column of radius `radius_m` there refills toward it a day, over a
    /// radius of influence `influence_m` (M6a slice AY, ADR-0021 §3).
    pub fn ground_water(
        &self,
        cell: usize,
        map_width: u32,
        radius_m: f64,
        influence_m: f64,
    ) -> (f64, f64) {
        let p = self.patches.of_cell(cell, map_width);
        let head = self
            .water
            .heads
            .get(p)
            .copied()
            .unwrap_or(f64::NEG_INFINITY);
        let t = self.water.aquifer.t.get(p).copied().unwrap_or(0.0);
        (head, wells::refill_rate(t, radius_m, influence_m))
    }

    /// Places the deposits `params` rules lay down on `map` for world `seed`
    /// ([`deposits::place`]), each with a new permanent id from `ids`, after any it has; returns
    /// how many it placed. A world places them once: a new world as it is made, an older save on
    /// loading, so both have the bodies a new world of the seed would have.
    pub fn place_deposits(
        &mut self,
        map: &WorldMap,
        params: &LandParams,
        seed: u64,
        ids: &mut civ_core::IdAllocator,
    ) -> usize {
        self.lay_deposits(map, params, seed, ids, &|_| true)
    }

    /// Lays down the bodies of the keyed rules added to `params` since this world's were laid
    /// ([`Self::deposit_rules`]), once: the bodies, in the places and with the ids, that a new
    /// world of the seed has of them. Nothing else in the world moves. A rule whose bodies are
    /// here is not laid again, so a world saved before the rules were counted gains only what it
    /// lacks; one whose bodies take the world's own ids is never laid in a world begun without it.
    /// Returns how many bodies it laid.
    pub fn place_new_deposits(
        &mut self,
        map: &WorldMap,
        params: &LandParams,
        seed: u64,
        ids: &mut civ_core::IdAllocator,
    ) -> usize {
        let new: Vec<bool> = (0..params.deposits.len())
            .map(|r| {
                r >= self.deposit_rules as usize
                    && params.deposits[r].keyed_ids
                    && !self.deposits.iter().any(|d| deposits::keyed_by(d.id, r))
            })
            .collect();
        self.lay_deposits(map, params, seed, ids, &|r| new[r])
    }

    /// Lays down the bodies of the rules `wanted` names, and counts every rule as laid.
    fn lay_deposits(
        &mut self,
        map: &WorldMap,
        params: &LandParams,
        seed: u64,
        ids: &mut civ_core::IdAllocator,
        wanted: &dyn Fn(usize) -> bool,
    ) -> usize {
        self.deposit_rules = self.deposit_rules.max(params.deposits.len() as u32);
        let bodies = deposits::place_ruled(
            map,
            &params.deposits,
            (params.channel_area_km2 * 1e6) as f32,
            seed,
            wanted,
        );
        let n = bodies.len();
        // A rule whose bodies take keyed ids numbers them itself (M10a slice DS).
        let mut keyed = vec![0usize; params.deposits.len()];
        for (r, body) in bodies {
            let id = if params.deposits[r].keyed_ids {
                keyed[r] += 1;
                deposits::keyed_id(r, keyed[r] - 1)
            } else {
                ids.allocate()
            };
            self.deposits.push(deposits::Deposit {
                id,
                body,
                taken_kg: 0.0,
                removed_kg: 0.0,
            });
        }
        n
    }

    /// The water standing in pit `work` at `now`, and how it stands (M10a slice DS; ADR-0033
    /// §7): from what was last worked out, toward the water table's head under it, at the rate
    /// its body lets water in ([`pits::inflow_rate`], the `k_m_day` of the land profile's
    /// rule for the deposit it is dug for, over `influence_m`). `None` for an earthwork that is not a
    /// pit, or a pit in a body that passes no water.
    pub fn pit_water_now(
        &self,
        map: &WorldMap,
        params: &LandParams,
        influence_m: f64,
        work: civ_core::PermanentId,
        now: civ_core::SimTime,
    ) -> Option<pits::PitState> {
        let w = self
            .earthworks
            .iter()
            .find(|w| w.id == work && w.kind == earth::EarthKind::Pit)?;
        let d = self.deposits.iter().find(|d| Some(d.id) == w.deposit)?;
        let k = deposits::rule_of(&params.deposits, d).map_or(0.0, |r| r.k_m_day);
        if k <= 0.0 {
            return None;
        }
        let area = f64::from(w.rect.w.max(0)) * f64::from(w.rect.h.max(0)) / 10_000.0;
        if area <= 0.0 {
            return None;
        }
        let floor_m = w.level_m() - w.depth_m();
        let (x, y) = w.rect.centre_m();
        let c = map.cell_size_m;
        let cx = ((x / c).floor().max(0.0) as u32).min(map.width.saturating_sub(1));
        let cy = ((y / c).floor().max(0.0) as u32).min(map.height.saturating_sub(1));
        let cell = (cy * map.width + cx) as usize;
        let (head_m, _) = self.ground_water(cell, map.width, 1.0, influence_m);
        let head_m = if head_m.is_finite() { head_m } else { floor_m };
        let rate = pits::inflow_rate(k, head_m - floor_m, area, influence_m);
        let (water0, at) = self
            .pit_water
            .iter()
            .find(|p| p.work == work)
            .map_or((0.0, now), |p| (p.water_m3, p.at));
        let days = (now.minutes() - at.minutes()) as f64 / 1_440.0;
        // Water stands no higher than the pit's mouth: above it, it runs off over the ground.
        let mouth = w.level_m().max(floor_m);
        let level = pits::settle(
            (floor_m + water0 / area).min(mouth),
            head_m.max(floor_m).min(mouth),
            rate,
            days,
        );
        Some(pits::PitState {
            water_m3: ((level - floor_m) * area).max(0.0),
            floor_m,
            ground_m: w.level_m(),
            head_m,
            area_m2: area,
            rate_per_day: rate,
        })
    }

    /// Records `water_m3` standing in pit `work` at `now`: none, when it was just bailed dry, is
    /// recorded too, so what comes in after is counted from then.
    pub fn set_pit_water(
        &mut self,
        work: civ_core::PermanentId,
        water_m3: f64,
        now: civ_core::SimTime,
    ) {
        let water_m3 = water_m3.max(0.0);
        match self.pit_water.iter_mut().find(|p| p.work == work) {
            Some(p) => {
                p.water_m3 = water_m3;
                p.at = now;
            }
            None => self.pit_water.push(pits::PitWater {
                work,
                water_m3,
                at: now,
            }),
        }
    }

    /// Adds `hours` bailed by hand at pit `work` at `now` to its tally (M10a slice DS, fourth
    /// part).
    pub fn add_bailing(&mut self, work: civ_core::PermanentId, hours: f64, now: civ_core::SimTime) {
        if hours.is_nan() || hours <= 0.0 {
            return;
        }
        match self.pit_bailing.iter_mut().find(|p| p.work == work) {
            Some(p) => p.hours += hours,
            None => self.pit_bailing.push(pits::Bailed {
                work,
                hours,
                since: now,
            }),
        }
    }

    /// Whether installation `i` can turn: its headrace, the earthwork sharing its id, is dug (an
    /// installation laid without one stands ready).
    pub fn installation_ready(&self, i: usize) -> bool {
        self.installations.get(i).is_some_and(|x| {
            self.earthworks
                .iter()
                .find(|e| e.id == x.id)
                .is_none_or(|e| e.done >= 1.0)
        })
    }

    /// Installation `i`'s power today, kilowatts: from what its reach carries today, its intake
    /// taking no more than a ditch's share of it (M10a slice DR; ADR-0033 §5). Nothing for an
    /// installation the land does not have or whose headrace is not yet dug.
    pub fn installation_kw(&self, params: &LandParams, i: usize) -> f64 {
        let Some(x) = self.installations.get(i) else {
            return 0.0;
        };
        if !self.installation_ready(i) {
            return 0.0;
        }
        let q = self
            .reach_discharges
            .get(x.reach as usize)
            .copied()
            .map_or(0.0, f64::from);
        x.power_kw(q, params.ditches.max_share)
    }

    pub fn problems(&self, map: &WorldMap, habitats: usize, next_id: u64) -> Vec<String> {
        let mut out = self.crossings.problems();
        for x in &self.installations {
            if !x.valid() {
                out.push(format!("installation {} is not whole", x.id));
            }
        }
        out.extend(self.ways.problems(map.width * map.height));
        out.extend(self.water.problems());
        out.extend(self.wells.problems(usize::MAX));
        out.extend(self.tips.problems());
        let p = &self.patches;
        let pc = p.patch_cells.max(1);
        if p.patch_cells == 0
            || p.cols != map.width.div_ceil(pc)
            || p.rows != map.height.div_ceil(pc)
            || p.cell_size_m != map.cell_size_m
        {
            out.push("the patch grid does not fit the map".to_owned());
        }
        let n = p.cols as usize * p.rows as usize;
        if p.class.len() != n || p.richness.len() != n {
            out.push("the patch grid has the wrong number of patches".to_owned());
        }
        if p.class.iter().any(|&c| usize::from(c) >= habitats.max(1)) {
            out.push("a patch has an unknown habitat".to_owned());
        }
        if p.richness.iter().any(|r| !(r.is_finite() && *r >= 0.0)) {
            out.push("a patch has an invalid richness".to_owned());
        }
        for s in &self.stocks {
            if s.len() != n || s.iter().any(|v| !v.is_finite()) {
                out.push("a stock layer is malformed".to_owned());
                break;
            }
        }
        out.extend(self.weather.problems(self.stock_day));
        let (w, h) = (
            map.width as f32 * map.cell_size_m,
            map.height as f32 * map.cell_size_m,
        );
        for s in &self.settlements {
            let (x, y) = s.hearth_m;
            if s.id.get() >= next_id || !(0.0..=w).contains(&x) || !(0.0..=h).contains(&y) {
                out.push(format!(
                    "settlement {} is outside the map or unallocated",
                    s.id
                ));
            }
            if !(s.harvest_kg.is_finite() && s.harvest_kg >= 0.0) {
                out.push(format!("settlement {} has an invalid harvest", s.id));
            }
        }
        // An engine pumps a pit, one to a pit, and is whole (M10a slice DS, third part).
        let mut pumped = civ_core::FastSet::default();
        for e in &self.engines {
            let pit = self
                .earthworks
                .iter()
                .any(|w| w.id == e.pit && w.kind == earth::EarthKind::Pit);
            if !pit || !pumped.insert(e.pit) || !e.valid() || e.id.get() >= next_id {
                out.push(format!("engine {} is not whole or not at one pit", e.id));
            }
        }
        // Water stands only in pits, one record each (M10a slice DS).
        let mut wet = civ_core::FastSet::default();
        for p in &self.pit_water {
            let pit = self
                .earthworks
                .iter()
                .any(|e| e.id == p.work && e.kind == earth::EarthKind::Pit);
            if !pit || !wet.insert(p.work) || !(p.water_m3.is_finite() && p.water_m3 >= 0.0) {
                out.push(format!("pit water {} is not of one pit", p.work));
            }
        }
        // Hours bailed are tallied only at pits, one record each (M10a slice DS, fourth part).
        let mut bailed = civ_core::FastSet::default();
        for p in &self.pit_bailing {
            let pit = self
                .earthworks
                .iter()
                .any(|e| e.id == p.work && e.kind == earth::EarthKind::Pit);
            if !pit || !bailed.insert(p.work) || !(p.hours.is_finite() && p.hours >= 0.0) {
                out.push(format!("pit bailing {} is not of one pit", p.work));
            }
        }
        let (w_cm, h_cm) = (f64::from(w) * 100.0, f64::from(h) * 100.0);
        let mut seen = civ_core::FastSet::default();
        for d in &self.deposits {
            let b = &d.body;
            let (x, y) = (b.at_cm.0 as f64, b.at_cm.1 as f64);
            // An id the world gave, or one of the keyed space (M10a slice DS).
            let keyed = (deposits::KEYED_ID_BASE..1 << 53).contains(&d.id.get());
            if (d.id.get() >= next_id && !keyed) || !seen.insert(d.id) {
                out.push(format!("deposit {} is unallocated or repeated", d.id));
            }
            if !((0.0..=w_cm).contains(&x) && (0.0..=h_cm).contains(&y)) {
                out.push(format!("deposit {} is outside the map", d.id));
            }
            let sized = b.radius_cm > 0 && b.top_cm >= 0 && b.thickness_cm > 0;
            let held = b.initial_kg.is_finite()
                && b.initial_kg >= 0.0
                && d.taken_kg.is_finite()
                && d.removed_kg.is_finite()
                && (0.0..=b.initial_kg * (1.0 + 1e-9)).contains(&d.taken_kg)
                && (0.0..=b.initial_kg * (1.0 + 1e-9)).contains(&d.removed_kg)
                && d.taken_kg + d.removed_kg <= b.initial_kg * (1.0 + 1e-9);
            if !sized || !held || !(0.0..=1.0).contains(&b.quality) {
                out.push(format!("deposit {} has an invalid body or inventory", d.id));
            }
        }
        for e in &self.earthworks {
            let sized = e.rect.w > 0 && e.rect.h > 0 && e.side_run_cm > 0;
            let done = (0.0..=1.0).contains(&e.done) && e.cut_m3.is_finite() && e.cut_m3 >= 0.0;
            if e.id.get() >= next_id || !seen.insert(e.id) || !sized || !done {
                out.push(format!(
                    "earthwork {} is unallocated, repeated or malformed",
                    e.id
                ));
            }
            if e.version != earth::EARTH_VERSION {
                out.push(format!(
                    "earthwork {} is of version {}, which this build does not know",
                    e.id, e.version
                ));
            }
        }
        let mut bank_ids = civ_core::FastSet::default();
        let mut borrow_ids = civ_core::FastSet::default();
        for bank in &self.banks {
            let work = self.earthworks.iter().find(|w| w.id == bank.work);
            let borrow = self.earthworks.iter().find(|w| w.id == bank.borrow);
            let inside = |r: RectCm| {
                r.x >= 0
                    && r.y >= 0
                    && r.w > 0
                    && r.h > 0
                    && f64::from(r.x) + f64::from(r.w) <= w_cm
                    && f64::from(r.y) + f64::from(r.h) <= h_cm
            };
            let linked = work.is_some_and(|w| {
                w.kind == earth::EarthKind::Bank && inside(w.rect) && bank.inside_envelope(w.rect)
            }) && borrow.is_some_and(|w| {
                w.kind == earth::EarthKind::Pit && w.deposit.is_none() && inside(w.rect)
            });
            let supplied = work.zip(borrow).is_some_and(|(w, p)| {
                bank.supplied_by(w, p)
                    && bank.sediment_m3 <= f64::from(w.cut_m3) + bank.refill_m3 + 1e-6
                    && (f64::from(w.cut_m3) - bank.fill_m3() * f64::from(w.done)).abs() < 1e-3
            });
            // Counted as they always were: a bank of no whole shape claims neither of its works.
            let whole = bank.valid(map);
            let own = whole && bank_ids.insert(bank.work);
            let sole = own && borrow_ids.insert(bank.borrow);
            if !sole || !linked || !supplied {
                out.push(format!(
                    "bank {} has invalid geometry, links or earth accounting: {}",
                    bank.work,
                    bank_faults(bank, (work, borrow), (w_cm, h_cm), (whole, own, sole))
                ));
            }
        }
        for work in self
            .earthworks
            .iter()
            .filter(|w| w.kind == earth::EarthKind::Bank)
        {
            if !bank_ids.contains(&work.id) {
                out.push(format!("bank {} has no linear segment", work.id));
            }
        }
        // Each ditch is whole, takes from a reach of the map, and is the one segment of a ditch
        // earthwork whose earth is its channel's (M6b slice BG).
        let mut ditch_ids = civ_core::FastSet::default();
        for ditch in &self.ditches {
            let work = self
                .earthworks
                .iter()
                .find(|w| w.id == ditch.work && w.kind == earth::EarthKind::Ditch);
            let dug = work.is_some_and(|w| {
                (f64::from(w.cut_m3) - ditch.cut_m3() * f64::from(w.done)).abs()
                    < 1e-3 * ditch.cut_m3().max(1.0)
            });
            if !ditch.valid()
                || (ditch.reach as usize) >= map.reaches.len()
                || !ditch_ids.insert(ditch.work)
                || !dug
            {
                out.push(format!(
                    "ditch {} has invalid geometry, links or earth accounting",
                    ditch.work
                ));
            }
        }
        for work in self
            .earthworks
            .iter()
            .filter(|w| w.kind == earth::EarthKind::Ditch)
        {
            if !ditch_ids.contains(&work.id) {
                out.push(format!("ditch {} has no linear segment", work.id));
            }
        }
        if self
            .ditch_flows
            .iter()
            .any(|&(r, q)| (r as usize) >= map.reaches.len() || !q.is_finite())
        {
            out.push("a ditch flow names no reach or is not finite".to_owned());
        }
        let mut ids = civ_core::FastSet::default();
        for f in &self.fields {
            let r = f.rect;
            let inside = r.w > 0
                && r.h > 0
                && r.x >= 0
                && r.y >= 0
                && f64::from(r.x) + f64::from(r.w) <= w_cm
                && f64::from(r.y) + f64::from(r.h) <= h_cm;
            let finite = [
                f.work_h,
                f.tended_h,
                f.ground,
                f.clear_h_per_ha,
                f.sheaves_kg,
                f.water_mm,
                f.need_mm,
                f.got_mm,
            ]
            .iter()
            .all(|v| v.is_finite() && *v >= 0.0);
            if !ids.insert(f.id)
                || f.id.get() >= next_id
                || f.household.get() >= next_id
                || f.left_by.is_some_and(|h| h.get() >= next_id)
            {
                out.push(format!("field {} has a duplicate or unallocated id", f.id));
            }
            if !inside || !finite {
                out.push(format!("field {} is outside the map or malformed", f.id));
            }
        }
        let inside = |r: &RectCm| {
            r.w > 0
                && r.h > 0
                && r.x >= 0
                && r.y >= 0
                && f64::from(r.x) + f64::from(r.w) <= w_cm
                && f64::from(r.y) + f64::from(r.h) <= h_cm
        };
        for p in &self.plots {
            if !ids.insert(p.id) || p.id.get() >= next_id || p.household.get() >= next_id {
                out.push(format!("plot {} has a duplicate or unallocated id", p.id));
            }
            if !inside(&p.rect) {
                out.push(format!("plot {} is outside the map or malformed", p.id));
            }
        }
        for b in &self.buildings {
            if !ids.insert(b.id) || b.id.get() >= next_id || b.household.get() >= next_id {
                out.push(format!(
                    "building {} has a duplicate or unallocated id",
                    b.id
                ));
            }
            if !self.plots.iter().any(|p| p.id == b.plot) {
                out.push(format!("building {} stands on no known plot", b.id));
            }
            let ok = b.spec.footprint.bounds().is_some_and(|[x0, y0, x1, y1]| {
                inside(&RectCm {
                    x: x0,
                    y: y0,
                    w: x1 - x0,
                    h: y1 - y0,
                })
            });
            let stages = civ_grammar::Stage::ALL.len();
            if !ok || usize::from(b.stage) > stages || !(b.work_h.is_finite() && b.work_h >= 0.0) {
                out.push(format!("building {} is outside the map or malformed", b.id));
            }
        }
        out
    }

    /// Fills resource `r` at its equilibrium on `day`: what the yearly cycle of production and
    /// loss leaves standing for plant-like stocks, carrying capacity for animals. Used when a world
    /// is created, and for a resource added to the content after a world was saved.
    pub fn fill_equilibrium(&mut self, params: &LandParams, r: usize, day: i64) {
        let standing = self.standing(params, r, day);
        for p in 0..self.patches.len() {
            self.stocks[r][p] = self.equilibrium_at(params, r, p, standing) as f32;
        }
    }

    /// The stock resource `r` tends to in patch `p` on `day`, units.
    pub fn equilibrium(&self, params: &LandParams, r: usize, p: usize, day: i64) -> f64 {
        self.equilibrium_at(params, r, p, self.standing(params, r, day))
    }

    /// What stands of resource `r` on `day` relative to an even year ([`standing_weight`]; 1 for
    /// animals). The same for every patch, so it is worked out once per resource and day.
    pub fn standing(&self, params: &LandParams, r: usize, day: i64) -> f64 {
        match &params.resources[r].growth {
            Growth::Plant {
                loss_per_day,
                season,
                ..
            } => standing_weight(season, *loss_per_day, day),
            Growth::Deposit { .. } | Growth::Animal { .. } => 1.0,
        }
    }

    /// The stock resource `r` tends to in patch `p`, given its `standing` weight for the day.
    fn equilibrium_at(&self, params: &LandParams, r: usize, p: usize, standing: f64) -> f64 {
        match &params.resources[r].growth {
            Growth::Plant { loss_per_day, .. } => {
                if *loss_per_day > 0.0 {
                    self.even_production(params, r, p) * standing / loss_per_day
                } else {
                    0.0
                }
            }
            Growth::Animal { .. } => self.capacity(params, r, p),
            Growth::Deposit { stock_per_ha } => {
                let res = &params.resources[r];
                let class = self.patches.class[p] as usize;
                stock_per_ha.get(class).copied().unwrap_or(0.0)
                    * self.patches.resource_ha(res, p)
                    * f64::from(self.patches.richness[p])
            }
        }
    }

    /// Production of plant-like resource `r` in patch `p` on a day of season weight 1, units.
    fn even_production(&self, params: &LandParams, r: usize, p: usize) -> f64 {
        let Growth::Plant {
            production_per_ha_yr,
            ..
        } = &params.resources[r].growth
        else {
            return 0.0;
        };
        let res = &params.resources[r];
        let class = self.patches.class[p] as usize;
        let month = weather::month_of(self.weather.today.day);
        production_per_ha_yr.get(class).copied().unwrap_or(0.0)
            * self.patches.resource_ha(res, p)
            * f64::from(self.patches.richness[p])
            * self.water_effect(params, r, month)
            / DAYS_PER_YEAR as f64
    }

    /// What the soil water does to plant-like resource `r`'s production in month `month`: the
    /// wild cover's ease of drawing water now over what the month usually has, for a resource that
    /// follows it; 1 for the rest (ADR-0012 §5).
    pub fn water_effect(&self, params: &LandParams, r: usize, month: usize) -> f64 {
        match &params.resources[r].growth {
            Growth::Plant {
                follows_water: true,
                ..
            } => self
                .climatology
                .cover_factor(self.weather.cover_ease, month),
            _ => 1.0,
        }
    }

    /// Why field work cannot be done at `at` (metres) today, if it cannot (ADR-0012 §5): its
    /// ground too wet, under snow or frozen, at its own height.
    pub fn unworkable_at(
        &self,
        params: &LandParams,
        map: &WorldMap,
        at: (f32, f32),
    ) -> Option<Unworkable> {
        self.weather
            .unworkable(&params.weather, height_at(map, at.0, at.1))
    }

    /// The share of its yield field `f` is expected to give, from what its season so far shows:
    /// an average year's until it is sown (ADR-0012 §4).
    pub fn expected_water(&self, f: &Field) -> f64 {
        if f.stage != FieldStage::Sown {
            return 1.0;
        }
        self.climatology.expected_crop_factor(
            usize::from(f.crop),
            f64::from(f.need_mm),
            f64::from(f.got_mm),
        )
    }

    /// What field `f`'s season and soil allow its harvest of `crop` this year (ADR-0012 §2-3),
    /// with what its household's goods do for it (`aid`).
    pub fn allowance(
        &self,
        params: &LandParams,
        f: &Field,
        crop: &CropParams,
        aid: CropAid,
    ) -> Allowance {
        let supply_n = f64::from(f.soil.supply_n) + aid.soil_n_kg_ha.max(0.0);
        Allowance {
            water: self.water_factor(f) * aid.season,
            soil_kg_per_ha: params.soil.allows_kg_ha(supply_n, crop),
        }
    }

    /// The share of its yield field `f`'s season's water allows: 1 in a season of average water
    /// (ADR-0012 §2).
    pub fn water_factor(&self, f: &Field) -> f64 {
        self.climatology.crop_factor(
            usize::from(f.crop),
            f64::from(f.need_mm),
            f64::from(f.got_mm),
        )
    }

    /// Production of plant-like resource `r` in patch `p` on day `day`, units (0 for animals).
    pub fn production(&self, params: &LandParams, r: usize, p: usize, day: i64) -> f64 {
        let res = &params.resources[r];
        let Growth::Plant {
            production_per_ha_yr,
            season,
            ..
        } = &res.growth
        else {
            return 0.0;
        };
        let class = self.patches.class[p] as usize;
        let per_ha = production_per_ha_yr.get(class).copied().unwrap_or(0.0);
        per_ha
            * self.patches.resource_ha(res, p)
            * f64::from(self.patches.richness[p])
            * season_weight(season, day)
            * self.water_effect(params, r, weather::month_of(day))
            / DAYS_PER_YEAR as f64
    }

    /// Carrying capacity of animal resource `r` in patch `p`, units (0 for plant-like resources).
    pub fn capacity(&self, params: &LandParams, r: usize, p: usize) -> f64 {
        let res = &params.resources[r];
        let Growth::Animal {
            capacity_per_ha, ..
        } = &res.growth
        else {
            return 0.0;
        };
        let class = self.patches.class[p] as usize;
        capacity_per_ha.get(class).copied().unwrap_or(0.0)
            * self.patches.resource_ha(res, p)
            * f64::from(self.patches.richness[p])
    }

    /// The harvest rate a patch of resource `r` gives at its equilibrium on `day`, units per
    /// person-hour: what people expect of a patch they have not worked.
    pub fn typical_rate(&self, params: &LandParams, r: usize, p: usize, day: i64) -> f64 {
        self.typical_rate_at(params, r, p, self.standing(params, r, day))
    }

    /// [`Land::typical_rate`], given the resource's `standing` weight for the day
    /// ([`Land::standing`]), for callers that ask about many patches.
    pub fn typical_rate_at(&self, params: &LandParams, r: usize, p: usize, standing: f64) -> f64 {
        let res = &params.resources[r];
        let eq = self.equilibrium_at(params, r, p, standing);
        let half = res.half_rate_stock_per_ha * self.patches.resource_ha(res, p);
        if eq <= 0.0 || half <= 0.0 {
            0.0
        } else {
            res.max_rate_per_hour * eq / (eq + half)
        }
    }

    /// What `hours` of a capable adult's work around each patch would gather of resource `r` if
    /// the land were at its equilibrium on `day`, units, by patch: what people expect of land they
    /// have not worked. It is what the harvest would take there ([`Land::gather_around`]): the
    /// richest patch of the block a trip ranges over at each step, at that patch's own density,
    /// drawn down as the work goes on. A block with little of the resource promises little however
    /// rich it is per hectare (a few cells of river hold few fish), and one rich patch among bare
    /// ones promises what working it gives (M11d, thirteenth part: the block's stock pooled over
    /// all its ground, bare patches too, promised a third of that for bog ore in a single wet
    /// patch).
    pub fn typical_yields(&self, params: &LandParams, r: usize, hours: f64, day: i64) -> Vec<f32> {
        let mut kept = KeptYields::default();
        self.typical_yields_kept(params, r, hours, day, &mut kept);
        kept.yields
    }

    /// [`Land::typical_yields`], kept in `kept`: where the stocks and densities every patch is
    /// expected at are, bit for bit, those it was last worked out from for the same resource and
    /// hours, what it gave then (the harvest is a function of them alone). A stock that does not
    /// grow with the seasons (game, fish, stone, ore) is expected at the same level every day.
    pub fn typical_yields_kept<'a>(
        &self,
        params: &LandParams,
        r: usize,
        hours: f64,
        day: i64,
        kept: &'a mut KeptYields,
    ) -> &'a [f32] {
        let res = &params.resources[r];
        let n = self.patches.len();
        let standing = self.standing(params, r, day);
        let stock: Vec<f64> = (0..n)
            .map(|p| self.equilibrium_at(params, r, p, standing))
            .collect();
        let half: Vec<f64> = (0..n)
            .map(|p| res.half_rate_stock_per_ha * self.patches.resource_ha(res, p))
            .collect();
        let key = (
            r,
            hours.to_bits(),
            res.max_rate_per_hour.to_bits(),
            res.range_patches,
            (self.patches.cols, self.patches.rows),
        );
        let same = |a: &[f64], b: &[f64]| {
            a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
        };
        if kept.key == Some(key) && same(&kept.stock, &stock) && same(&kept.half, &half) {
            return &kept.yields;
        }
        let mut block: Vec<(f64, f64)> = Vec::new();
        let yields = (0..n)
            .map(|p| {
                block.clear();
                block.extend(
                    self.block(p, res.range_patches)
                        .map(|q| (stock[q], half[q]))
                        .filter(|&(s, _)| s > 0.0),
                );
                harvest_steps(&mut block, res.max_rate_per_hour, 1.0, hours) as f32
            })
            .collect();
        *kept = KeptYields {
            key: Some(key),
            stock,
            half,
            yields,
        };
        &kept.yields
    }

    /// Lives every day up to and including `day`: each day's weather (snow, the soil under the
    /// wild cover, the growing fields' water), on the first of January the fields' soils (ADR-0012
    /// §3), then growth and loss of the stocks. Each day's step is exact for constant rates over
    /// the day, so splitting an advance changes nothing. Animals spread on the first day of each
    /// month.
    pub fn advance_to_day(&mut self, params: &LandParams, map: &WorldMap, day: i64) {
        while self.stock_day < day {
            let d = self.stock_day + 1;
            // These depths describe the day that elapsed. Tomorrow's flow must not erase
            // an expired one-day loading before its erosion is accounted for.
            for bank in &mut self.banks {
                if let Some(work) = self.earthworks.iter().find(|w| w.id == bank.work) {
                    banks::overtop_day(
                        bank,
                        work,
                        map,
                        &self.floodplain,
                        &self.flood_depths,
                        params.banks,
                        &mut self.ground,
                    );
                    // Water held against it seeps through, and its new fill settles (M6b
                    // slice BG).
                    banks::pipe_day(
                        bank,
                        work,
                        map,
                        &self.floodplain,
                        &self.flood_depths,
                        params.banks,
                        &self.ground,
                    );
                    banks::settle_day(bank, work, params.banks);
                }
            }
            let water = self.weather.live(&params.weather, &self.climatology);
            self.water_fields(&params.weather, map, &water, d);
            self.water.day(&params.water, water.surplus_mm);
            self.storm_checks
                .retain(|c| c.day >= self.weather.today.day);
            self.river_forcings
                .retain(|f| self.weather.today.day < f.until_day);
            self.irrigate(params, map, d);
            let reaches = self.river_flows(map, params, self.weather.today.day);
            self.update_floods(map, reaches);
            self.flood_exposure_day(map);
            if day_of_year(d) == soil::TURN_DAY {
                let year = i32::try_from(d.div_euclid(DAYS_PER_YEAR) + 1).unwrap_or(i32::MAX);
                for f in &mut self.fields {
                    f.soil.turn(&params.soil, f64::from(f.ground), year);
                    f.regrow(params.soil.regrown_years, year);
                }
                // A way's cleared margin left unkept grows over with the same wild cover (backlog
                // D, fourteenth item).
                self.ways.regrow(
                    params.soil.regrown_years,
                    year,
                    carting::TRAIL_TREAD_M as f32,
                );
            }
            let month_start = MONTH_STARTS[..12].contains(&day_of_year(d));
            for (r, res) in params.resources.iter().enumerate() {
                match &res.growth {
                    Growth::Plant { loss_per_day, .. } => {
                        let keep = (-loss_per_day).exp();
                        for p in 0..self.patches.len() {
                            let prod = self.production(params, r, p, d);
                            let s = f64::from(self.stocks[r][p]);
                            let next = if *loss_per_day > 0.0 {
                                s * keep + prod / loss_per_day * (1.0 - keep)
                            } else {
                                s + prod
                            };
                            self.stocks[r][p] = next as f32;
                        }
                    }
                    // What is dug or carried off is gone.
                    Growth::Deposit { .. } => {}
                    Growth::Animal {
                        growth_per_year,
                        spread_per_month,
                        ..
                    } => {
                        if month_start {
                            self.spread(params, r, *spread_per_month);
                        }
                        let e = (-growth_per_year / DAYS_PER_YEAR as f64).exp();
                        for p in 0..self.patches.len() {
                            let k = self.capacity(params, r, p);
                            let s = f64::from(self.stocks[r][p]).max(0.0);
                            // Exact logistic step; nothing lives where the habitat holds none.
                            let next = if k <= 0.0 || s <= 0.0 {
                                0.0
                            } else {
                                k / (1.0 + (k / s - 1.0) * e)
                            };
                            self.stocks[r][p] = next as f32;
                        }
                    }
                }
            }
            self.stock_day = d;
        }
    }

    /// Lives day `day`'s water for each growing field (ADR-0012 §2): from the day it was sown to
    /// the day before it ripens, its root zone gains what reached the ground of its height's band
    /// and its crop uses what its stage needs, as far as the zone's water lets it. A crop starts
    /// with the water the ground under the wild cover had that morning.
    fn water_fields(
        &mut self,
        params: &WeatherParams,
        map: &WorldMap,
        water: &weather::DayWater,
        day: i64,
    ) {
        for f in &mut self.fields {
            if f.stage != FieldStage::Sown {
                continue;
            }
            let Some(cw) = self.climatology.crops.get(usize::from(f.crop)) else {
                continue;
            };
            let t = day - f.sown_day;
            if t < 0 || t >= i64::from(cw.grow_days) {
                continue;
            }
            if t == 0 {
                f.water_mm = water.soil_before_mm as f32;
                (f.need_mm, f.got_mm) = (0.0, 0.0);
            }
            let (x, y) = f.rect.centre_m();
            let band = self.weather.band_of(height_at(map, x, y));
            let need = cw.kc_on(t) * water.et0_mm[band];
            let mut zone = f64::from(f.water_mm);
            let got = weather::root_zone_day(&mut zone, water.input_mm[band], need, params);
            f.water_mm = zone as f32;
            f.need_mm = (f64::from(f.need_mm) + need) as f32;
            f.got_mm = (f64::from(f.got_mm) + got) as f32;
        }
    }

    /// Lives day `day`'s irrigation (M6b slice BG): each open ditch takes, from what its reach
    /// still carries after the ditches above it, what its field's growing crop's root zone lacks
    /// to be full, within its capacity and share. The field keeps its share; what seeped on the
    /// way recharges the ground water under the ditch's middle, and what the field did not keep
    /// returns to the river below the intake. Today's takings and returns are kept as changes to
    /// the reaches' flows, passed on down the river.
    fn irrigate(&mut self, params: &LandParams, map: &WorldMap, day: i64) {
        self.ditch_flows.clear();
        if self.ditches.is_empty() {
            return;
        }
        let mut spare = self.river_flows(map, params, self.weather.today.day);
        let total_mm = params.weather.soil_water_mm;
        for i in 0..self.ditches.len() {
            let ditch = self.ditches[i];
            let Some(work) = self.earthworks.iter().find(|w| w.id == ditch.work).copied() else {
                continue;
            };
            let Some(f) = self.fields.iter_mut().find(|f| f.id == ditch.field) else {
                continue;
            };
            let growing = f.stage == FieldStage::Sown
                && self
                    .climatology
                    .crops
                    .get(usize::from(f.crop))
                    .is_some_and(|cw| (0..i64::from(cw.grow_days)).contains(&(day - f.sown_day)));
            // The area under the crop, square metres: a share kept at the sowing window's close
            // is watered alone.
            let area =
                f64::from(f.rect.w) * f64::from(f.rect.h) / 10_000.0 * f64::from(f.sown_share);
            if !growing || area <= 0.0 {
                continue;
            }
            let lacks = (total_mm - f64::from(f.water_mm)).max(0.0) / 1000.0 * area;
            let r = ditch.reach as usize;
            let q = spare.get(r).copied().map_or(0.0, f64::from);
            let got = ditches::ditch_day(&ditch, &work, &params.ditches, lacks, q);
            if got.taken_m3 <= 0.0 {
                continue;
            }
            f.water_mm = (f64::from(f.water_mm) + got.kept_m3 / area * 1000.0).min(total_mm) as f32;
            let mid = (
                ((ditch.a[0] + ditch.b[0]) / 2.0) as f32,
                ((ditch.a[1] + ditch.b[1]) / 2.0) as f32,
            );
            self.water
                .recharge(self.patches.of_point(mid.0, mid.1), got.seeped_m3);
            let (take, back) = (
                (got.taken_m3 / 86_400.0) as f32,
                (got.returned_m3 / 86_400.0) as f32,
            );
            let below = map.reaches.get(r).and_then(|x| x.downstream);
            let mut at = Some(r);
            while let Some(x) = at.filter(|&x| x < spare.len()) {
                spare[x] = (spare[x] - take).max(0.0);
                at = map.reaches[x].downstream.map(|d| d as usize);
            }
            let mut at = below.map(|d| d as usize);
            while let Some(x) = at.filter(|&x| x < spare.len()) {
                spare[x] += back;
                at = map.reaches[x].downstream.map(|d| d as usize);
            }
            self.ditch_flows.push((ditch.reach, -take));
            if let Some(d) = below {
                self.ditch_flows.push((d, back));
            }
            let seg = &mut self.ditches[i];
            seg.taken_m3 += got.taken_m3;
            seg.kept_m3 += got.kept_m3;
            seg.seeped_m3 += got.seeped_m3;
            seg.returned_m3 += got.returned_m3;
        }
    }

    /// Lets animals of resource `r` move between neighbouring patches toward an even share of
    /// each patch's capacity: between each pair of neighbours, `share / 8` of the difference in
    /// how full they are flows from the fuller to the emptier, scaled by the smaller capacity.
    /// Nothing moves while every patch is equally full, a hunted-out patch fills from around it,
    /// and the total is kept.
    fn spread(&mut self, params: &LandParams, r: usize, share: f64) {
        if share <= 0.0 {
            return;
        }
        let n = self.patches.len();
        let capacity: Vec<f64> = (0..n).map(|p| self.capacity(params, r, p)).collect();
        let full: Vec<f64> = (0..n)
            .map(|p| {
                if capacity[p] > 0.0 {
                    f64::from(self.stocks[r][p]) / capacity[p]
                } else {
                    0.0
                }
            })
            .collect();
        let mut next: Vec<f64> = self.stocks[r].iter().map(|&s| f64::from(s)).collect();
        let cols = self.patches.cols as usize;
        let rows = self.patches.rows as usize;
        // Each pair once: the east, south-west, south and south-east neighbours.
        const FORWARD: [(i64, i64); 4] = [(1, 0), (-1, 1), (0, 1), (1, 1)];
        for p in 0..n {
            if capacity[p] <= 0.0 {
                continue;
            }
            let (px, py) = ((p % cols) as i64, (p / cols) as i64);
            for (dx, dy) in FORWARD {
                let (x, y) = (px + dx, py + dy);
                if x < 0 || y < 0 || x >= cols as i64 || y >= rows as i64 {
                    continue;
                }
                let q = y as usize * cols + x as usize;
                if capacity[q] <= 0.0 {
                    continue;
                }
                let flow = share / 8.0 * (full[p] - full[q]) * capacity[p].min(capacity[q]);
                next[p] -= flow;
                next[q] += flow;
            }
        }
        for (dst, v) in self.stocks[r].iter_mut().zip(next) {
            *dst = v.max(0.0) as f32;
        }
    }

    /// Harvest rate of resource `r` in patch `p` now, units per person-hour.
    pub fn gather_rate(&self, params: &LandParams, r: usize, p: usize) -> f64 {
        let res = &params.resources[r];
        let s = f64::from(self.stocks[r][p]).max(0.0);
        let half = res.half_rate_stock_per_ha * self.patches.resource_ha(res, p);
        if s <= 0.0 || half <= 0.0 {
            0.0
        } else {
            res.max_rate_per_hour * s / (s + half)
        }
    }

    /// The patches within `range` of patch `p` (a square of side `2·range + 1`): the area one
    /// trip ranges over.
    pub fn block(&self, p: usize, range: u32) -> impl Iterator<Item = usize> + '_ {
        let (cols, rows) = (self.patches.cols as i64, self.patches.rows as i64);
        let (px, py) = (p as i64 % cols, p as i64 / cols);
        let r = i64::from(range);
        (-r..=r).flat_map(move |dy| {
            (-r..=r).filter_map(move |dx| {
                let (x, y) = (px + dx, py + dy);
                (x >= 0 && y >= 0 && x < cols && y < rows).then_some((y * cols + x) as usize)
            })
        })
    }

    /// Harvests resource `r` around patch `p` for `hours` of one person's work at `efficiency`
    /// (1 = a capable adult). Continuous resources take what the falling rate yields; discrete
    /// ones take a whole number of units, drawn with the uniform `u` from the count the same
    /// work would be expected to yield. Returns units taken.
    pub fn harvest(
        &mut self,
        params: &LandParams,
        r: usize,
        p: usize,
        hours: f64,
        efficiency: f64,
        u: f64,
    ) -> f64 {
        if !params.resources[r].discrete {
            return self.gather_around(params, r, p, hours, efficiency);
        }
        let range = params.resources[r].range_patches;
        let block: Vec<usize> = self.block(p, range).collect();
        // The expected count, as the continuous harvest would take it, without taking anything.
        let saved = self.stocks[r].clone();
        let expected = self.gather_around(params, r, p, hours, efficiency);
        self.stocks[r] = saved;
        let count = f64::from(poisson_quantile(expected, u));
        // Take whole animals from the richest patches; the block may hold fewer than counted.
        let mut left = count;
        let mut taken = 0.0;
        while left > 0.0 {
            let Some(&best) = block
                .iter()
                .filter(|&&q| self.stocks[r][q] > 0.0)
                .max_by(|&&a, &&b| self.stocks[r][a].total_cmp(&self.stocks[r][b]))
            else {
                break;
            };
            let take = left.min(f64::from(self.stocks[r][best]));
            self.stocks[r][best] -= take as f32;
            taken += take;
            left -= take;
        }
        taken
    }

    /// Takes `hours` of one person's gathering of resource `r` around patch `p`: at each of a
    /// dozen small steps the gatherer works the richest patch of the block (the patch and its
    /// neighbours), as a forager moves to the best spot. Returns what was gathered.
    pub fn gather_around(
        &mut self,
        params: &LandParams,
        r: usize,
        p: usize,
        hours: f64,
        efficiency: f64,
    ) -> f64 {
        const STEPS: u32 = 12;
        let dt = hours / f64::from(STEPS);
        let block: Vec<usize> = self.block(p, params.resources[r].range_patches).collect();
        let mut total = 0.0;
        for _ in 0..STEPS {
            let Some(&best) = block
                .iter()
                .max_by(|&&a, &&b| self.stocks[r][a].total_cmp(&self.stocks[r][b]))
            else {
                break;
            };
            let take = (self.gather_rate(params, r, best) * efficiency * dt)
                .min(f64::from(self.stocks[r][best]).max(0.0));
            self.stocks[r][best] -= take as f32;
            total += take;
        }
        total
    }

    /// What `hours` more of one person's gathering of resource `r` around patch `p` at
    /// `efficiency` would take now, as [`Land::gather_around`] would take it, without taking
    /// anything: what a gatherer sees is left of a place as they leave it (ADR-0043 §1).
    pub fn yield_around(
        &self,
        params: &LandParams,
        r: usize,
        p: usize,
        hours: f64,
        efficiency: f64,
    ) -> f64 {
        let res = &params.resources[r];
        let mut block: Vec<(f64, f64)> = self
            .block(p, res.range_patches)
            .map(|q| {
                (
                    f64::from(self.stocks[r][q]).max(0.0),
                    res.half_rate_stock_per_ha * self.patches.resource_ha(res, q),
                )
            })
            .collect();
        harvest_steps(&mut block, res.max_rate_per_hour, efficiency, hours)
    }

    /// Takes `hours` of one person's gathering of resource `r` from patch `p`, scaled by
    /// `efficiency` (skill and capacity, 1 = a capable adult). Returns what was gathered. The
    /// rate falls as the stock falls, integrated in small steps.
    pub fn gather(
        &mut self,
        params: &LandParams,
        r: usize,
        p: usize,
        hours: f64,
        efficiency: f64,
    ) -> f64 {
        const STEPS: u32 = 12;
        let dt = hours / f64::from(STEPS);
        let mut total = 0.0;
        for _ in 0..STEPS {
            let take = (self.gather_rate(params, r, p) * efficiency * dt)
                .min(f64::from(self.stocks[r][p]).max(0.0));
            self.stocks[r][p] -= take as f32;
            total += take;
        }
        total
    }
}

/// What `hours` of one person's gathering at `efficiency` would take from a block whose patches
/// hold `block` (stock, units; the stock at which the rate is half `max_rate`, units), as
/// [`Land::gather_around`] takes it: at each of a dozen small steps the richest patch, at the rate
/// its own stock gives. The stocks are drawn down as it goes.
/// Today's flood depth at a point (metres) in `depths` (one per cell), read at the cell holding
/// it, as a building's or a field's exposure reads it.
fn flood_depth_at(depths: &[f32], map: &WorldMap, x_m: f64, y_m: f64) -> f32 {
    let cell_size = f64::from(map.cell_size_m).max(1e-3);
    let mw = map.width as usize;
    let mh = map.height as usize;
    let cx = ((x_m / cell_size).floor() as usize).min(mw.saturating_sub(1));
    let cy = ((y_m / cell_size).floor() as usize).min(mh.saturating_sub(1));
    depths.get(cy * mw + cx).copied().unwrap_or(0.0)
}

fn harvest_steps(block: &mut [(f64, f64)], max_rate: f64, efficiency: f64, hours: f64) -> f64 {
    const STEPS: u32 = 12;
    let dt = hours.max(0.0) / f64::from(STEPS);
    let mut total = 0.0;
    for _ in 0..STEPS {
        let Some(best) = block.iter_mut().max_by(|a, b| a.0.total_cmp(&b.0)) else {
            break;
        };
        let (s, half) = *best;
        if s <= 0.0 || half <= 0.0 {
            break;
        }
        let take = (max_rate * s / (s + half) * efficiency * dt).min(s);
        best.0 -= take;
        total += take;
    }
    total
}

/// What kept expected yields are keyed on: the resource, the hours' bits, its rate's bits, its
/// range and the patch grid.
type YieldKey = (usize, u64, u64, u32, (u32, u32));

/// What [`Land::typical_yields_kept`] last worked out for one resource and length of work, with
/// the stocks and densities by patch it was worked out from. Derived, never saved.
#[derive(Clone, Debug, Default)]
pub struct KeptYields {
    /// The resource, the hours' bits, its rate's bits, its range and the patch grid.
    key: Option<YieldKey>,
    stock: Vec<f64>,
    half: Vec<f64>,
    yields: Vec<f32>,
}

impl KeptYields {
    /// Bytes they hold ([`civ_core::heap`]).
    pub fn heap_bytes(&self) -> usize {
        use civ_core::heap::list;
        list(&self.stock) + list(&self.half) + list(&self.yields)
    }
}

/// A physical storm evaluation, kept apart from historical damage records.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StormCheck {
    pub building: PermanentId,
    pub group: u32,
    pub day: i64,
    /// Zero for the natural storm; otherwise the observer's recorded pulse.
    pub observer: u32,
}

/// An observer's minimum reach flow until midnight at `until_day` (exclusive).
#[derive(Clone, Debug, PartialEq)]
pub struct RiverForcing {
    pub reach: u32,
    pub discharge_m3s: f32,
    pub until_day: i64,
    pub influence: u32,
}

/// The river hydraulics a landscape of `climatology` has: bankfull at its rivers' 1.4-year flow
/// ([`Climatology::bankfull_flow_factor`]), the rest as [`ManningParams`] has them.
pub fn manning(climatology: &Climatology) -> ManningParams {
    ManningParams {
        bankfull_factor: climatology.bankfull_flow_factor,
        ..ManningParams::default()
    }
}

/// Which of a bank's conditions fail, with their numbers, for [`Land::problems`]' own words: its
/// shape, its earthwork and borrow pit, and the earth in them. `size_cm` is the map's.
fn bank_faults(
    bank: &banks::BankSegment,
    (work, borrow): (Option<&earth::Earthwork>, Option<&earth::Earthwork>),
    size_cm: (f64, f64),
    (whole, own, sole): (bool, bool, bool),
) -> String {
    let mut why: Vec<String> = Vec::new();
    if !whole {
        why.push(format!(
            "its shape is not whole or leaves the map ({bank:?})"
        ));
    } else if !own {
        why.push("another segment has its earthwork".to_owned());
    } else if !sole {
        why.push(format!("another bank has its borrow pit {}", bank.borrow));
    }
    let outside = |r: RectCm| {
        r.x < 0
            || r.y < 0
            || r.w <= 0
            || r.h <= 0
            || f64::from(r.x) + f64::from(r.w) > size_cm.0
            || f64::from(r.y) + f64::from(r.h) > size_cm.1
    };
    match work {
        None => why.push("its earthwork is missing".to_owned()),
        Some(w) => {
            if w.kind != earth::EarthKind::Bank {
                why.push(format!("its earthwork is a {:?}", w.kind));
            }
            if outside(w.rect) {
                why.push(format!("its earthwork leaves the map ({:?})", w.rect));
            }
            if !bank.inside_envelope(w.rect) {
                why.push(format!(
                    "its foot leaves its earthwork's ground ({:?}; from {:?} to {:?}, {} m high)",
                    w.rect, bank.a, bank.b, bank.height_m
                ));
            }
            let (placed, done) = (f64::from(w.cut_m3), f64::from(w.done));
            let share = bank.fill_m3() * done;
            if (placed - share).abs() >= 1e-3 {
                why.push(format!(
                    "{placed:.6} m³ were placed where its share done, {done:.8} of {:.6}, is \
                     {share:.6}",
                    bank.fill_m3()
                ));
            }
            if bank.sediment_m3 > placed + bank.refill_m3 + 1e-6 {
                why.push(format!(
                    "{:.6} m³ were washed off it, of {placed:.6} placed and {:.6} put back",
                    bank.sediment_m3, bank.refill_m3
                ));
            }
        }
    }
    match borrow {
        None => why.push(format!("its borrow pit {} is missing", bank.borrow)),
        Some(p) => {
            if p.kind != earth::EarthKind::Pit || p.deposit.is_some() {
                why.push(format!(
                    "its borrow pit {} is a {:?} of deposit {:?}",
                    p.id, p.kind, p.deposit
                ));
            }
            if outside(p.rect) {
                why.push(format!("its borrow pit leaves the map ({:?})", p.rect));
            }
        }
    }
    if let (Some(w), Some(p)) = (work, borrow) {
        let laid = f64::from(w.cut_m3) + bank.refill_m3;
        let dug = f64::from(p.cut_m3) * bank.compacted_per_bank;
        if laid > dug + 1e-3 {
            why.push(format!(
                "{laid:.6} m³ lie in it, {:.6} of them put back, and its pit gave {dug:.6} \
                 ({:.6} m³ dug at {}): {:.6} m³ from nowhere",
                bank.refill_m3,
                p.cut_m3,
                bank.compacted_per_bank,
                laid - dug
            ));
        }
    }
    if why.is_empty() {
        // A number that is no number answers no comparison.
        why.push(format!(
            "a number of it is no number ({bank:?}, {work:?}, {borrow:?})"
        ));
    }
    why.join("; ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use civ_world::{Climate, WATER_RIVER};

    pub(crate) fn params() -> LandParams {
        let flat = [1.0; 12];
        LandParams {
            patch_cells: 4,
            channel_area_km2: 1e9,
            habitats: vec![
                HabitatRule {
                    id: "water".into(),
                    name: "Water".into(),
                    min_water_fraction: Some(0.5),
                    max_median_hand_m: None,
                    max_mean_slope: None,
                    arable: false,
                    clear_h_per_ha: 0.0,
                    wetness: 1.0,
                },
                HabitatRule {
                    id: "flat".into(),
                    name: "Flat".into(),
                    min_water_fraction: None,
                    max_median_hand_m: Some(3.0),
                    max_mean_slope: Some(0.05),
                    arable: true,
                    clear_h_per_ha: 0.0,
                    wetness: 1.0,
                },
                HabitatRule {
                    id: "rest".into(),
                    name: "Rest".into(),
                    min_water_fraction: None,
                    max_median_hand_m: None,
                    max_mean_slope: None,
                    arable: false,
                    clear_h_per_ha: 0.0,
                    wetness: 1.0,
                },
            ],
            richness_min: 1.0,
            richness_max: 1.0,
            richness_feature_m: 500.0,
            resources: vec![
                ResourceParams {
                    id: "plants".into(),
                    name: "Plants".into(),
                    good: 0,
                    unit_kg: 1.0,
                    discrete: false,
                    in_water: false,
                    range_patches: 1,
                    growth: Growth::Plant {
                        production_per_ha_yr: vec![0.0, 36_500.0, 3_650.0],
                        loss_per_day: 0.05,
                        season: flat,
                        follows_water: false,
                    },
                    max_rate_per_hour: 1000.0,
                    half_rate_stock_per_ha: 100.0,
                    reaped: false,
                },
                ResourceParams {
                    id: "deer".into(),
                    name: "Deer".into(),
                    good: 1,
                    unit_kg: 30.0,
                    discrete: true,
                    in_water: false,
                    range_patches: 1,
                    growth: Growth::Animal {
                        capacity_per_ha: vec![0.0, 20.0, 10.0],
                        growth_per_year: 0.3,
                        spread_per_month: 0.25,
                    },
                    max_rate_per_hour: 2.0,
                    half_rate_stock_per_ha: 50.0,
                    reaped: false,
                },
                ResourceParams {
                    id: "fish".into(),
                    name: "Fish".into(),
                    good: 2,
                    unit_kg: 1.0,
                    discrete: false,
                    in_water: true,
                    range_patches: 1,
                    growth: Growth::Animal {
                        capacity_per_ha: vec![200.0, 200.0, 200.0],
                        growth_per_year: 0.6,
                        spread_per_month: 0.3,
                    },
                    max_rate_per_hour: 2.0,
                    half_rate_stock_per_ha: 100.0,
                    reaped: false,
                },
            ],
            weather: weather::tests::params(),
            soil: soil::tests::params(),
            paths: PathParams {
                wear_per_walk: 0.01,
                half_life_days: 120.0,
                trail_at: 0.3,
                trail_until: 0.15,
            },
            deposits: Vec::new(),
            water: WaterParams::default(),
            banks: banks::BankParams::default(),
            ditches: ditches::DitchParams::default(),
            way_works: ways::WayWorkParams::default(),
            track: None,
            gas_main: None,
            wire: None,
            contamination: ContaminationParams::default(),
        }
    }

    /// A test landscape's climatology, with the test crop.
    pub(crate) fn climatology(p: &LandParams, seed: u64) -> Climatology {
        Climatology::new(
            &p.weather,
            &p.water,
            &[fields::tests::crop()],
            800.0,
            48.0,
            1,
            seed,
        )
    }

    /// Land on the test map, made on `today`.
    pub(crate) fn create(p: &LandParams, seed: u64, today: i64) -> Land {
        Land::create(&map(), p, seed, today, climatology(p, seed))
    }

    pub(crate) fn map() -> WorldMap {
        // 8 x 8 cells of 8 m: a river along x = 0..2 (the west quarter), flat land elsewhere,
        // rising steeply in the south-east patch.
        let (w, h) = (8u32, 8u32);
        let n = (w * h) as usize;
        let mut elevation = vec![10.0; n];
        let mut water = vec![WATER_LAND; n];
        let mut receivers = vec![4u8; n];
        for i in 0..n {
            let (x, y) = (i % 8, i / 8);
            if x < 2 {
                water[i] = WATER_RIVER;
                receivers[i] = 8;
            }
            // Steep inside the south-east patch only, one cell in from its edges, so slopes
            // measured from the flat patches' edge cells stay flat.
            if x >= 5 && y >= 5 {
                elevation[i] = 10.0 + 4.0 * ((x - 5) + (y - 5)) as f32;
            }
        }
        WorldMap {
            width: w,
            height: h,
            cell_size_m: 8.0,
            sea_level_m: 0.0,
            elevation,
            receivers,
            water,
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

    #[test]
    fn the_deepest_flood_over_works_is_read_at_each_ones_centre() {
        // A flood keeps the deepest water over a building or a field on any of its days (plan §8
        // 34, twelfth item): each read at its centre's cell, as wetting and drowning read it,
        // never water over ground nobody built or sowed on.
        let p = params();
        let m = map();
        let mut land = create(&p, 1, 0);
        assert_eq!(
            land.deepest_flood_over_works(&m),
            0.0,
            "nothing built or sown"
        );
        let id = |n| PermanentId::from_raw(n).expect("id");
        // A hut whose centre stands at (12, 44) m, in cell (1, 5).
        land.buildings.push(Building::new(
            id(9),
            id(2),
            id(8),
            civ_grammar::BuildingSpec {
                program: "core:building/hut".into(),
                version: civ_grammar::HUT_VERSION,
                footprint: civ_grammar::Footprint::Round {
                    x: 1200,
                    y: 4400,
                    radius: 300,
                },
                storeys: 1,
                params: [0; civ_grammar::PARAMS],
                materials: Vec::new(),
                style_seed: 0,
            },
            SimTime::ZERO,
        ));
        // A field 10 m by 20 m whose centre is (25, 10) m, in cell (3, 1).
        let mut field = fields::tests::field();
        field.rect = RectCm {
            x: 2000,
            y: 0,
            w: 1000,
            h: 2000,
        };
        land.fields.push(field);
        let cell = |x: usize, y: usize| y * m.width as usize + x;
        land.flood_depths[cell(7, 7)] = 2.0; // deep water over nothing of anyone's
        land.flood_depths[cell(2, 5)] = 1.5; // beside the hut's cell
        assert_eq!(
            land.deepest_flood_over_works(&m),
            0.0,
            "no work under water"
        );
        land.flood_depths[cell(1, 5)] = 0.4;
        land.flood_depths[cell(3, 1)] = 0.3;
        assert_eq!(land.deepest_flood_over_works(&m), 0.4, "over the hut");
        land.flood_depths[cell(1, 5)] = 0.1;
        assert_eq!(land.deepest_flood_over_works(&m), 0.3, "over the field");
        // A work whose centre lies past the map's edge reads the edge's cell.
        land.fields[0].rect.x = 7000;
        land.flood_depths[cell(7, 1)] = 0.9;
        assert_eq!(land.deepest_flood_over_works(&m), 0.9, "at the map's edge");
        land.fields[0].rect.x = 2000;
        land.fields[0].rect.y = 7000;
        land.flood_depths[cell(3, 7)] = 0.8;
        assert_eq!(
            land.deepest_flood_over_works(&m),
            0.8,
            "at the map's south edge"
        );
    }

    /// A rule for bodies of good `good` nearly anywhere, some of them in the test map.
    fn rule(good: usize, keyed_ids: bool) -> deposits::DepositRule {
        deposits::DepositRule {
            good,
            slope: (0.0, 10.0),
            hand_m: (0.0, 1e6),
            per_km2: 400.0,
            radius_m: (5.0, 20.0),
            top_m: (0.0, 1.0),
            thickness_m: (0.5, 2.0),
            quality: (0.4, 0.9),
            exposed_share: 0.3,
            density_kg_m3: 1_800.0,
            dig_h_per_m3: 0.0,
            working: "pit".to_owned(),
            k_m_day: 0.0,
            keyed_ids,
        }
    }

    /// B18: a world begun under a profile's first rules gains, once, the bodies of the keyed rules
    /// added after them, where and as a new world has them, and nothing else of it moves; a world
    /// that does not know how many it laid gains only the ones it lacks.
    #[test]
    fn a_world_gains_the_bodies_of_a_rule_added_later_once_as_a_new_world_has_them() {
        let with = |rules: &[deposits::DepositRule]| {
            let mut p = params();
            p.deposits = rules.to_vec();
            p
        };
        let old = with(&[rule(3, false), rule(4, true)]);
        let new = with(&[rule(3, false), rule(4, true), rule(5, true), rule(6, false)]);
        let begun = |p: &LandParams| {
            let mut land = create(p, 1, 400);
            let mut ids = civ_core::IdAllocator::new();
            land.place_deposits(&map(), p, 7, &mut ids);
            (land, ids)
        };
        let (fresh, _) = begun(&new);
        let keyed = |r: usize| -> Vec<deposits::Deposit> {
            fresh
                .deposits
                .iter()
                .copied()
                .filter(|d| deposits::keyed_by(d.id, r))
                .collect()
        };
        assert!(!keyed(1).is_empty() && !keyed(2).is_empty());
        for counted in [true, false] {
            let (mut land, mut ids) = begun(&old);
            assert_eq!(land.deposit_rules, 2);
            land.deposits[0].taken_kg = 5.0;
            let (before, next) = (land.deposits.clone(), ids.peek_next());
            if !counted {
                land.deposit_rules = 0;
            }
            let n = land.place_new_deposits(&map(), &new, 7, &mut ids);
            assert_eq!(&land.deposits[..before.len()], &before[..]);
            // The unkeyed rule's bodies are not laid: only a new world has them.
            assert_eq!(&land.deposits[before.len()..], &keyed(2)[..]);
            assert_eq!((n, ids.peek_next()), (keyed(2).len(), next));
            assert_eq!(land.deposit_rules, 4);
            // Not again.
            let all = land.deposits.clone();
            assert_eq!(land.place_new_deposits(&map(), &new, 7, &mut ids), 0);
            assert_eq!(land.deposits, all);
        }
        // Begun before both keyed rules, it gains both.
        let (mut land, mut ids) = begun(&with(&[rule(3, false)]));
        land.deposit_rules = 0;
        land.place_new_deposits(&map(), &new, 7, &mut ids);
        let gained: Vec<_> = land
            .deposits
            .iter()
            .copied()
            .filter(|d| d.id.get() >= deposits::KEYED_ID_BASE)
            .collect();
        assert_eq!(gained, [keyed(1), keyed(2)].concat());
    }

    #[test]
    fn a_rule_with_keyed_ids_moves_no_other_id() {
        // M10a slice DS: clay placed alone and clay placed with a keyed rule after it take the
        // same ids, and the keyed rule takes none of the world's.
        let placed = |rules: Vec<deposits::DepositRule>| {
            let mut p = params();
            p.deposits = rules;
            let mut land = create(&p, 1, 400);
            let mut ids = civ_core::IdAllocator::new();
            land.place_deposits(&map(), &p, 7, &mut ids);
            (land.deposits, ids.peek_next())
        };
        let (alone, next_alone) = placed(vec![rule(3, false)]);
        let (both, next_both) = placed(vec![rule(3, false), rule(4, true)]);
        assert!(!alone.is_empty());
        assert_eq!(
            next_alone, next_both,
            "the keyed rule took none of the world's ids"
        );
        assert_eq!(&both[..alone.len()], &alone[..]);
        let keyed = &both[alone.len()..];
        assert!(!keyed.is_empty());
        for (n, d) in keyed.iter().enumerate() {
            assert_eq!(d.id, deposits::keyed_id(1, n));
            assert!(d.id.get() >= deposits::KEYED_ID_BASE && d.id.get() < 1 << 53);
        }
    }

    #[test]
    fn observer_flow_joins_tributaries_without_counting_natural_flow_twice() {
        let p = params();
        let mut map = map();
        // Intentionally place the downstream reach first; routing must follow the graph.
        map.reaches = [(None, 30.0), (Some(0), 10.0), (Some(0), 20.0)]
            .into_iter()
            .enumerate()
            .map(|(i, (downstream, q))| civ_world::RiverReach {
                id: i as u32,
                cells: vec![0],
                downstream,
                terminus: civ_world::Terminus::Outlet,
                order: 1,
                discharge_m3s: q,
                width_m: 3.0,
                drainage_area_km2: 10.0,
            })
            .collect();
        let mut land = create(&p, 1, 400);
        let natural = land.river_flows(&map, &p, 400);
        for (reach, extra) in [(1, 100.0), (2, 50.0)] {
            land.river_forcings.push(RiverForcing {
                reach,
                discharge_m3s: natural[reach as usize] + extra,
                until_day: 403,
                influence: reach,
            });
        }
        let raised = land.river_flows(&map, &p, 401);
        assert!((raised[0] - natural[0] - 150.0).abs() < 0.001);
        assert!((raised[1] - natural[1] - 100.0).abs() < 0.001);
        assert!((raised[2] - natural[2] - 50.0).abs() < 0.001);
        assert_eq!(land.river_flows(&map, &p, 403), natural);
        land.river_forcings.push(RiverForcing {
            reach: 0,
            discharge_m3s: raised[0] - 10.0,
            until_day: 403,
            influence: 3,
        });
        // An existing upstream rise already exceeds the requested downstream minimum.
        assert_eq!(land.river_flows(&map, &p, 401), raised);
    }

    #[test]
    fn expected_yields_pool_the_block_and_never_promise_more_than_is_there() {
        let p = params();
        let land = create(&p, 1, 400);
        // Fish live in the west patches' river water only; a block of range 1 covers the whole
        // 2 x 2 grid, so every patch's block holds the same fish.
        let stock: f64 = (0..4).map(|q| land.equilibrium(&p, 2, q, 400)).sum();
        assert!(stock > 0.0);
        let long = land.typical_yields(&p, 2, 100.0, 400);
        for y in &long {
            assert!(
                (f64::from(*y) - stock).abs() < 1e-3 * stock,
                "{y} vs {stock}"
            );
        }
        // A short trip takes at the full rate of the pooled density.
        let half: f64 = (0..4)
            .map(|q| land.patches.resource_ha(&p.resources[2], q))
            .sum::<f64>()
            * p.resources[2].half_rate_stock_per_ha;
        let rate = p.resources[2].max_rate_per_hour * stock / (stock + half);
        let short = land.typical_yields(&p, 2, 0.01, 400);
        assert!((f64::from(short[0]) - rate * 0.01).abs() < 1e-3 * rate * 0.01);
    }

    /// M11d, thirteenth part: a block whose ore lies in one patch is expected to give what working
    /// that patch gives, as the harvest works the richest patch at its own density. Pooling the ore
    /// over the block's bare ground too promised a third of it in the M11 demo, so a rich patch 45
    /// minutes out lost to a block 75 minutes out holding more ore, spread thinner.
    #[test]
    fn expected_yields_are_what_the_harvest_takes_from_one_rich_patch_among_bare_ones() {
        let mut p = params();
        p.resources.push(ResourceParams {
            id: "ore".into(),
            name: "Ore".into(),
            good: 3,
            unit_kg: 1.0,
            discrete: false,
            in_water: false,
            range_patches: 1,
            // Only on the flat north-east patch.
            growth: Growth::Deposit {
                stock_per_ha: vec![0.0, 3000.0, 0.0],
            },
            max_rate_per_hour: 6.0,
            half_rate_stock_per_ha: 3000.0,
            reaped: false,
        });
        let r = p.resources.len() - 1;
        let mut land = create(&p, 1, 400);
        let stock: Vec<f64> = (0..4).map(|q| land.equilibrium(&p, r, q, 400)).collect();
        assert_eq!(stock.iter().filter(|&&s| s > 0.0).count(), 1, "{stock:?}");
        for (q, s) in stock.iter().enumerate() {
            land.stocks[r][q] = *s as f32;
        }
        let hours = 3.0;
        let expected = land.typical_yields(&p, r, hours, 400);
        let taken = land.gather_around(&p, r, 0, hours, 1.0);
        assert!(taken > 0.0);
        for y in &expected {
            assert!(
                (f64::from(*y) - taken).abs() < 1e-3 * taken,
                "expected {y} against {taken} taken"
            );
        }
        // The block's ore over the block's land, as before: well under what is taken.
        let (s, a): (f64, f64) = (
            stock.iter().sum(),
            (0..4)
                .map(|q| land.patches.resource_ha(&p.resources[r], q))
                .sum(),
        );
        let pooled = 6.0 * s / (s + 3000.0 * a) * hours;
        assert!(taken > 1.5 * pooled, "{taken} against {pooled} pooled");
    }

    /// M11d, thirteenth part: on every patch, for every resource, what is expected of land not yet
    /// worked is what the harvest would take there at equilibrium, its stocks uneven or not.
    #[test]
    fn expected_yields_are_what_the_harvest_takes_on_every_patch() {
        // Plants grow ten times as fast on the flat patches as on the slope: an uneven block.
        let p = params();
        let mut land = create(&p, 1, 400);
        for r in 0..p.resources.len() {
            for q in 0..land.patches.len() {
                land.stocks[r][q] = land.equilibrium(&p, r, q, 400) as f32;
            }
        }
        for r in 0..p.resources.len() {
            for hours in [0.5, 3.0, 40.0] {
                let expected = land.typical_yields(&p, r, hours, 400);
                for (q, y) in expected.iter().enumerate() {
                    let taken = land.clone().gather_around(&p, r, q, hours, 1.0);
                    assert!(
                        (f64::from(*y) - taken).abs() <= 1e-4 * taken.max(1.0),
                        "resource {r}, patch {q}, {hours} h: expected {y} against {taken} taken"
                    );
                }
            }
        }
    }

    /// Kept expected yields are those worked out afresh, bit for bit, day after day and resource
    /// after resource: kept where nothing they are worked out from has changed, worked out again
    /// where it has (poorer patches).
    #[test]
    fn kept_expected_yields_are_those_worked_out_afresh() {
        let p = params();
        let mut land = create(&p, 1, 400);
        let mut kept = KeptYields::default();
        for day in [400, 400, 401, 450, 600] {
            for r in 0..p.resources.len() {
                for hours in [0.5, 3.0] {
                    let afresh = land.typical_yields(&p, r, hours, day);
                    let again = land.typical_yields_kept(&p, r, hours, day, &mut kept);
                    assert_eq!(again, &afresh[..], "resource {r}, day {day}, {hours} h");
                }
            }
        }
        let r = 0;
        let before = land
            .typical_yields_kept(&p, r, 3.0, 600, &mut kept)
            .to_vec();
        for rich in &mut land.patches.richness {
            *rich *= 0.001;
        }
        let afresh = land.typical_yields(&p, r, 3.0, 600);
        assert_ne!(afresh, before);
        assert_eq!(
            land.typical_yields_kept(&p, r, 3.0, 600, &mut kept),
            &afresh[..]
        );
    }

    /// ADR-0043 §1: what is left of a place is seen without taking it, as the harvest would then
    /// take it, and a stock laid down once never renews, so what was seen of it never fades.
    #[test]
    fn what_is_left_is_seen_without_taking_it() {
        let mut p = params();
        p.resources.push(ResourceParams {
            id: "ore".into(),
            name: "Ore".into(),
            good: 3,
            unit_kg: 1.0,
            discrete: false,
            in_water: false,
            range_patches: 1,
            // Only on the flat north-east patch.
            growth: Growth::Deposit {
                stock_per_ha: vec![0.0, 3000.0, 0.0],
            },
            max_rate_per_hour: 6.0,
            half_rate_stock_per_ha: 3000.0,
            reaped: false,
        });
        let r = p.resources.len() - 1;
        let mut land = create(&p, 1, 400);
        for q in 0..4 {
            land.stocks[r][q] = land.equilibrium(&p, r, q, 400) as f32;
        }
        let hours = 3.0;
        let taken = land.gather_around(&p, r, 0, hours, 1.0);
        assert!(taken > 0.0);
        let stocks = land.stocks[r].clone();
        let left = land.yield_around(&p, r, 0, hours, 0.5);
        assert_eq!(land.stocks[r], stocks, "nothing taken");
        let again = land.gather_around(&p, r, 0, hours, 0.5);
        assert!(left > 0.0 && left < taken, "{left} left after {taken}");
        assert!(
            (left - again).abs() < 1e-3 * again,
            "{left} against {again}"
        );
        assert!(!p.resources[r].renews() && p.resources[0].renews());
        assert_eq!(p.resources[r].memory_days(), f64::INFINITY);
        assert_eq!(p.resources[0].memory_days(), p.resources[0].renewal_days());
    }

    #[test]
    fn resources_renew_on_their_own_clocks() {
        let p = params();
        assert!(
            (p.resources[0].renewal_days() - 20.0).abs() < 1e-9,
            "1 / loss"
        );
        let deer = p.resources[1].renewal_days();
        assert!((deer - 365.0 / 0.3).abs() < 1e-9, "1 / growth: {deer}");
    }

    #[test]
    fn patches_are_classified_by_the_first_matching_rule() {
        let land = create(&params(), 1, 400);
        assert_eq!((land.patches.cols, land.patches.rows), (2, 2));
        // West patches are half river: water. The north-east is flat and low: arable "flat".
        // The south-east is steep: "rest".
        assert_eq!(land.patches.class, vec![0, 1, 0, 2]);
    }

    #[test]
    fn stocks_settle_at_production_over_loss() {
        let p = params();
        let mut land = create(&p, 1, 400);
        land.advance_to_day(&p, &map(), 2000);
        let area = land.patches.area_ha();
        let daily = 36_500.0 * area / 365.0;
        let eq = daily / 0.05;
        assert!((f64::from(land.stocks[0][1]) - eq).abs() < 1e-3 * eq);
        assert_eq!(land.stocks[0][0], 0.0, "water grows no plants");
    }

    #[test]
    fn a_new_world_has_a_water_table_under_its_ground_and_rivers_that_run() {
        let p = params();
        let land = create(&p, 9, 400);
        assert!(land.climatology.surplus_mm_per_day > 0.0);
        let aq = &land.water.aquifer;
        assert_eq!(land.water.heads.len(), land.patches.len());
        for (i, h) in land.water.heads.iter().enumerate() {
            assert!(h.is_finite());
            if let Some((_, z)) = aq.seep[i] {
                assert!(
                    *h <= f64::from(z) + 1e-9,
                    "patch {i}'s head {h} above its ground {z}"
                );
            }
        }
        // The two western patches hold the river; the eastern ones drain to them.
        assert!(aq.stage[0].is_some() && aq.stage[1].is_none());
        let f = land.flow_factor(&p);
        assert!(f.is_finite() && f > 0.0, "{f}");
        assert!(land.problems(&map(), p.habitats.len(), 1).is_empty());
    }

    #[test]
    fn splitting_an_advance_changes_nothing() {
        let p = params();
        let mut a = create(&p, 9, 400);
        let mut b = a.clone();
        a.advance_to_day(&p, &map(), 900);
        for d in (401..=900).step_by(37) {
            b.advance_to_day(&p, &map(), d);
        }
        b.advance_to_day(&p, &map(), 900);
        assert_eq!(a, b);
    }

    #[test]
    fn gathering_slows_as_a_patch_empties_and_never_overdraws() {
        let p = params();
        let mut land = create(&p, 1, 400);
        let before = f64::from(land.stocks[0][1]);
        let first = land.gather(&p, 0, 1, 1.0, 1.0);
        let second = land.gather(&p, 0, 1, 1.0, 1.0);
        assert!(first > 0.0 && second < first);
        let after = f64::from(land.stocks[0][1]);
        assert!((before - first - second - after).abs() < 1e-2);
        let all = land.gather(&p, 0, 1, 10_000.0, 1.0);
        assert!(all <= after + 1e-3);
        assert!(land.stocks[0][1] >= 0.0);
    }

    #[test]
    fn gathering_around_works_the_richest_neighbour() {
        let p = params();
        let mut land = create(&p, 1, 400);
        assert_eq!(
            land.block(0, 1).count(),
            4,
            "a corner patch has three neighbours"
        );
        let before: f32 = land.stocks[0].iter().sum();
        let got = land.gather_around(&p, 0, 0, 2.0, 1.0);
        let after: f32 = land.stocks[0].iter().sum();
        assert!(
            got > 0.0,
            "the water patch borrows from its land neighbours"
        );
        assert!((f64::from(before - after) - got).abs() < 1e-2);
    }

    #[test]
    fn animals_approach_their_capacity_and_fish_live_only_in_water() {
        let p = params();
        let mut land = create(&p, 1, 400);
        let deer = 1;
        let k = land.capacity(&p, deer, 1);
        assert!(k > 0.0);
        assert!(
            (f64::from(land.stocks[deer][1]) - k).abs() < 1e-3 * k,
            "starts at capacity"
        );
        // Thinned to a tenth, the herd grows back logistically: slowly at first, never past K.
        land.stocks[deer][1] = (k / 10.0) as f32;
        let mut last = k / 10.0;
        for year in 1..=20 {
            land.advance_to_day(&p, &map(), 400 + year * 365);
            let now = f64::from(land.stocks[deer][1]);
            assert!(
                now >= last * 0.98 && now <= k * 1.0001,
                "year {year}: {now} of {k}"
            );
            last = now;
        }
        assert!(last > 0.9 * k, "recovered: {last} of {k}");
        // Fish live in the river patches only.
        let fish = 2;
        assert!(land.stocks[fish][0] > 0.0 && land.stocks[fish][2] > 0.0);
        assert_eq!(land.stocks[fish][1], 0.0);
        assert_eq!(land.stocks[fish][3], 0.0);
    }

    #[test]
    fn spreading_moves_animals_toward_capacity_and_keeps_the_total() {
        let p = params();
        let mut land = create(&p, 1, 400);
        let deer = 1;
        land.stocks[deer] = vec![0.0, 4.0, 0.0, 0.0];
        let total: f32 = land.stocks[deer].iter().sum();
        land.spread(&p, deer, 0.25);
        let after: f32 = land.stocks[deer].iter().sum();
        assert!((total - after).abs() < 1e-4);
        assert!(land.stocks[deer][1] < 4.0 && land.stocks[deer][3] > 0.0);
        // Only patches that can hold deer receive any: not the river patches.
        assert_eq!(land.stocks[deer][0], 0.0);
        assert_eq!(land.stocks[deer][2], 0.0);
        // Equally full patches exchange nothing.
        let k1 = land.capacity(&p, deer, 1) as f32;
        let k3 = land.capacity(&p, deer, 3) as f32;
        land.stocks[deer] = vec![0.0, k1 / 2.0, 0.0, k3 / 2.0];
        land.spread(&p, deer, 0.25);
        assert!((land.stocks[deer][1] - k1 / 2.0).abs() < 1e-4);
    }

    #[test]
    fn hunting_takes_whole_animals_and_never_more_than_are_there() {
        let p = params();
        let mut land = create(&p, 1, 400);
        let deer = 1;
        let mut whole = 0;
        for i in 0..200 {
            let u = (f64::from(i) + 0.5) / 200.0;
            let before: f32 = land.stocks[deer].iter().sum();
            let got = land.harvest(&p, deer, 1, 3.0, 1.0, u);
            let after: f32 = land.stocks[deer].iter().sum();
            assert!((f64::from(before - after) - got).abs() < 1e-3);
            if got.fract() == 0.0 {
                whole += 1;
            }
            assert!(after >= 0.0);
        }
        assert!(
            whole > 150,
            "harvests are whole animals until the land runs short"
        );
        let total: f32 = land.stocks[deer].iter().sum();
        assert!(total < 1.0, "200 hunts emptied the block: {total} left");
        assert_eq!(poisson_quantile(0.0, 0.99), 0);
        assert_eq!(poisson_quantile(2.0, 0.0), 0);
        assert!(poisson_quantile(2.0, 0.999) >= 6);
    }

    #[test]
    fn splitting_an_advance_across_month_starts_changes_nothing_for_animals() {
        let p = params();
        let mut a = create(&p, 3, 400);
        a.stocks[1] = vec![0.0, 1.0, 0.0, 9.0];
        let mut b = a.clone();
        a.advance_to_day(&p, &map(), 1000);
        for d in (401..=1000).step_by(13) {
            b.advance_to_day(&p, &map(), d);
        }
        b.advance_to_day(&p, &map(), 1000);
        assert_eq!(a, b);
    }

    #[test]
    fn a_growing_field_keeps_its_water_and_its_harvest_answers_it() {
        let p = params();
        let mut land = create(&p, 5, 400);
        // A field on the flat north-east patch, sown on day 460 (5 April of the second year).
        let mut f = fields::tests::field();
        f.rect = RectCm {
            x: 4000,
            y: 0,
            w: 2400,
            h: 2400,
        };
        f.stage = FieldStage::Sown;
        f.sown_day = 460;
        land.fields.push(f);
        land.advance_to_day(&p, &map(), 459);
        assert_eq!(land.fields[0].need_mm, 0.0, "nothing before it is sown");
        land.advance_to_day(&p, &map(), 460);
        let first = &land.fields[0];
        assert!(first.need_mm > 0.0 && first.got_mm > 0.0);
        land.advance_to_day(&p, &map(), 460 + 119);
        let ripe = land.fields[0].clone();
        assert!(
            (150.0..700.0).contains(&ripe.need_mm),
            "a season's need: {} mm",
            ripe.need_mm
        );
        assert!(ripe.got_mm <= ripe.need_mm && ripe.got_mm > 0.3 * ripe.need_mm);
        // Once ripe it uses no more water.
        land.advance_to_day(&p, &map(), 460 + 140);
        assert_eq!(land.fields[0].need_mm, ripe.need_mm);
        let factor = land.water_factor(&ripe);
        let raw =
            land.climatology.crops[0].raw_factor(f64::from(ripe.need_mm), f64::from(ripe.got_mm));
        assert!((factor - raw / land.climatology.crop_mean[0]).abs() < 1e-12);
        // The same days give the same weather and the same water.
        let mut again = create(&p, 5, 400);
        again.fields.push(land.fields[0].clone());
        again.fields[0].need_mm = 0.0;
        again.advance_to_day(&p, &map(), 460 + 140);
        assert_eq!(again.weather, land.weather);
        assert_eq!(again.fields[0].got_mm, land.fields[0].got_mm);
    }

    #[test]
    fn wild_plants_that_follow_the_soil_water_grow_with_it() {
        let mut p = params();
        let land = create(&p, 5, 400);
        // The test plants ignore the weather.
        assert_eq!(land.water_effect(&p, 0, 6), 1.0);
        if let Growth::Plant { follows_water, .. } = &mut p.resources[0].growth {
            *follows_water = true;
        }
        let mut dry = land.clone();
        dry.weather.cover_ease = 0.2;
        let mut wet = land.clone();
        wet.weather.cover_ease = 1.0;
        let (d, w) = (dry.water_effect(&p, 0, 6), wet.water_effect(&p, 0, 6));
        assert!(d < 1.0 && w > d, "a dry July {d:.2}, a wet one {w:.2}");
        assert!((w - 1.0 / land.climatology.cover_mean[6]).abs() < 1e-12);
        // Animals never follow it.
        assert_eq!(dry.water_effect(&p, 1, 6), 1.0);
    }

    #[test]
    fn what_stands_lags_what_grows_by_how_long_it_lasts() {
        // Reeds: they grow from late spring to early autumn and last most of a year.
        let reeds = [0.0, 0.0, 0.0, 0.5, 1.5, 2.5, 2.5, 2.5, 1.5, 0.5, 0.5, 0.0];
        let (slow, fast) = (0.004, 0.03);
        // An even season stands evenly.
        for day in [0, 59, 200] {
            assert!((standing_weight(&[1.0; 12], slow, day) - 1.0).abs() < 1e-9);
        }
        // Over a year what stands averages what grows.
        let mean: f64 = (0..365)
            .map(|d| standing_weight(&reeds, slow, d))
            .sum::<f64>()
            / 365.0;
        assert!((mean - 1.0).abs() < 0.01, "{mean}");
        // It is the yearly cycle of the daily step: one day on, it is what was kept plus what grew.
        let keep = (-slow).exp();
        for day in [10, 100, 250] {
            let next = standing_weight(&reeds, slow, day) * keep
                + season_weight(&reeds, day + 1) * (1.0 - keep);
            assert!((standing_weight(&reeds, slow, day + 1) - next).abs() < 1e-9);
        }
        // On 1 March nothing grows, yet last summer's reeds still stand; something that rots in
        // weeks has all but gone.
        assert_eq!(season_weight(&reeds, 59), 0.0);
        assert!(standing_weight(&reeds, slow, 59) > 0.4);
        assert!(standing_weight(&reeds, fast, 59) < 0.1);
    }

    #[test]
    fn season_weights_interpolate_smoothly_across_the_year_end() {
        let mut season = [1.0; 12];
        season[0] = 0.0;
        season[11] = 2.0;
        // Mid-January is the January value; the new year falls between December and January.
        assert!((season_weight(&season, 15) - 0.0).abs() < 0.05);
        let new_year = season_weight(&season, 0);
        assert!(new_year > 0.5 && new_year < 1.5);
        let w: Vec<f64> = (0..365).map(|d| season_weight(&season, d)).collect();
        assert!(w.windows(2).all(|p| (p[1] - p[0]).abs() < 0.1));
    }
}
