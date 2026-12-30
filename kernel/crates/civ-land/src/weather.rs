//! Weather (ADR-0012 §1): one daily series per world, the same at every speed.
//!
//! - **Rain**: whether a day is wet follows a two-state Markov chain with persistence, by month;
//!   a wet day's amount is the threshold plus a gamma draw, scaled so that each month's mean is
//!   its share of the landscape's annual total (research 03-03 §1.3, §2.2). Months vary: their
//!   totals are expectations, never quotas.
//! - **Temperature**: the day's mean is its date's normal plus an AR(1) anomaly. In summer a wet
//!   day is cooler than a dry one, and every wet day's range is narrower, with each month's mean
//!   kept (03-03 §1.4: temperature conditioned on rain).
//! - **The slow anomaly**: a monthly AR(1) that makes rain heavier and more frequent and summers
//!   cooler, carrying droughts and wet spells across seasons without drifting the mean (§1.6).
//! - **Height**: temperature falls with height (6.5 °C a km, §2.1). Snow falls when a day is near
//!   freezing, and lies and melts by degree-days in bands of 100 m.
//! - **Soil water**: a bucket under the wild cover (the reference) and one under each growing
//!   crop, drawn down by evapotranspiration from temperature (Hargreaves, FAO-56) and refilled by
//!   rain and melt; what the soil cannot hold drains away (§1.6's minimal balance).
//! - **Wind** (M6b slice BC; ADR-0022 §2): the day's mean wind is a vector, its components along
//!   and across the landscape's prevailing direction each an AR(1) anomaly about their means
//!   (03-03 §1.4: vector components, with a separate gust). On the month's storm day the wind is
//!   the storm's when its gusts are stronger, from a direction of its own.
//! - **Dryness**: how much water exposed fuel such as thatch holds, as a share of its dry mass,
//!   drifts toward an equilibrium that falls as days warm and rises at once with rain or snow
//!   (12-03 §1.5: fuel moisture responds to recent weather rather than flipping between wet and
//!   dry). Its figures are design priors.
//!
//! Each day is drawn from `[seed, weather, landscape, day]`: both landscapes of a seed have their
//! own history, and nothing but the day and yesterday's state decides it, so a day lived by the
//! minute and a day lived at once see the same weather (ADR-0011 §3). People see weather as it
//! happens, never future draws (03-03 §5.2).
//!
//! [`Climatology`] holds what many years of the same generator say about a landscape: the
//! long-run means the harvest and wild-plant factors are divided by, so an average year gives the
//! content's yields and the weather's variance is not counted twice (08-02 §7.3). It is computed
//! when a world is made or loaded, never saved.

use civ_core::Rng64;
use civ_core::time::{DAYS_PER_YEAR, MONTH_LENGTHS, MONTH_STARTS};

use crate::fields::CropParams;
use crate::{day_of_year, season_weight};

/// Purpose tag for a world's daily weather.
const PURPOSE_WEATHER: u64 = 0x7765_6174_6865_7231; // "weather1"
/// Purpose tag for the years a [`Climatology`] is drawn from.
const PURPOSE_CLIMATOLOGY: u64 = 0x636c_696d_6174_6f6c; // "climatol"
/// Purpose tag for the state a world's weather starts from.
const PURPOSE_START: u64 = 0x7773_7461_7274_3031; // "wstart01"
/// Purpose tag for a world's storms.
const PURPOSE_STORM: u64 = 0x7374_6f72_6d73_3031; // "storms01"
/// Purpose tag for a world's daily wind (M6b slice BC): its own key, so that every rain,
/// temperature and storm draw stays as it was (ADR-0022 §2).
const PURPOSE_WIND: u64 = 0x7769_6e64_6461_7931; // "winddy1"
/// Purpose tag for the direction a month's storm blows from.
const PURPOSE_STORM_WIND: u64 = 0x7374_6f72_6d77_6431; // "stormwd1"
/// The density of air, kg/m³: a storm's gust from the load it puts on a roof, `q = ρv²/2`
/// (research 03-07 §2.2 C).
pub const AIR_DENSITY: f64 = 1.225;
/// The day's mean temperature, °C, at which fuel dries to the warm end of
/// [`WeatherParams::fuel_dry_moisture`]; at 0 °C it dries to the cold end.
pub const FUEL_WARM_C: f64 = 25.0;

/// Height of a snow band, metres.
pub const SNOW_BAND_M: f64 = 100.0;
/// Snow lying, mm of water, from which the ground counts as snow-covered (about 5 cm of new snow;
/// a tuning value).
pub const SNOW_COVER_MM: f64 = 5.0;
/// Days over which the wild cover's ease of drawing water is smoothed: about a month (a tuning
/// value; ADR-0012 §5 has wild plants follow the month's soil water).
pub const EASE_DAYS: f64 = 30.0;
/// Years of weather a [`Climatology`] is drawn from, after one year to settle.
pub const CLIMATOLOGY_YEARS: usize = 300;
/// The recurrence of a river's bankfull flow, years: the median of forty gauged sites (research
/// 03-02 §2.1, "1.01–9.7; median 1.4"), taken for every reach.
pub const BANKFULL_RECURRENCE_YEARS: f64 = 1.4;
/// Whole years of the landscape's surplus kept day by day, to say how low its rivers fall
/// ([`crate::Water::low_flow_share`]; slice B29). NUDGE: ten, about what people remember of a
/// stream; no report gives it.
pub const LOW_FLOW_YEARS: usize = 10;

/// The months' names, January first, for the kernel's words.
pub const MONTH_NAMES: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// What stands out in the weather on the valley floor, for the chronicle (tuning values; the
/// shares are of 500 years of the valley). A month with this many times its usual rain and snow
/// or more is wet: 3 % of months.
pub const WET_MONTH: f64 = 2.0;
/// A month with this share of its usual rain and snow or less is dry: 2 % of months.
pub const DRY_MONTH: f64 = 0.25;
/// A month whose mean is this far below its normal or more is cold, and this far above it warm,
/// °C: 2 % and 3 % of months.
pub const ODD_MONTH_C: f64 = 3.0;
/// A calendar year with this many times its usual rain and snow or more is wet: 10 % of years.
pub const WET_YEAR: f64 = 1.3;
/// A year with this share of its usual or less is dry: 6 % of years.
pub const DRY_YEAR: f64 = 0.7;
/// A winter, October to April, with snow lying on this many times the days a winter usually has
/// or more is long: 10 % of winters.
pub const LONG_WINTER: f64 = 1.75;
/// A winter with this share of those days or fewer is mild: 4 % of winters.
pub const MILD_WINTER: f64 = 0.25;
/// A long or mild winter's days of snow lying also differ from the usual by this many days or
/// more, so a landscape where snow seldom lies has no mild winters, nor long ones of a few days.
pub const WINTER_DAYS_APART: f64 = 10.0;
/// The months of a winter, October first.
const WINTER_MONTHS: [usize; 7] = [9, 10, 11, 0, 1, 2, 3];

/// What stood out in a [`WeatherNote`], as flags: the number of a weather entry in the
/// chronicle. Append only.
pub mod stood_out {
    /// Rain and snow well above the usual.
    pub const WET: u32 = 1;
    /// Rain and snow well below the usual.
    pub const DRY: u32 = 2;
    /// A month's mean well below its normal.
    pub const COLD: u32 = 4;
    /// A month's mean well above its normal.
    pub const WARM: u32 = 8;
    /// The note is of a calendar year, not a month.
    pub const YEAR: u32 = 16;
    /// A winter with snow lying on many more days than usual.
    pub const LONG_WINTER: u32 = 32;
    /// A winter with snow lying on many fewer days than usual.
    pub const MILD_WINTER: u32 = 64;
}

/// What stood out in a month, a winter or a year of weather on the valley floor against what it
/// usually brings (ADR-0012), for the chronicle.
#[derive(Clone, Debug, PartialEq)]
pub struct WeatherNote {
    /// What stood out: [`stood_out`] flags.
    pub flags: u32,
    /// In the kernel's words: "October was wet and cold on the valley floor: 168 mm fell, 2.1
    /// times what October usually brings; a mean of 3.5 °C, 6.0 °C below its usual."
    pub words: String,
}

/// How a landscape's weather is drawn: the land profile's `[weather]`. Monthly values are for
/// January first; temperatures are interpolated between mid-month values.
#[derive(Clone, Debug, PartialEq)]
pub struct WeatherParams {
    /// Share of days with at least `wet_day_mm` of rain or snow water, by month.
    pub wet_days: [f64; 12],
    /// Share of the year's precipitation that falls in each month (they sum to 1).
    pub rain_share: [f64; 12],
    /// Persistence of wet and dry days: rain after a wet day is likelier than after a dry one
    /// by this much (`p11 − p01`).
    pub persistence: f64,
    /// Shape of the gamma distribution of a wet day's amount above the threshold.
    pub gamma_shape: f64,
    /// The least precipitation that makes a day wet, mm.
    pub wet_day_mm: f64,
    /// Mean daily temperature by month at `normals_at_m`, °C.
    pub mean_c: [f64; 12],
    /// Standard deviation of the day's mean about its normal, by month, °C.
    pub day_sd_c: [f64; 12],
    /// Lag-one autocorrelation of the day's temperature anomaly.
    pub day_persistence: f64,
    /// Mean difference between the day's highest and lowest temperature, by month, °C.
    pub day_range_c: [f64; 12],
    /// A wet day's range as a share of the month's mean range; dry days get the rest.
    pub wet_day_range: f64,
    /// How much cooler a wet day is than a dry one, by month, °C.
    pub wet_day_cooling_c: [f64; 12],
    /// The height the temperatures are for, metres.
    pub normals_at_m: f64,
    /// Fall of temperature with height, °C per km.
    pub lapse_c_per_km: f64,
    /// Persistence of the slow anomaly, months.
    pub slow_months: f64,
    /// The slow anomaly's effect on a wet day's amount: `exp(σs − σ²/2)`, of mean 1.
    pub slow_amount: f64,
    /// The slow anomaly's effect on the share of wet days: `q × (1 + this × s)`.
    pub slow_wet_days: f64,
    /// The slow anomaly's effect on temperature, by month, °C per unit.
    pub slow_warmth_c: [f64; 12],
    /// Precipitation falls as snow when the day's mean is below this, °C.
    pub snow_below_c: f64,
    /// Snow melted per degree of the day's mean above freezing, mm of water per °C.
    pub melt_mm_per_c: f64,
    /// Water the soil holds for roots between field capacity and wilting, mm.
    pub soil_water_mm: f64,
    /// The share of that water plants draw without stress (FAO-56's `p`).
    pub easy_water_share: f64,
    /// The wild cover's water use as a multiple of the reference evapotranspiration.
    pub cover_kc: f64,
    /// Rain or snow in a day, mm of water, that makes the ground too wet to work that day.
    pub wet_ground_mm: f64,
    /// The ground is frozen, and cannot be dug or sown, when the day's mean is below this, °C.
    pub frozen_below_c: f64,
    /// The median load the month's storm puts on a roof, pascals on its plan (ADR-0012 §5).
    pub storm_median_pa: f64,
    /// The spread of the natural logarithm of that load.
    pub storm_spread: f64,
    /// The share of the snow lying on the ground that a roof keeps when pitched at
    /// `roof_snow_full_deg` or less (ADR-0012 §5).
    pub roof_snow_share: f64,
    /// The pitch up to which a roof keeps `roof_snow_share` of the snow, degrees.
    pub roof_snow_full_deg: f64,
    /// The pitch from which a roof keeps no snow, degrees: between the two, the share falls
    /// in proportion.
    pub roof_snow_shed_deg: f64,
    /// The direction the prevailing wind blows from, degrees clockwise from north (M6b slice BC;
    /// ADR-0022 §2).
    pub wind_from_deg: f64,
    /// The mean of the day's wind along the prevailing direction, m/s.
    pub wind_mean_ms: f64,
    /// The spread of each of the day's wind components about its mean, m/s.
    pub wind_sd_ms: f64,
    /// Lag-one autocorrelation of the day's wind components.
    pub wind_persistence: f64,
    /// A day's strongest gust as a multiple of its mean wind.
    pub gust_factor: f64,
    /// The spread of the direction a month's storm blows from about the prevailing one, degrees.
    pub storm_veer_deg: f64,
    /// The water exposed fuel (thatch, dry wood) settles at on dry days, as a share of its dry
    /// mass: at a day's mean of 0 °C and of [`FUEL_WARM_C`], linear between and kept within.
    pub fuel_dry_moisture: [f64; 2],
    /// Days over which fuel's water drifts most of the way to where a dry day settles it.
    pub fuel_days: f64,
    /// Water a millimetre of rain or snow adds to exposed fuel, as a share of its dry mass.
    pub fuel_wetting_per_mm: f64,
    /// The most water exposed fuel holds, as a share of its dry mass.
    pub fuel_wet_moisture: f64,
}

impl WeatherParams {
    /// The share of the snow lying on the ground that a roof pitched `pitch_deg` keeps.
    pub fn roof_snow_share_at(&self, pitch_deg: f64) -> f64 {
        let (full, shed) = (self.roof_snow_full_deg, self.roof_snow_shed_deg);
        let kept = if pitch_deg <= full {
            1.0
        } else if pitch_deg >= shed {
            0.0
        } else {
            (shed - pitch_deg) / (shed - full)
        };
        self.roof_snow_share.max(0.0) * kept
    }
}

/// Why field work cannot be done somewhere today (ADR-0012 §5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unworkable {
    /// Rain or snow enough to make the ground too wet to work.
    Wet,
    /// Snow lying.
    Snow,
    /// The ground frozen.
    Frozen,
}

/// One day's weather at the height the normals are for.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WeatherDay {
    /// Its day index.
    pub day: i64,
    /// Whether it is a wet day (the chain's state).
    pub wet: bool,
    /// Rain and snow, mm of water.
    pub precip_mm: f32,
    /// Mean temperature, °C.
    pub mean_c: f32,
    /// Lowest temperature, °C.
    pub min_c: f32,
    /// Highest temperature, °C.
    pub max_c: f32,
    /// The day's mean wind, m/s (M6b slice BC; ADR-0022 §2).
    pub wind_ms: f32,
    /// The direction it blows from, degrees clockwise from north (the map's top), 0 to 360.
    pub wind_from_deg: f32,
    /// Its strongest gust, m/s.
    pub gust_ms: f32,
    /// The water exposed fuel holds today, as a share of its dry mass: the drier, the readier
    /// thatch is to catch.
    pub fuel_moisture: f32,
}

impl WeatherDay {
    /// Where the day's wind blows to, as a unit vector in metres east and south (the map's x and
    /// y): opposite the direction it blows from.
    pub fn wind_toward(&self) -> (f64, f64) {
        let from = f64::from(self.wind_from_deg).to_radians();
        (-from.sin(), from.cos())
    }
}

/// One month's weather at the height the normals are for, as it was.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MonthRecord {
    /// Its year (the first year of a world is 1).
    pub year: i64,
    /// Its month, 0 for January.
    pub month: u8,
    /// Days recorded so far.
    pub days: u8,
    /// Rain and snow, mm of water.
    pub precip_mm: f32,
    /// Wet days.
    pub wet_days: u8,
    /// The days' mean temperatures summed, °C.
    pub temp_sum_c: f32,
    /// The lowest temperature, °C.
    pub min_c: f32,
    /// The highest temperature, °C.
    pub max_c: f32,
    /// Days whose lowest temperature was below freezing.
    pub frost_days: u8,
    /// Days that ended with snow lying.
    pub snow_days: u8,
    /// The reference soil's water as a share of what it holds, summed over the days.
    pub soil_sum: f32,
    /// Whether the observer's drought held its weather on any of its days (M6a slice BA, step
    /// five; ADR-0021 §8: the months it touches are marked, so statistics can leave them out).
    pub held: bool,
}

impl MonthRecord {
    /// Its mean temperature, °C.
    pub fn mean_c(&self) -> f64 {
        f64::from(self.temp_sum_c) / f64::from(self.days.max(1))
    }

    /// The reference soil's mean water, as a share of what it holds.
    pub fn soil(&self) -> f64 {
        f64::from(self.soil_sum) / f64::from(self.days.max(1))
    }
}

/// How a crop uses water: its coefficients by stage and its response (ADR-0012 §2).
#[derive(Clone, Debug, PartialEq)]
pub struct CropWater {
    /// Crop coefficients at the start, in mid-season and at ripeness.
    pub kc: [f64; 3],
    /// Days of its initial, development, mid-season and late stages.
    pub kc_days: [u16; 4],
    /// Yield lost per share of its water need unmet.
    pub ky: f64,
    /// Days from sowing to ripeness.
    pub grow_days: u16,
    /// The day of the year it is typically sown: a third of the way into its window.
    pub typical_sowing: i64,
    /// The first day of the year its ground can be prepared, and the last it can be sown.
    pub window: (i64, i64),
}

impl CropWater {
    /// How a crop of `crop`'s kind uses water.
    pub fn of(crop: &CropParams) -> CropWater {
        let window = i64::from(crop.sow_until_day) - i64::from(crop.sow_from_day);
        CropWater {
            kc: crop.kc,
            kc_days: crop.kc_days,
            ky: crop.ky,
            grow_days: crop.grow_days,
            typical_sowing: i64::from(crop.sow_from_day) + window.max(0) / 3,
            window: (
                i64::from(crop.prepare_from_day),
                i64::from(crop.sow_until_day),
            ),
        }
    }

    /// The crop coefficient on day `t` of its growth (0 is the day it was sown): flat through its
    /// initial stage, rising through development, flat in mid-season and falling to ripeness
    /// (FAO-56's curve).
    pub fn kc_on(&self, t: i64) -> f64 {
        let [ini, mid, end] = self.kc;
        let [a, b, c, d] = self.kc_days.map(i64::from);
        if t < a {
            ini
        } else if t < a + b {
            ini + (mid - ini) * (t - a) as f64 / b.max(1) as f64
        } else if t < a + b + c {
            mid
        } else {
            mid + (end - mid) * ((t - a - b - c) as f64 / d.max(1) as f64).min(1.0)
        }
    }

    /// The share of the yield a season's water allows, `1 − Ky (1 − got / needed)`, before it is
    /// divided by its long-run mean.
    pub fn raw_factor(&self, need_mm: f64, got_mm: f64) -> f64 {
        let ratio = if need_mm > 0.0 {
            (got_mm / need_mm).clamp(0.0, 1.0)
        } else {
            1.0
        };
        (1.0 - self.ky * (1.0 - ratio)).max(0.0)
    }
}

/// What a day's normals are, worked out once for each day of the year.
#[derive(Clone, Debug, PartialEq)]
struct DayNormals {
    mean_c: f64,
    sd_c: f64,
    range_c: f64,
    cooling_c: f64,
    slow_c: f64,
    /// Extraterrestrial radiation, MJ per m² per day.
    ra: f64,
}

/// What many years of a landscape's weather say about it, and the tables the generator draws
/// from. Derived when a world is made or loaded, never saved.
#[derive(Clone, Debug, PartialEq)]
pub struct Climatology {
    /// The key of a world's daily series: `[seed, weather, landscape]`.
    stream: u64,
    /// The landscape's mean annual precipitation, mm.
    pub annual_mm: f64,
    /// Normals by day of the year.
    days: Vec<DayNormals>,
    /// A wet day's mean amount by month at the normal share of wet days, mm.
    wet_day_mean_mm: [f64; 12],
    /// How each crop uses water, by index in the content's crops.
    pub crops: Vec<CropWater>,
    /// The long-run mean of each crop's raw water factor ([`CropWater::raw_factor`]).
    pub crop_mean: Vec<f64>,
    /// The long-run mean of the wild cover's ease of drawing water, by month.
    pub cover_mean: [f64; 12],
    /// The share of the days of each crop's window for preparing and sowing on which the ground
    /// can usually be worked on the valley floor (what people plan their spring work on).
    pub workable_share: Vec<f64>,
    /// The water each crop usually needs in a season, mm.
    pub season_need_mm: Vec<f64>,
    /// The long-run mean precipitation by month, mm.
    pub month_precip_mm: [f64; 12],
    /// The long-run mean of the days by month that end with snow lying on the valley floor.
    pub month_snow_days: [f64; 12],
    /// The long-run mean of what the reference soil cannot hold, mm a day: what the land gives
    /// its rivers and its ground water (M6a slice AY).
    pub surplus_mm_per_day: f64,
    /// The long-run mean of the water exposed fuel holds, as a share of its dry mass (M6b slice
    /// BC): what an average day's dryness is.
    pub fuel_moisture_mean: f64,
    /// The rivers' bankfull flow against their mean (ADR-0022 §11): the year's highest flow that
    /// comes once in [`BANKFULL_RECURRENCE_YEARS`], of the climatology's years routed through the
    /// landscape's runoff store with the ground's share as an even base flow.
    pub bankfull_flow_factor: f64,
    /// The first [`LOW_FLOW_YEARS`] of the climatology's years, what the reference soil could not
    /// hold on each day, mm (slice B29).
    pub years_surplus_mm: Vec<f64>,
}

/// The flow, against the mean, that the year's highest reaches once in
/// [`BANKFULL_RECURRENCE_YEARS`] (research 03-02 §2.1): `surpluses` a run of whole years of the
/// reference soil's daily surplus, mm, of mean `mean_mm`, routed as the world's water routes it
/// ([`crate::Water::day`]): the ground's share, `recharge_share`, comes back to the rivers as an
/// even base flow at its mean, and the rest runs off through the runoff store. 1 when there is no
/// surplus to measure.
pub fn bankfull_flow_factor(surpluses: &[f64], mean_mm: f64, water: &crate::WaterParams) -> f64 {
    let days = DAYS_PER_YEAR as usize;
    if mean_mm <= 0.0 || surpluses.len() < days {
        return 1.0;
    }
    let share = water.recharge_share.clamp(0.0, 1.0);
    let k = water.recession_days.max(1e-3);
    let keep = (-1.0 / k).exp();
    // The store as the world starts it: holding what lets go the mean a day.
    let mut store = mean_mm / ((1.0 / k).exp() - 1.0);
    let mut peaks: Vec<f64> = surpluses
        .chunks_exact(days)
        .map(|year| {
            let mut peak: f64 = 0.0;
            for &s in year {
                let held = store + s.max(0.0) * (1.0 - share) + mean_mm * share;
                peak = peak.max(held * (1.0 - keep));
                store = held * keep;
            }
            peak / mean_mm
        })
        .collect();
    peaks.sort_by(f64::total_cmp);
    // The peak exceeded in a share 1/T of years.
    let at = (1.0 - 1.0 / BANKFULL_RECURRENCE_YEARS.max(1.0)) * (peaks.len() - 1) as f64;
    let (lo, hi) = (at.floor() as usize, at.ceil() as usize);
    let f = peaks[lo] + (peaks[hi] - peaks[lo]) * (at - lo as f64);
    f.max(1.0)
}

/// The key of a landscape: its preset's id, hashed (FNV-1a).
pub fn landscape_key(preset_id: &str) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for b in preset_id.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// The month, 0 for January, of day index `day`.
pub fn month_of(day: i64) -> usize {
    let d = day_of_year(day);
    MONTH_STARTS[1..].iter().position(|&s| d < s).unwrap_or(11)
}

/// The year, the first being 1, of day index `day`.
pub fn year_of(day: i64) -> i64 {
    day.div_euclid(DAYS_PER_YEAR) + 1
}

/// A standard normal draw: Box–Muller from two uniforms in (0, 1].
pub(crate) fn normal(rng: &mut Rng64) -> f64 {
    let u1 = 1.0 - rng.next_f64();
    let u2 = rng.next_f64();
    (-2.0 * u1.ln()).sqrt() * (std::f64::consts::TAU * u2).cos()
}

/// A gamma draw of shape `k` and scale 1 (Marsaglia and Tsang; for `k < 1`, a draw of shape
/// `k + 1` times `U^(1/k)`).
fn gamma(rng: &mut Rng64, k: f64) -> f64 {
    if k.is_nan() || k <= 0.0 {
        return 0.0;
    }
    if k < 1.0 {
        let u = 1.0 - rng.next_f64();
        return gamma(rng, k + 1.0) * u.powf(1.0 / k);
    }
    let d = k - 1.0 / 3.0;
    let c = 1.0 / (9.0 * d).sqrt();
    // Accepts about 95 % of tries or more; the bound only guards against a broken stream.
    for _ in 0..1000 {
        let x = normal(rng);
        let v = (1.0 + c * x).powi(3);
        if v <= 0.0 {
            continue;
        }
        let u = 1.0 - rng.next_f64();
        if u.ln() < 0.5 * x * x + d - d * v + d * v.ln() {
            return d * v;
        }
    }
    k
}

/// Extraterrestrial radiation on day of the year `doy` at `latitude_deg`, MJ per m² per day
/// (FAO-56 equations 21-25). Polar day and night are clamped.
pub fn extraterrestrial_radiation(latitude_deg: f64, doy: i64) -> f64 {
    let j = (doy + 1) as f64;
    let phi = latitude_deg.to_radians();
    let year = std::f64::consts::TAU * j / DAYS_PER_YEAR as f64;
    let dr = 1.0 + 0.033 * year.cos();
    let delta = 0.409 * (year - 1.39).sin();
    let ws = (-phi.tan() * delta.tan()).clamp(-1.0, 1.0).acos();
    let ra = 24.0 * 60.0 / std::f64::consts::PI
        * 0.0820
        * dr
        * (ws * phi.sin() * delta.sin() + phi.cos() * delta.cos() * ws.sin());
    ra.max(0.0)
}

/// Reference evapotranspiration from temperature (Hargreaves, FAO-56 equation 52), mm a day.
pub fn hargreaves_mm(mean_c: f64, range_c: f64, ra: f64) -> f64 {
    (0.0023 * (mean_c + 17.8) * range_c.max(0.0).sqrt() * ra * 0.408).max(0.0)
}

/// How easily plants draw the water in a root zone holding `water_mm` of `total_mm`: 1 until a
/// share `easy` of it is used, then falling to 0 at wilting (FAO-56's `Ks`).
pub fn ease(water_mm: f64, total_mm: f64, easy: f64) -> f64 {
    let hard = (1.0 - easy) * total_mm;
    if total_mm <= 0.0 {
        0.0
    } else if total_mm - water_mm <= easy * total_mm || hard <= 0.0 {
        1.0
    } else {
        (water_mm / hard).clamp(0.0, 1.0)
    }
}

/// One day of a root zone's water balance: what reaches it (`input_mm`) and what the crop or
/// cover would use at full ease (`need_mm`). Returns the water it used; what the zone cannot hold
/// drains away.
pub fn root_zone_day(
    water_mm: &mut f64,
    input_mm: f64,
    need_mm: f64,
    params: &WeatherParams,
) -> f64 {
    let total = params.soil_water_mm;
    let used = (need_mm * ease(*water_mm, total, params.easy_water_share))
        .min(*water_mm + input_mm)
        .max(0.0);
    *water_mm = (*water_mm + input_mm - used).clamp(0.0, total);
    used
}

impl Climatology {
    /// The climatology of a landscape: `annual_mm` its mean annual precipitation, at
    /// `latitude_deg`, for a world of `seed`. Draws [`CLIMATOLOGY_YEARS`] years of its weather,
    /// the same for every world of the landscape, with each crop sown on its typical day, and
    /// routes their surplus as `water` has it to find the rivers' bankfull flow.
    pub fn new(
        params: &WeatherParams,
        water: &crate::WaterParams,
        crops: &[CropParams],
        annual_mm: f64,
        latitude_deg: f64,
        landscape: u64,
        seed: u64,
    ) -> Climatology {
        let share_sum: f64 = params.rain_share.iter().sum();
        let mut wet_day_mean_mm = [0.0; 12];
        for (m, mean) in wet_day_mean_mm.iter_mut().enumerate() {
            let share = if share_sum > 0.0 {
                params.rain_share[m] / share_sum
            } else {
                1.0 / 12.0
            };
            let wet = params.wet_days[m].max(1e-6) * MONTH_LENGTHS[m] as f64;
            *mean = (annual_mm.max(0.0) * share / wet).max(params.wet_day_mm);
        }
        let days = (0..DAYS_PER_YEAR)
            .map(|d| DayNormals {
                mean_c: season_weight(&params.mean_c, d),
                sd_c: season_weight(&params.day_sd_c, d),
                range_c: season_weight(&params.day_range_c, d),
                cooling_c: season_weight(&params.wet_day_cooling_c, d),
                slow_c: season_weight(&params.slow_warmth_c, d),
                ra: extraterrestrial_radiation(latitude_deg, d),
            })
            .collect();
        let mut c = Climatology {
            stream: civ_core::rng::key(&[seed, PURPOSE_WEATHER, landscape]),
            annual_mm,
            days,
            wet_day_mean_mm,
            crops: crops.iter().map(CropWater::of).collect(),
            crop_mean: vec![1.0; crops.len()],
            cover_mean: [1.0; 12],
            workable_share: vec![1.0; crops.len()],
            season_need_mm: vec![0.0; crops.len()],
            month_precip_mm: [0.0; 12],
            month_snow_days: [0.0; 12],
            surplus_mm_per_day: 0.0,
            fuel_moisture_mean: 0.0,
            bankfull_flow_factor: 1.0,
            years_surplus_mm: Vec::new(),
        };
        c.measure(params, water, landscape);
        c
    }

    /// Draws the climatology's years, after one to settle, and sets the long-run means. The years
    /// are the landscape's, from a stream of their own, the same for every world.
    fn measure(&mut self, params: &WeatherParams, routing: &crate::WaterParams, landscape: u64) {
        let world = self.stream;
        self.stream = civ_core::rng::key(&[PURPOSE_CLIMATOLOGY, landscape]);
        let at = params.normals_at_m;
        let mut w = Weather::new(params, self, at, at, 0);
        let n = self.crops.len();
        let mut crop_sum = vec![0.0; n];
        let mut need_sum = vec![0.0; n];
        let (mut workable, mut window_days) = (vec![0.0; n], vec![0.0; n]);
        let (mut cover_sum, mut cover_days) = ([0.0; 12], [0.0f64; 12]);
        // Each crop's root-zone water, water needed and water got this season.
        let mut seasons = vec![(0.0, 0.0, 0.0); n];
        let mut surplus = 0.0;
        let mut fuel = 0.0;
        let years = CLIMATOLOGY_YEARS as i64;
        let mut surpluses: Vec<f64> =
            Vec::with_capacity(CLIMATOLOGY_YEARS * DAYS_PER_YEAR as usize);
        for day in 0..(years + 1) * DAYS_PER_YEAR {
            let counted = day >= DAYS_PER_YEAR;
            let doy = day_of_year(day);
            // Whether the ground could be worked today, before the day is lived.
            let ok = w.unworkable(params, at).is_none();
            for (i, cw) in self.crops.iter().enumerate() {
                if counted && (cw.window.0..=cw.window.1).contains(&doy) {
                    window_days[i] += 1.0;
                    workable[i] += f64::from(u8::from(ok));
                }
            }
            let water = w.live(params, self);
            for (i, cw) in self.crops.iter().enumerate() {
                let t = doy - cw.typical_sowing;
                if t < 0 || t >= i64::from(cw.grow_days) {
                    continue;
                }
                let s = &mut seasons[i];
                if t == 0 {
                    *s = (water.soil_before_mm, 0.0, 0.0);
                }
                let need = cw.kc_on(t) * water.et0_mm[0];
                let got = root_zone_day(&mut s.0, water.input_mm[0], need, params);
                s.1 += need;
                s.2 += got;
                if counted && t + 1 == i64::from(cw.grow_days) {
                    crop_sum[i] += cw.raw_factor(s.1, s.2);
                    need_sum[i] += s.1;
                }
            }
            if counted {
                surplus += water.surplus_mm;
                surpluses.push(water.surplus_mm);
                fuel += f64::from(w.today.fuel_moisture);
                let m = month_of(day);
                cover_sum[m] += w.cover_ease;
                cover_days[m] += 1.0;
            }
        }
        self.stream = world;
        self.surplus_mm_per_day = surplus / (years * DAYS_PER_YEAR) as f64;
        self.bankfull_flow_factor =
            bankfull_flow_factor(&surpluses, self.surplus_mm_per_day, routing);
        surpluses.truncate(LOW_FLOW_YEARS * DAYS_PER_YEAR as usize);
        surpluses.shrink_to_fit();
        self.years_surplus_mm = surpluses;
        self.fuel_moisture_mean = fuel / (years * DAYS_PER_YEAR) as f64;
        for r in w.months.iter().filter(|r| r.year > 1) {
            let m = usize::from(r.month);
            self.month_precip_mm[m] += f64::from(r.precip_mm) / years as f64;
            self.month_snow_days[m] += f64::from(r.snow_days) / years as f64;
        }
        for (mean, sum) in self.crop_mean.iter_mut().zip(&crop_sum) {
            *mean = (sum / years as f64).max(0.05);
        }
        for (i, share) in self.workable_share.iter_mut().enumerate() {
            *share = if window_days[i] > 0.0 {
                (workable[i] / window_days[i]).clamp(0.05, 1.0)
            } else {
                1.0
            };
        }
        for (need, sum) in self.season_need_mm.iter_mut().zip(&need_sum) {
            *need = sum / years as f64;
        }
        for m in 0..12 {
            if cover_days[m] > 0.0 {
                self.cover_mean[m] = (cover_sum[m] / cover_days[m]).max(0.05);
            }
        }
    }

    /// The storm of month `month` (0 for January) of year `year` over the world (ADR-0012 §5):
    /// the day of the month it comes, 1 to 28, and the load its gusts put on a roof, pascals on
    /// its plan, log-normal about `storm_median_pa`. One draw for each month of a world's
    /// landscape, from its weather's key, the same for every roof under it.
    pub fn storm(&self, params: &WeatherParams, year: i64, month: usize) -> (u8, f64) {
        let index = year.wrapping_mul(12).wrapping_add(month.min(11) as i64) as u64;
        let mut rng = Rng64::from_key(&[self.stream, PURPOSE_STORM, index]);
        let z = normal(&mut rng);
        let day = 1 + (rng.next_f64() * 28.0).floor().clamp(0.0, 27.0) as u8;
        (
            day,
            params.storm_median_pa.max(0.0) * (params.storm_spread.max(0.0) * z).exp(),
        )
    }

    /// The share of its yield a crop of kind `crop` gives for a season that needed `need_mm` of
    /// water and got `got_mm`: 1 in a year of average water (ADR-0012 §2).
    pub fn crop_factor(&self, crop: usize, need_mm: f64, got_mm: f64) -> f64 {
        match (self.crops.get(crop), self.crop_mean.get(crop)) {
            (Some(cw), Some(&mean)) => cw.raw_factor(need_mm, got_mm) / mean,
            _ => 1.0,
        }
    }

    /// The share of its yield a growing crop of kind `crop` is expected to give, from what its
    /// season so far shows (ADR-0012 §4: people see the season so far, never future draws): the
    /// share its water so far allows, weighed by how much of a season's usual need has passed,
    /// and an average year's for the rest.
    pub fn expected_crop_factor(&self, crop: usize, need_mm: f64, got_mm: f64) -> f64 {
        let usual = self.season_need_mm.get(crop).copied().unwrap_or(0.0);
        if usual <= 0.0 || need_mm <= 0.0 {
            return 1.0;
        }
        let seen = (need_mm / usual).clamp(0.0, 1.0);
        1.0 + seen * (self.crop_factor(crop, need_mm, got_mm) - 1.0)
    }

    /// The share of their usual growth wild plants make with the cover's ease `ease` in month
    /// `month`: 1 in a month of average soil water.
    pub fn cover_factor(&self, ease: f64, month: usize) -> f64 {
        ease / self.cover_mean[month.min(11)]
    }

    fn normals(&self, day: i64) -> &DayNormals {
        &self.days[day_of_year(day) as usize]
    }
}

/// Whether a month's record holds all its days.
fn whole(m: &MonthRecord) -> bool {
    i64::from(m.days) >= MONTH_LENGTHS[usize::from(m.month.min(11))]
}

/// What stood out in the whole month `m` against its usual, if anything.
fn month_note(
    m: &MonthRecord,
    params: &WeatherParams,
    climate: &Climatology,
) -> Option<WeatherNote> {
    let i = usize::from(m.month.min(11));
    let name = MONTH_NAMES[i];
    let (mut flags, mut said, mut facts) = (0, Vec::new(), Vec::new());
    let (mm, usual) = (f64::from(m.precip_mm), climate.month_precip_mm[i]);
    if usual > 0.0 {
        let r = mm / usual;
        if r >= WET_MONTH || r <= DRY_MONTH {
            let (flag, word) = if r >= WET_MONTH {
                (stood_out::WET, "wet")
            } else {
                (stood_out::DRY, "dry")
            };
            flags |= flag;
            said.push(word);
            facts.push(fell(mm, usual, name));
        }
    }
    let (mean, normal) = (m.mean_c(), params.mean_c[i]);
    let odd = mean - normal;
    if odd.abs() >= ODD_MONTH_C {
        let (flag, word, side) = if odd < 0.0 {
            (stood_out::COLD, "cold", "below")
        } else {
            (stood_out::WARM, "warm", "above")
        };
        flags |= flag;
        said.push(word);
        facts.push(format!(
            "a mean of {} °C, {} °C {side} its usual",
            tenths(mean),
            tenths(odd.abs())
        ));
    }
    (flags != 0).then(|| WeatherNote {
        flags,
        words: format!(
            "{name} was {} on the valley floor: {}.",
            said.join(" and "),
            facts.join("; ")
        ),
    })
}

/// What fell, `mm`, against the `usual` of `what`: "168 mm fell, 2.1 times what October usually
/// brings", "9 mm fell, 14% of what July usually brings".
fn fell(mm: f64, usual: f64, what: &str) -> String {
    let r = mm / usual;
    if mm < 0.5 {
        format!("nothing fell, where {what} usually brings {usual:.0} mm")
    } else if r >= 1.0 {
        let t = (r * 10.0).round() as i64;
        let times = match t {
            20 => "twice".to_owned(),
            30 => "three times".to_owned(),
            _ => format!("{}.{} times", t / 10, t % 10),
        };
        format!("{mm:.0} mm fell, {times} what {what} usually brings")
    } else {
        format!(
            "{mm:.0} mm fell, {:.0}% of what {what} usually brings",
            r * 100.0
        )
    }
}

/// `x` to a tenth, never "-0.0".
fn tenths(x: f64) -> String {
    format!("{:.1}", (x * 10.0).round() / 10.0 + 0.0)
}

/// "s" unless `n` is one.
fn plural(n: u32) -> &'static str {
    if n == 1 { "" } else { "s" }
}

/// What reached the ground on a day, by snow band.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DayWater {
    /// Rain and melt reaching the ground, mm, by band.
    pub input_mm: Vec<f64>,
    /// Reference evapotranspiration, mm, by band.
    pub et0_mm: Vec<f64>,
    /// The reference soil's water at the start of the day, mm.
    pub soil_before_mm: f64,
    /// What the reference soil could not hold today, mm: it drains down or runs off (M6a slice
    /// AY, ADR-0021 §2).
    pub surplus_mm: f64,
}

/// The observer's forcing on the background climate (ADR-0032 §9; M9c slice DM): an offset to
/// every temperature normal and a factor on wet days' amounts, each reached linearly over a ramp
/// of whole years from the day given and held after. Saved: it is the world's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Forcing {
    /// The day it begins.
    pub from_day: i64,
    /// Days to reach its full size (0: at once).
    pub ramp_days: i64,
    /// Degrees Celsius added to every normal, at full size.
    pub offset_c: f64,
    /// Factor on every wet day's amount, at full size.
    pub wet_factor: f64,
}

impl Forcing {
    /// How much of it holds on day `day`, 0 to 1.
    pub fn share(&self, day: i64) -> f64 {
        if day < self.from_day {
            0.0
        } else if self.ramp_days <= 0 {
            1.0
        } else {
            ((day - self.from_day) as f64 / self.ramp_days as f64).min(1.0)
        }
    }
}

/// A world's weather: today's, what tomorrow depends on, and the record. Saved.
#[derive(Clone, Debug, PartialEq)]
pub struct Weather {
    /// Today's weather: the day after the last one lived.
    pub today: WeatherDay,
    /// Today's temperature anomaly, in standard deviations.
    pub anomaly: f64,
    /// This month's slow anomaly, in standard deviations.
    pub slow: f64,
    /// Today's wind along and across the prevailing direction, as anomalies in standard
    /// deviations (M6b slice BC).
    pub wind: (f64, f64),
    /// Bottom of the lowest snow band, metres.
    pub snow_base_m: f32,
    /// Snow lying, mm of water, by band of [`SNOW_BAND_M`] from `snow_base_m`.
    pub snow_mm: Vec<f32>,
    /// Water in the reference soil under the wild cover, mm.
    pub soil_mm: f64,
    /// The wild cover's ease of drawing water, smoothed over about a month (0 to 1).
    pub cover_ease: f64,
    /// Each month's record, oldest first; the last is the month in progress.
    pub months: Vec<MonthRecord>,
    /// The observer's drought (M6a slice BA, step five; ADR-0021 §8): the slow anomaly held at
    /// this value, in standard deviations, until the day given (not including it). Each month's
    /// draw is made as ever, so the days after it run as they would from where it left them.
    pub hold: Option<(f64, i64)>,
    /// The observer's forcings on the climate, in the order set (M9c slice DM).
    pub forcings: Vec<Forcing>,
}

impl Weather {
    /// A world's weather from day `first`: the slow and daily anomalies drawn from where they
    /// settle, the soil at field capacity and no snow, its bands covering heights `low_m` to
    /// `high_m`. Draws day `first`.
    pub fn new(
        params: &WeatherParams,
        climate: &Climatology,
        low_m: f64,
        high_m: f64,
        first: i64,
    ) -> Weather {
        let mut rng = Rng64::from_key(&[climate.stream, PURPOSE_START, first as u64]);
        let slow = normal(&mut rng);
        let anomaly = normal(&mut rng);
        let at = params.normals_at_m;
        let (low, high) = (low_m.min(at), high_m.max(at));
        // Bands are centred on the normals' height, so its band's temperature is the normal.
        let below = ((at - SNOW_BAND_M / 2.0 - low) / SNOW_BAND_M)
            .ceil()
            .max(0.0);
        let base = at - SNOW_BAND_M / 2.0 - below * SNOW_BAND_M;
        let bands = (((high - base) / SNOW_BAND_M).floor().max(0.0) as usize + 1).min(1000);
        let mut w = Weather {
            today: WeatherDay::default(),
            anomaly,
            slow,
            wind: (0.0, 0.0),
            snow_base_m: base as f32,
            snow_mm: vec![0.0; bands],
            soil_mm: params.soil_water_mm,
            cover_ease: 1.0,
            months: Vec::new(),
            hold: None,
            forcings: Vec::new(),
        };
        w.draw(params, climate, first);
        w
    }

    /// The observer forces the climate (ADR-0032 §9): from tomorrow, the first day drawn.
    pub fn force(&mut self, forcing: Forcing) {
        self.forcings.push(forcing);
    }

    /// The forcing on day `day`: the offset to the temperature normals, °C, the sum of each
    /// forcing's held share, and the factor on wet days' amounts, the product of each's.
    pub fn forced(&self, day: i64) -> (f64, f64) {
        self.forcings
            .iter()
            .fold((0.0, 1.0), |(offset, factor), f| {
                let share = f.share(day);
                (
                    offset + share * f.offset_c,
                    factor * (1.0 + share * (f.wet_factor - 1.0)),
                )
            })
    }

    /// The observer holds the slow anomaly at `value` standard deviations from now until day
    /// `until` (M6a slice BA, step five; ADR-0021 §8): wet days are fewer and lighter, and summers
    /// warmer, as in any dry spell of the same depth; tomorrow is the first day drawn under it.
    pub fn hold_dry(&mut self, value: f64, until: i64) {
        self.hold = Some((value, until));
        self.slow = value;
        if let Some(m) = self.months.last_mut() {
            m.held = true;
        }
    }

    /// A world's weather restored from a save older than weather (ADR-0012 §6): its slow anomaly
    /// the old year's deviate, the soil at field capacity and no snow. Draws day `today`.
    pub fn from_old(
        params: &WeatherParams,
        climate: &Climatology,
        low_m: f64,
        high_m: f64,
        today: i64,
        deviate: f64,
    ) -> Weather {
        let mut w = Weather::new(params, climate, low_m, high_m, today);
        w.slow = if deviate.is_finite() { deviate } else { 0.0 };
        w.anomaly = 0.0;
        w.today.wet = false;
        w.draw(params, climate, today);
        w
    }

    /// The snow band of height `z_m`.
    pub fn band_of(&self, z_m: f64) -> usize {
        let b = ((z_m - f64::from(self.snow_base_m)) / SNOW_BAND_M).floor();
        (b.max(0.0) as usize).min(self.snow_mm.len().saturating_sub(1))
    }

    /// The middle height of band `band`, metres.
    pub fn band_mid_m(&self, band: usize) -> f64 {
        f64::from(self.snow_base_m) + (band as f64 + 0.5) * SNOW_BAND_M
    }

    /// The lowest height at which snow lies, metres: the foot of the lowest band with
    /// [`SNOW_COVER_MM`] of water or more lying, or infinity when it lies nowhere.
    pub fn snow_line_m(&self) -> f64 {
        self.snow_mm
            .iter()
            .position(|&s| f64::from(s) >= SNOW_COVER_MM)
            .map_or(f64::INFINITY, |b| {
                f64::from(self.snow_base_m) + b as f64 * SNOW_BAND_M
            })
    }

    /// The band the normals are for.
    pub fn reference_band(&self, params: &WeatherParams) -> usize {
        self.band_of(params.normals_at_m)
    }

    /// Today's mean temperature at height `z_m`, °C.
    pub fn mean_c_at(&self, params: &WeatherParams, z_m: f64) -> f64 {
        f64::from(self.today.mean_c) - params.lapse_c_per_km * (z_m - params.normals_at_m) / 1000.0
    }

    /// Snow lying at height `z_m`, mm of water.
    pub fn snow_at(&self, z_m: f64) -> f64 {
        f64::from(self.snow_mm.get(self.band_of(z_m)).copied().unwrap_or(0.0))
    }

    /// The rain and snow of the month just lived against what that month usually brings, if the
    /// record ends with a whole month: how wet it was for what stands out in it (ADR-0012 §5).
    pub fn last_month_wetness(&self, climate: &Climatology) -> Option<f64> {
        let m = self.months.last()?;
        let month = usize::from(m.month.min(11));
        if i64::from(m.days) < MONTH_LENGTHS[month] {
            return None;
        }
        let usual = climate.month_precip_mm[month];
        (usual > 0.0).then(|| f64::from(m.precip_mm) / usual)
    }

    /// What stood out in the weather just lived, for the chronicle on the first of a month: the
    /// month, if the record ends with it whole; on the first of January also the year, and on the
    /// first of May the winter from October, if all their months are in the record, whole.
    pub fn notes(&self, params: &WeatherParams, climate: &Climatology) -> Vec<WeatherNote> {
        let mut out = Vec::new();
        let Some(last) = self.months.last().filter(|m| whole(m)) else {
            return out;
        };
        out.extend(month_note(last, params, climate));
        match last.month {
            11 => out.extend(self.year_note(climate, last.year)),
            3 => out.extend(self.winter_note(climate, last.year)),
            _ => {}
        }
        out
    }

    /// The calendar year `year`, if its twelve months end the record, whole.
    fn year_note(&self, climate: &Climatology, year: i64) -> Option<WeatherNote> {
        let months = self.months.get(self.months.len().checked_sub(12)?..)?;
        let complete = months
            .iter()
            .enumerate()
            .all(|(i, m)| m.year == year && usize::from(m.month) == i && whole(m));
        let usual: f64 = climate.month_precip_mm.iter().sum();
        if !complete || usual <= 0.0 {
            return None;
        }
        let mm: f64 = months.iter().map(|m| f64::from(m.precip_mm)).sum();
        let (flag, word) = match mm / usual {
            r if r >= WET_YEAR => (stood_out::WET, "wet"),
            r if r <= DRY_YEAR => (stood_out::DRY, "dry"),
            _ => return None,
        };
        Some(WeatherNote {
            flags: stood_out::YEAR | flag,
            words: format!(
                "Year {year} was {word} on the valley floor: {}.",
                fell(mm, usual, "a year")
            ),
        })
    }

    /// The winter from the October before `year` to its April, if its seven months end the
    /// record, whole.
    fn winter_note(&self, climate: &Climatology, year: i64) -> Option<WeatherNote> {
        let months = self.months.get(self.months.len().checked_sub(7)?..)?;
        let complete = months.iter().zip(WINTER_MONTHS).all(|(r, m)| {
            let y = if m >= 9 { year - 1 } else { year };
            r.year == y && usize::from(r.month) == m && whole(r)
        });
        if !complete {
            return None;
        }
        let days: u32 = months.iter().map(|r| u32::from(r.snow_days)).sum();
        let usual: f64 = WINTER_MONTHS
            .iter()
            .map(|&m| climate.month_snow_days[m])
            .sum();
        let (d, u) = (f64::from(days), usual.round());
        let words = if days == 0 {
            format!(
                "no snow lay on the valley floor, where a winter usually has it on {u:.0} days."
            )
        } else {
            format!(
                "snow lay on the valley floor on {days} day{}, where a winter usually has it on \
                 {u:.0}.",
                plural(days)
            )
        };
        if d >= LONG_WINTER * usual && d - usual >= WINTER_DAYS_APART {
            Some(WeatherNote {
                flags: stood_out::LONG_WINTER,
                words: format!("The winter was long: {words}"),
            })
        } else if d <= MILD_WINTER * usual && usual - d >= WINTER_DAYS_APART {
            Some(WeatherNote {
                flags: stood_out::MILD_WINTER,
                words: format!("The winter was mild: {words}"),
            })
        } else {
            None
        }
    }

    /// Why the ground at height `z_m` cannot be worked today, if it cannot (ADR-0012 §5): snow
    /// lying, the day's rain or snow enough to make it too wet, or the day too cold.
    pub fn unworkable(&self, params: &WeatherParams, z_m: f64) -> Option<Unworkable> {
        if self.snow_at(z_m) >= SNOW_COVER_MM {
            Some(Unworkable::Snow)
        } else if f64::from(self.today.precip_mm) >= params.wet_ground_mm {
            Some(Unworkable::Wet)
        } else if self.mean_c_at(params, z_m) < params.frozen_below_c {
            Some(Unworkable::Frozen)
        } else {
            None
        }
    }

    /// Draws day `day` into `today` from yesterday's state.
    fn draw(&mut self, params: &WeatherParams, climate: &Climatology, day: i64) {
        let mut rng = Rng64::from_key(&[climate.stream, day as u64]);
        let month = month_of(day);
        if MONTH_STARTS[month] == day_of_year(day) {
            let a = (-1.0 / params.slow_months.max(1e-6)).exp();
            self.slow = a * self.slow + (1.0 - a * a).sqrt() * normal(&mut rng);
        }
        // The observer's drought, while it holds (the draw above is made all the same).
        match self.hold {
            Some((value, until)) if day < until => self.slow = value,
            Some(_) => self.hold = None,
            None => {}
        }
        // The observer's forcing (ADR-0032 §9): the normals moved and wet days' amounts scaled.
        // The draws are the unforced day's, so a forced world keeps its weather's sequence.
        let (offset_c, wet_factor) = self.forced(day);
        let q0 = params.wet_days[month];
        let q = (q0 * (1.0 + params.slow_wet_days * self.slow)).clamp(0.02, 0.95);
        let rho = params.persistence;
        let p = if self.today.wet && self.today.day == day - 1 {
            q + rho * (1.0 - q)
        } else {
            q * (1.0 - rho)
        };
        let wet = rng.next_f64() < p;
        let precip = if wet {
            let k = params.gamma_shape.max(0.05);
            let scale = (climate.wet_day_mean_mm[month] - params.wet_day_mm).max(0.0) / k;
            let sigma = params.slow_amount;
            (params.wet_day_mm + gamma(&mut rng, k) * scale)
                * (sigma * self.slow - sigma * sigma / 2.0).exp()
                * wet_factor
        } else {
            0.0
        };
        let phi = params.day_persistence.clamp(-0.99, 0.99);
        self.anomaly = phi * self.anomaly + (1.0 - phi * phi).sqrt() * normal(&mut rng);
        let n = climate.normals(day);
        // Wet days cooler and dry days warmer by their shares, so the month's mean is kept.
        let shift = if wet {
            -n.cooling_c * (1.0 - q0)
        } else {
            n.cooling_c * q0
        };
        let mean = n.mean_c + offset_c + n.sd_c * self.anomaly + n.slow_c * self.slow + shift;
        let r_wet = params.wet_day_range.clamp(0.0, 1.0);
        let range = n.range_c
            * if wet {
                r_wet
            } else {
                (1.0 - q0 * r_wet) / (1.0 - q0).max(1e-6)
            };
        let before = self.today;
        self.today = WeatherDay {
            day,
            wet,
            precip_mm: precip as f32,
            mean_c: mean as f32,
            min_c: (mean - range / 2.0) as f32,
            max_c: (mean + range / 2.0) as f32,
            ..WeatherDay::default()
        };
        let fuel = (before.day == day - 1 && before.fuel_moisture > 0.0)
            .then_some(f64::from(before.fuel_moisture));
        self.draw_wind_and_fuel(params, climate, fuel);
    }

    /// Draws today's wind from its own key and yesterday's wind, and today's fuel moisture from
    /// `fuel_before` (yesterday's; `None` for a dry day's equilibrium) and today's weather (M6b
    /// slice BC; ADR-0022 §2).
    fn draw_wind_and_fuel(
        &mut self,
        params: &WeatherParams,
        climate: &Climatology,
        fuel_before: Option<f64>,
    ) {
        let day = self.today.day;
        let mut rng = Rng64::from_key(&[climate.stream, PURPOSE_WIND, day as u64]);
        let phi = params.wind_persistence.clamp(-0.99, 0.99);
        let k = (1.0 - phi * phi).sqrt();
        self.wind.0 = phi * self.wind.0 + k * normal(&mut rng);
        self.wind.1 = phi * self.wind.1 + k * normal(&mut rng);
        let sd = params.wind_sd_ms.max(0.0);
        let along = params.wind_mean_ms + sd * self.wind.0;
        let across = sd * self.wind.1;
        let gust_factor = params.gust_factor.max(1.0);
        let mut speed = along.hypot(across);
        let mut from = params.wind_from_deg + across.atan2(along).to_degrees();
        // The month's storm, on its day, when its gusts are stronger than the day's.
        let (month, year) = (month_of(day), year_of(day));
        let (storm_day, load_pa) = climate.storm(params, year, month);
        if i64::from(storm_day) == day_of_year(day) - MONTH_STARTS[month] + 1 {
            let gust = (2.0 * load_pa.max(0.0) / AIR_DENSITY).sqrt();
            if gust > speed * gust_factor {
                let index = year.wrapping_mul(12).wrapping_add(month as i64) as u64;
                let mut rng = Rng64::from_key(&[climate.stream, PURPOSE_STORM_WIND, index]);
                speed = gust / gust_factor;
                from = params.wind_from_deg + params.storm_veer_deg * normal(&mut rng);
            }
        }
        self.today.wind_ms = speed as f32;
        self.today.wind_from_deg = from.rem_euclid(360.0) as f32;
        self.today.gust_ms = (speed * gust_factor) as f32;
        // Fuel drifts toward where a dry day of today's warmth settles it, and takes up rain.
        let [cold, warm] = params.fuel_dry_moisture;
        let t = (f64::from(self.today.mean_c) / FUEL_WARM_C).clamp(0.0, 1.0);
        let settle = cold + (warm - cold) * t;
        let keep = (-1.0 / params.fuel_days.max(1e-6)).exp();
        let dried = fuel_before.map_or(settle, |m| settle + (m - settle) * keep);
        let wetted = dried + params.fuel_wetting_per_mm.max(0.0) * f64::from(self.today.precip_mm);
        self.today.fuel_moisture =
            wetted.min(params.fuel_wet_moisture.max(settle)).max(0.001) as f32;
    }

    /// Draws today's wind and fuel moisture afresh, for weather loaded from a save older than
    /// them (M6b slice BC): the wind from no anomaly, the fuel where a dry day of today's warmth
    /// settles it. Nothing else changes.
    pub fn draw_new_fields(&mut self, params: &WeatherParams, climate: &Climatology) {
        self.wind = (0.0, 0.0);
        self.draw_wind_and_fuel(params, climate, None);
    }

    /// Lives today: snow falls, lies and melts in each band, the reference soil gains and loses
    /// water, and the month's record grows; then tomorrow is drawn. Returns what reached the
    /// ground in each band, for the fields.
    pub fn live(&mut self, params: &WeatherParams, climate: &Climatology) -> DayWater {
        let day = self.today.day;
        let ra = climate.normals(day).ra;
        let precip = f64::from(self.today.precip_mm);
        let range = f64::from(self.today.max_c - self.today.min_c);
        let bands = self.snow_mm.len();
        let mut water = DayWater {
            input_mm: Vec::with_capacity(bands),
            et0_mm: Vec::with_capacity(bands),
            soil_before_mm: self.soil_mm,
            surplus_mm: 0.0,
        };
        for b in 0..bands {
            let t = self.mean_c_at(params, self.band_mid_m(b));
            let mut snow = f64::from(self.snow_mm[b]);
            let mut input = 0.0;
            if t < params.snow_below_c {
                snow += precip;
            } else {
                input += precip;
            }
            let melt = (params.melt_mm_per_c * t.max(0.0)).min(snow);
            snow -= melt;
            input += melt;
            self.snow_mm[b] = snow as f32;
            water.input_mm.push(input);
            water.et0_mm.push(hargreaves_mm(t, range, ra));
        }
        let r = self.reference_band(params);
        let need = params.cover_kc * water.et0_mm[r];
        let used = root_zone_day(&mut self.soil_mm, water.input_mm[r], need, params);
        water.surplus_mm =
            (water.soil_before_mm + water.input_mm[r] - used - self.soil_mm).max(0.0);
        let now = ease(self.soil_mm, params.soil_water_mm, params.easy_water_share);
        self.cover_ease += (now - self.cover_ease) / EASE_DAYS;
        self.record(params, r);
        self.draw(params, climate, day + 1);
        water
    }

    /// Adds today to its month's record, beginning the month's record on its first day lived.
    fn record(&mut self, params: &WeatherParams, band: usize) {
        let t = self.today;
        let (year, month) = (year_of(t.day), month_of(t.day) as u8);
        if self
            .months
            .last()
            .is_none_or(|m| m.year != year || m.month != month)
        {
            self.months.push(MonthRecord {
                year,
                month,
                min_c: f32::INFINITY,
                max_c: f32::NEG_INFINITY,
                ..MonthRecord::default()
            });
        }
        let held = self.hold.is_some_and(|(_, until)| t.day < until);
        let soil = (self.soil_mm / params.soil_water_mm.max(1e-9)) as f32;
        let snow = f64::from(self.snow_mm[band]) >= SNOW_COVER_MM;
        if let Some(m) = self.months.last_mut() {
            m.held |= held;
            m.days = m.days.saturating_add(1);
            m.precip_mm += t.precip_mm;
            m.wet_days += u8::from(f64::from(t.precip_mm) >= params.wet_day_mm);
            m.temp_sum_c += t.mean_c;
            m.min_c = m.min_c.min(t.min_c);
            m.max_c = m.max_c.max(t.max_c);
            m.frost_days += u8::from(t.min_c < 0.0);
            m.snow_days += u8::from(snow);
            m.soil_sum += soil;
        }
    }

    /// What is wrong with the weather's state for land last lived to `stock_day`, if anything.
    pub fn problems(&self, stock_day: i64) -> Vec<String> {
        let mut out = Vec::new();
        let t = &self.today;
        let finite = [t.precip_mm, t.mean_c, t.min_c, t.max_c, self.snow_base_m]
            .iter()
            .all(|v| v.is_finite())
            && [self.anomaly, self.slow, self.soil_mm, self.cover_ease]
                .iter()
                .all(|v| v.is_finite())
            && self.hold.is_none_or(|(v, _)| v.is_finite());
        if !finite || t.precip_mm < 0.0 || t.min_c > t.max_c {
            out.push("the weather is not a number or out of order".to_owned());
        }
        if t.day != stock_day + 1 {
            out.push(format!(
                "the weather is for day {}, not the day after the land's last ({stock_day})",
                t.day
            ));
        }
        if self.snow_mm.is_empty() || self.snow_mm.iter().any(|s| !(s.is_finite() && *s >= 0.0)) {
            out.push("the snow lying is malformed".to_owned());
        }
        if self.soil_mm < 0.0 || !(0.0..=1.0).contains(&self.cover_ease) {
            out.push("the soil water is out of range".to_owned());
        }
        let wind_ok = [t.wind_ms, t.wind_from_deg, t.gust_ms, t.fuel_moisture]
            .iter()
            .all(|v| v.is_finite())
            && self.wind.0.is_finite()
            && self.wind.1.is_finite()
            && t.wind_ms >= 0.0
            && (0.0..360.0).contains(&t.wind_from_deg)
            && t.fuel_moisture > 0.0;
        if !wind_ok {
            out.push("the wind or the fuel's dryness is malformed".to_owned());
        }
        let bad_month = |m: &MonthRecord| {
            m.month > 11
                || m.days == 0
                || m.days > 31
                || !(m.precip_mm.is_finite() && m.precip_mm >= 0.0 && m.temp_sum_c.is_finite())
        };
        if self.months.iter().any(bad_month) {
            out.push("a month's weather record is malformed".to_owned());
        }
        out
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::fields::tests::crop;

    /// The temperate valley's `[weather]` (content/core/land/temperate_valley.toml).
    pub(crate) fn params() -> WeatherParams {
        WeatherParams {
            wet_days: [
                0.38, 0.36, 0.37, 0.38, 0.42, 0.43, 0.41, 0.39, 0.36, 0.37, 0.40, 0.40,
            ],
            rain_share: [
                0.066, 0.061, 0.066, 0.071, 0.101, 0.117, 0.112, 0.101, 0.081, 0.076, 0.071, 0.077,
            ],
            persistence: 0.3,
            gamma_shape: 0.8,
            wet_day_mm: 1.0,
            mean_c: [
                -1.0, 0.5, 4.5, 9.0, 13.5, 17.0, 19.0, 18.5, 14.5, 9.5, 4.0, 0.5,
            ],
            day_sd_c: [4.0, 4.0, 3.5, 3.0, 2.8, 2.5, 2.5, 2.5, 2.8, 3.0, 3.5, 4.0],
            day_persistence: 0.7,
            day_range_c: [
                6.0, 7.0, 9.0, 11.0, 11.5, 11.5, 12.0, 12.0, 11.0, 9.0, 6.5, 5.5,
            ],
            wet_day_range: 0.75,
            wet_day_cooling_c: [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0],
            normals_at_m: 150.0,
            lapse_c_per_km: 6.5,
            slow_months: 12.0,
            slow_amount: 0.1,
            slow_wet_days: 0.1,
            slow_warmth_c: [
                0.0, 0.0, 0.0, 0.0, -0.8, -0.8, -0.8, -0.8, -0.8, 0.0, 0.0, 0.0,
            ],
            snow_below_c: 0.5,
            melt_mm_per_c: 3.0,
            soil_water_mm: 100.0,
            easy_water_share: 0.55,
            cover_kc: 0.9,
            wet_ground_mm: 5.0,
            frozen_below_c: 0.0,
            storm_median_pa: 250.0,
            storm_spread: 0.6,
            roof_snow_share: 0.8,
            roof_snow_full_deg: 30.0,
            roof_snow_shed_deg: 60.0,
            wind_from_deg: 250.0,
            wind_mean_ms: 2.0,
            wind_sd_ms: 2.5,
            wind_persistence: 0.6,
            gust_factor: 1.7,
            storm_veer_deg: 30.0,
            fuel_dry_moisture: [0.2, 0.08],
            fuel_days: 1.0,
            fuel_wetting_per_mm: 0.015,
            fuel_wet_moisture: 0.6,
        }
    }

    fn climate(seed: u64, landscape: u64) -> Climatology {
        Climatology::new(
            &params(),
            &crate::WaterParams::default(),
            &[crop()],
            800.0,
            48.0,
            landscape,
            seed,
        )
    }

    /// Lives `years` years of a world's weather from day 0, with a crop of the test kind sown
    /// on its typical day each year; returns the weather and each year's crop factor.
    fn live(c: &Climatology, years: i64) -> (Weather, Vec<f64>) {
        let p = params();
        let mut w = Weather::new(&p, c, 100.0, 1100.0, 0);
        let cw = &c.crops[0];
        let mut factors = Vec::new();
        let (mut water, mut need, mut got) = (0.0, 0.0, 0.0);
        for day in 0..years * DAYS_PER_YEAR {
            let dw = w.live(&p, c);
            let t = day_of_year(day) - cw.typical_sowing;
            if t == 0 {
                (water, need, got) = (dw.soil_before_mm, 0.0, 0.0);
            }
            if (0..i64::from(cw.grow_days)).contains(&t) {
                let r = w.reference_band(&p);
                let n = cw.kc_on(t) * dw.et0_mm[r];
                got += root_zone_day(&mut water, dw.input_mm[r], n, &p);
                need += n;
                if t + 1 == i64::from(cw.grow_days) {
                    factors.push(c.crop_factor(0, need, got));
                }
            }
        }
        (w, factors)
    }

    #[test]
    fn a_world_has_its_own_weather_and_the_same_weather_each_time() {
        let a = climate(1, landscape_key("core:worldgen/river_valley"));
        let b = climate(1, landscape_key("core:worldgen/river_valley"));
        let coast = climate(1, landscape_key("core:worldgen/ria_coast"));
        let other_seed = climate(2, landscape_key("core:worldgen/river_valley"));
        let (wa, fa) = live(&a, 3);
        let (wb, fb) = live(&b, 3);
        assert_eq!(wa, wb);
        assert_eq!(fa, fb);
        // Each landscape of a seed, and each seed, lives its own days.
        assert_ne!(live(&coast, 3).0.months, wa.months);
        assert_ne!(live(&other_seed, 3).0.months, wa.months);
        // The climatology is the landscape's, whatever the world.
        assert_eq!(a.crop_mean, other_seed.crop_mean);
    }

    #[test]
    fn the_wind_is_drawn_apart_so_rain_and_warmth_are_as_they_were() {
        // Wind of another kind entirely leaves every other draw as it was (ADR-0022 §2).
        let c = climate(1, landscape_key("core:worldgen/river_valley"));
        let p = params();
        let q = WeatherParams {
            wind_from_deg: 10.0,
            wind_mean_ms: 9.0,
            wind_sd_ms: 0.0,
            wind_persistence: 0.0,
            gust_factor: 3.0,
            ..params()
        };
        let mut a = Weather::new(&p, &c, 100.0, 1100.0, 0);
        let mut b = Weather::new(&q, &c, 100.0, 1100.0, 0);
        for _ in 0..2 * DAYS_PER_YEAR {
            a.live(&p, &c);
            b.live(&q, &c);
            let (x, y) = (a.today, b.today);
            assert_eq!(
                (x.wet, x.precip_mm, x.mean_c, x.min_c, x.max_c),
                (y.wet, y.precip_mm, y.mean_c, y.min_c, y.max_c)
            );
            assert_eq!(a.anomaly, b.anomaly);
            assert_eq!(a.soil_mm, b.soil_mm);
        }
        assert_eq!(a.months, b.months);
    }

    #[test]
    fn the_wind_keeps_to_its_prevailing_direction_wanders_by_the_day_and_blows_hard_in_storms() {
        let c = climate(3, landscape_key("core:worldgen/river_valley"));
        let p = params();
        let mut w = Weather::new(&p, &c, 100.0, 1100.0, 0);
        let (mut east, mut south, mut speed) = (0.0, 0.0, Vec::new());
        let (mut lag, mut storms) = (Vec::new(), 0);
        let mut prev: Option<f64> = None;
        let days = 20 * DAYS_PER_YEAR;
        for _ in 0..days {
            w.live(&p, &c);
            let t = w.today;
            assert!(t.wind_ms.is_finite() && t.wind_ms >= 0.0);
            assert!((0.0..360.0).contains(&t.wind_from_deg));
            assert!((t.gust_ms - t.wind_ms * 1.7).abs() < 1e-3);
            let (dx, dy) = t.wind_toward();
            east += dx * f64::from(t.wind_ms);
            south += dy * f64::from(t.wind_ms);
            speed.push(f64::from(t.wind_ms));
            if let Some(a) = prev {
                lag.push((a, w.wind.0));
            }
            prev = Some(w.wind.0);
            let (storm_day, load) = c.storm(&p, year_of(t.day), month_of(t.day));
            let dom = day_of_year(t.day) - MONTH_STARTS[month_of(t.day)] + 1;
            if i64::from(storm_day) == dom {
                // On its day the storm's gusts are at least its load's.
                let gust = (2.0 * load / AIR_DENSITY).sqrt();
                assert!(
                    f64::from(t.gust_ms) >= gust * 0.999,
                    "{} < {gust}",
                    t.gust_ms
                );
                storms += 1;
            }
        }
        assert!(storms >= 230, "{storms} storm days in 20 years");
        // The mean wind blows from the prevailing direction, at about the profile's mean.
        let from = (-east).atan2(south).to_degrees().rem_euclid(360.0);
        assert!(
            (from - 250.0).abs() < 10.0,
            "the mean wind comes from {from:.0}°"
        );
        let n = speed.len() as f64;
        let mean = speed.iter().sum::<f64>() / n;
        assert!((3.0..5.0).contains(&mean), "a mean wind of {mean:.2} m/s");
        // Calm days and gales are both rare.
        let calm = speed.iter().filter(|&&v| v < 0.5).count() as f64 / n;
        let gale = speed.iter().filter(|&&v| v > 15.0).count() as f64 / n;
        assert!(calm < 0.05 && gale < 0.02, "calm {calm:.3}, gale {gale:.3}");
        // One day's wind follows the last's by the profile's persistence.
        let m = lag.len() as f64;
        let (sx, sy) = lag.iter().fold((0.0, 0.0), |(a, b), (x, y)| (a + x, b + y));
        let (mx, my) = (sx / m, sy / m);
        let cov = lag.iter().map(|(x, y)| (x - mx) * (y - my)).sum::<f64>() / m;
        let var = lag.iter().map(|(x, _)| (x - mx).powi(2)).sum::<f64>() / m;
        let r = cov / var;
        assert!((r - 0.6).abs() < 0.05, "lag-one correlation {r:.3}");
    }

    #[test]
    fn fuel_dries_in_warm_dry_spells_and_wets_at_once_with_rain() {
        let c = climate(1, landscape_key("core:worldgen/river_valley"));
        let p = params();
        let mut w = Weather::new(&p, &c, 100.0, 1100.0, 0);
        let (mut summer, mut winter) = ((0.0, 0.0), (0.0, 0.0));
        let mut wet_days = 0;
        for _ in 0..10 * DAYS_PER_YEAR {
            let before = w.today.fuel_moisture;
            w.live(&p, &c);
            let t = w.today;
            let m = f64::from(t.fuel_moisture);
            assert!((0.08 - 1e-6..=0.6 + 1e-6).contains(&m), "fuel moisture {m}");
            if t.precip_mm >= 2.0 {
                // A day of rain leaves fuel wetter than the same day dry would, by what the
                // rain adds, up to the wettest it gets.
                let mut dry = w.clone();
                dry.today.precip_mm = 0.0;
                dry.draw_wind_and_fuel(&p, &c, (before > 0.0).then_some(f64::from(before)));
                let dried = f64::from(dry.today.fuel_moisture);
                let took = (p.fuel_wetting_per_mm * f64::from(t.precip_mm))
                    .min(p.fuel_wet_moisture - dried);
                assert!(
                    took > 0.0 && (m - dried - took).abs() < 1e-6,
                    "{m} against {dried} dry on a day of {} mm",
                    t.precip_mm
                );
                wet_days += 1;
            }
            match month_of(t.day) {
                6 | 7 => summer = (summer.0 + m, summer.1 + 1.0),
                0 | 1 => winter = (winter.0 + m, winter.1 + 1.0),
                _ => {}
            }
        }
        assert!(wet_days > 100, "{wet_days} wet days");
        // Summer's fuel is drier than winter's.
        let (s, wi) = (summer.0 / summer.1, winter.0 / winter.1);
        assert!(s < wi - 0.03, "summer {s:.3}, winter {wi:.3}");
        // The landscape's average lies between them, and a dry warm spell dries below it.
        let mean = c.fuel_moisture_mean;
        assert!((0.08..0.6).contains(&mean), "the mean is {mean:.3}");
        let mut dry = w.clone();
        dry.today.fuel_moisture = 0.5;
        dry.today.mean_c = 22.0;
        dry.today.precip_mm = 0.0;
        for _ in 0..10 {
            let fuel = Some(f64::from(dry.today.fuel_moisture));
            dry.today.day += 1;
            dry.draw_wind_and_fuel(&p, &c, fuel);
        }
        assert!(
            f64::from(dry.today.fuel_moisture) < mean,
            "{}",
            dry.today.fuel_moisture
        );
    }

    #[test]
    fn a_forced_climate_moves_the_normals_and_scales_the_rain_over_its_ramp_the_draws_unchanged() {
        // M9c slice DM (ADR-0032 §9).
        let p = params();
        let c = climate(3, landscape_key("core:worldgen/river_valley"));
        let (mut free, _) = live(&c, 1);
        let mut forced = free.clone();
        let from = free.today.day + 1;
        forced.force(Forcing {
            from_day: from,
            ramp_days: 2 * DAYS_PER_YEAR,
            offset_c: 2.0,
            wet_factor: 0.8,
        });
        let mut checked = 0;
        for _ in 0..3 * DAYS_PER_YEAR {
            free.live(&p, &c);
            forced.live(&p, &c);
            let (day, share) = (free.today.day, forced.forcings[0].share(free.today.day));
            assert_eq!(
                forced.today.wet, free.today.wet,
                "day {day}: the same draws"
            );
            let warmer = f64::from(forced.today.mean_c - free.today.mean_c);
            assert!((warmer - 2.0 * share).abs() < 1e-3, "day {day}: {warmer}");
            if free.today.wet {
                let ratio = f64::from(forced.today.precip_mm / free.today.precip_mm);
                assert!(
                    (ratio - (1.0 - 0.2 * share)).abs() < 1e-3,
                    "day {day}: {ratio}"
                );
                checked += 1;
            }
        }
        assert!(checked > 100);
        assert_eq!(
            forced.forced(from + 3 * DAYS_PER_YEAR),
            (2.0, 0.8),
            "held after the ramp"
        );
        // Forcings compose: offsets by sum, factors by product.
        forced.force(Forcing {
            from_day: from,
            ramp_days: 0,
            offset_c: -0.5,
            wet_factor: 1.5,
        });
        let (offset, factor) = forced.forced(from + 3 * DAYS_PER_YEAR);
        assert!((offset - 1.5).abs() < 1e-12 && (factor - 1.2).abs() < 1e-12);
        assert_eq!(
            forced.forced(from - 1),
            (0.0, 1.0),
            "nothing before it begins"
        );
    }

    #[test]
    fn a_drought_holds_the_slow_spell_dry_marks_its_months_and_lets_go_as_any_spell_does() {
        let p = params();
        let c = climate(3, landscape_key("core:worldgen/river_valley"));
        let (mut free, _) = live(&c, 1);
        let mut dry = free.clone();
        let until = DAYS_PER_YEAR + 182;
        dry.hold_dry(-2.0, until);
        assert!(
            dry.months.last().is_some_and(|m| m.held),
            "the month it began"
        );
        let (mut rain_free, mut rain_dry) = (0.0, 0.0);
        while dry.today.day + 1 < until {
            free.live(&p, &c);
            dry.live(&p, &c);
            assert_eq!(dry.slow, -2.0, "day {}", dry.today.day);
            rain_free += f64::from(free.today.precip_mm);
            rain_dry += f64::from(dry.today.precip_mm);
        }
        // Fewer and lighter wet days: about two-thirds of the rain, the same draws made.
        assert!(
            rain_dry < 0.85 * rain_free,
            "{rain_dry:.0} mm against {rain_free:.0} mm"
        );
        assert!(dry.months[12..].iter().all(|m| m.held));
        assert!(free.months.iter().all(|m| !m.held));
        assert!(dry.months[..11].iter().all(|m| !m.held));
        // The hold lets go on its day, and the spell drifts back as any dry spell would: at the
        // next month's draw the two differ only by the held value's memory, the same deviate
        // drawn for both.
        let before = (free.slow, dry.slow);
        dry.live(&p, &c);
        free.live(&p, &c);
        assert_eq!(dry.hold, None);
        while day_of_year(free.today.day) != MONTH_STARTS[month_of(free.today.day)] {
            free.live(&p, &c);
            dry.live(&p, &c);
        }
        let a = (-1.0 / p.slow_months).exp();
        assert!(
            ((dry.slow - free.slow) - a * (before.1 - before.0)).abs() < 1e-12,
            "{} against {}",
            dry.slow - free.slow,
            a * (before.1 - before.0)
        );
        // The new month's record begins when its first day is lived.
        dry.live(&p, &c);
        let last = dry.months.last().expect("a month");
        assert!(!last.held, "{} {}", last.year, last.month);
    }

    #[test]
    fn five_hundred_years_keep_to_the_profile() {
        let p = params();
        let c = climate(7, landscape_key("core:worldgen/river_valley"));
        let (w, factors) = live(&c, 500);
        let years = w.months.len() as f64 / 12.0;
        let annual: f64 = w.months.iter().map(|m| f64::from(m.precip_mm)).sum::<f64>() / years;
        let wet: f64 = w.months.iter().map(|m| f64::from(m.wet_days)).sum::<f64>() / years;
        let target_wet: f64 = (0..12)
            .map(|m| p.wet_days[m] * MONTH_LENGTHS[m] as f64)
            .sum();
        assert!(
            (annual - 800.0).abs() < 800.0 * 0.04,
            "annual {annual:.0} mm"
        );
        assert!(
            (wet - target_wet).abs() < target_wet * 0.06,
            "wet days {wet:.0} of {target_wet:.0}"
        );
        for m in 0..12 {
            let months: Vec<&MonthRecord> = w
                .months
                .iter()
                .filter(|r| usize::from(r.month) == m)
                .collect();
            let mean = months.iter().map(|r| r.mean_c()).sum::<f64>() / months.len() as f64;
            assert!(
                (mean - p.mean_c[m]).abs() < 0.6,
                "month {m}: {mean:.2} °C against {}",
                p.mean_c[m]
            );
        }
        // Winters bring frost and some snow lying; summers none.
        let jan: Vec<&MonthRecord> = w.months.iter().filter(|r| r.month == 0).collect();
        let jul: Vec<&MonthRecord> = w.months.iter().filter(|r| r.month == 6).collect();
        let frost = jan.iter().map(|r| f64::from(r.frost_days)).sum::<f64>() / jan.len() as f64;
        let snow = jan.iter().map(|r| f64::from(r.snow_days)).sum::<f64>() / jan.len() as f64;
        assert!(frost > 15.0, "January frost days {frost:.1}");
        assert!(snow > 2.0 && snow < 25.0, "January snow days {snow:.1}");
        assert!(jul.iter().all(|r| r.snow_days == 0));
        // The harvest factor of a world's own years: mean 1, and a spread within rainfed farming's
        // (research 08-02 §7.3: 0.20-0.35 in favourable climates, all causes together).
        let n = factors.len() as f64;
        let mean = factors.iter().sum::<f64>() / n;
        let sd = (factors.iter().map(|f| (f - mean).powi(2)).sum::<f64>() / n).sqrt();
        assert!((mean - 1.0).abs() < 0.03, "crop factor mean {mean:.3}");
        assert!(
            (0.15..=0.30).contains(&(sd / mean)),
            "crop factor CV {:.3}",
            sd / mean
        );
    }

    #[test]
    fn snow_lies_longer_higher_up_and_melts_by_degree_days() {
        let p = params();
        let c = climate(3, landscape_key("core:worldgen/river_valley"));
        let mut w = Weather::new(&p, &c, 100.0, 1100.0, 0);
        let (low, high) = (w.band_of(150.0), w.band_of(1050.0));
        assert!(
            (w.band_mid_m(low) - 150.0).abs() < 1e-9,
            "the normals' band is centred on them"
        );
        let (mut low_days, mut high_days) = (0, 0);
        for _ in 0..20 * DAYS_PER_YEAR {
            w.live(&p, &c);
            low_days += i32::from(f64::from(w.snow_mm[low]) >= SNOW_COVER_MM);
            high_days += i32::from(f64::from(w.snow_mm[high]) >= SNOW_COVER_MM);
        }
        assert!(
            high_days > 2 * low_days,
            "{high_days} snow days at 1,050 m, {low_days} at 150 m"
        );
        // A day 10 °C above freezing melts 30 mm of water.
        assert!((p.melt_mm_per_c * 10.0 - 30.0).abs() < 1e-9);
        // The snow line is the foot of the lowest band with snow lying; none lies anywhere,
        // and it is infinitely high.
        w.snow_mm.iter_mut().for_each(|s| *s = 0.0);
        assert_eq!(w.snow_line_m(), f64::INFINITY);
        w.snow_mm[high] = 40.0;
        w.snow_mm[high - 1] = 2.0;
        assert!((w.snow_line_m() - (w.band_mid_m(high) - SNOW_BAND_M / 2.0)).abs() < 1e-9);
        w.snow_mm[high - 1] = 8.0;
        assert!((w.snow_line_m() - (w.band_mid_m(high - 1) - SNOW_BAND_M / 2.0)).abs() < 1e-9);
    }

    #[test]
    fn the_ground_cannot_be_worked_in_heavy_rain_snow_or_frost_and_plans_count_on_it() {
        let p = params();
        let c = climate(7, landscape_key("core:worldgen/river_valley"));
        let mut w = Weather::new(&p, &c, 100.0, 1100.0, 0);
        w.today.mean_c = 8.0;
        w.today.precip_mm = 2.0;
        w.snow_mm.iter_mut().for_each(|s| *s = 0.0);
        assert_eq!(w.unworkable(&p, 150.0), None);
        w.today.precip_mm = 7.0;
        assert_eq!(w.unworkable(&p, 150.0), Some(Unworkable::Wet));
        w.today.precip_mm = 0.0;
        w.today.mean_c = -2.0;
        assert_eq!(w.unworkable(&p, 150.0), Some(Unworkable::Frozen));
        let high = w.band_of(1050.0);
        w.snow_mm[high] = 30.0;
        assert_eq!(w.unworkable(&p, 1050.0), Some(Unworkable::Snow));
        // The test crop's window, 50 to 125: most days can be worked, not all.
        let share = c.workable_share[0];
        assert!((0.6..0.95).contains(&share), "workable share {share:.2}");
        // Early in a season the expected harvest is an average year's; at its end, what its water
        // allows.
        let usual = c.season_need_mm[0];
        assert!(
            (150.0..700.0).contains(&usual),
            "a season's need {usual:.0} mm"
        );
        assert!((c.expected_crop_factor(0, 1.0, 0.5) - 1.0).abs() < 0.01);
        let end = c.expected_crop_factor(0, usual, 0.6 * usual);
        assert!((end - c.crop_factor(0, usual, 0.6 * usual)).abs() < 1e-9);
        assert!(end < 1.0);
    }

    #[test]
    fn a_month_is_as_wet_as_its_rain_against_the_usual_and_average_over_the_years() {
        let p = params();
        let c = climate(7, landscape_key("core:worldgen/river_valley"));
        let mut w = Weather::new(&p, &c, 100.0, 1100.0, 0);
        let mut ratios = Vec::new();
        for _ in 0..100 * DAYS_PER_YEAR {
            w.live(&p, &c);
            let whole = w
                .months
                .last()
                .is_some_and(|m| i64::from(m.days) == MONTH_LENGTHS[usize::from(m.month)]);
            match w.last_month_wetness(&c) {
                Some(r) => {
                    assert!(whole);
                    ratios.push(r);
                }
                None => assert!(!whole),
            }
        }
        assert_eq!(ratios.len(), 1200);
        let mean = ratios.iter().sum::<f64>() / ratios.len() as f64;
        assert!((mean - 1.0).abs() < 0.05, "mean {mean:.3}");
        let wet = ratios.iter().filter(|&&r| r > 2.0).count();
        let dry = ratios.iter().filter(|&&r| r < 0.25).count();
        assert!(
            wet > 0 && dry > 0 && wet + dry < 240,
            "{wet} months above twice the usual, {dry} below a quarter"
        );
    }

    #[test]
    fn hargreaves_gives_summer_and_winter_demand_of_the_right_size() {
        // FAO-56: humid conditions at 15-25 °C, 3-4 mm a day (research 03-02 §2.1).
        let july = hargreaves_mm(19.0, 12.0, extraterrestrial_radiation(48.0, 196));
        let january = hargreaves_mm(-1.0, 6.0, extraterrestrial_radiation(48.0, 15));
        assert!((3.0..=5.0).contains(&july), "July {july:.2} mm");
        assert!(january < 0.6, "January {january:.2} mm");
        // Polar night has no sun.
        assert_eq!(extraterrestrial_radiation(80.0, 355), 0.0);
    }

    #[test]
    fn the_root_zone_holds_what_it_can_and_stress_begins_past_the_easy_water() {
        let p = params();
        let mut water = 100.0;
        // Rain beyond what it holds drains away.
        root_zone_day(&mut water, 30.0, 0.0, &p);
        assert_eq!(water, 100.0);
        // A crop draws freely until 55 mm are used, then less as it dries.
        assert_eq!(ease(50.0, 100.0, 0.55), 1.0);
        assert!((ease(30.0, 100.0, 0.55) - 30.0 / 45.0).abs() < 1e-12);
        let used = root_zone_day(&mut water, 0.0, 5.0, &p);
        assert_eq!(used, 5.0);
        let mut dry = 9.0;
        assert!((root_zone_day(&mut dry, 0.0, 5.0, &p) - 1.0).abs() < 1e-12);
        // The crop curve: flat, rising, flat, falling.
        let cw = CropWater {
            kc: [0.4, 1.15, 0.4],
            kc_days: [30, 30, 40, 20],
            ky: 1.15,
            grow_days: 120,
            typical_sowing: 95,
            window: (50, 125),
        };
        assert_eq!(cw.kc_on(0), 0.4);
        assert!((cw.kc_on(45) - 0.775).abs() < 1e-12);
        assert_eq!(cw.kc_on(80), 1.15);
        assert!((cw.kc_on(119) - (1.15 - 0.75 * 19.0 / 20.0)).abs() < 1e-12);
        // Ky: a fifth of the need unmet costs 23 % of the yield (08-02 §7.2).
        assert!((cw.raw_factor(100.0, 80.0) - 0.77).abs() < 1e-12);
    }

    #[test]
    fn months_winters_and_years_stand_out_about_as_seldom_as_measured() {
        let p = params();
        let c = climate(7, landscape_key("core:worldgen/river_valley"));
        let mut w = Weather::new(&p, &c, 100.0, 1100.0, 0);
        let mut notes = Vec::new();
        for day in 0..500 * DAYS_PER_YEAR {
            w.live(&p, &c);
            let found = w.notes(&p, &c);
            // Only the first of a month, the month before whole, has anything to note.
            if !MONTH_STARTS[..12].contains(&day_of_year(day + 1)) {
                assert!(found.is_empty(), "day {day}: {found:?}");
            }
            notes.extend(found);
        }
        let count = |f: u32| notes.iter().filter(|n| n.flags & f != 0).count();
        let not_months = stood_out::YEAR | stood_out::LONG_WINTER | stood_out::MILD_WINTER;
        let months = notes.iter().filter(|n| n.flags & not_months == 0).count();
        let years = count(stood_out::YEAR);
        let winters = count(stood_out::LONG_WINTER) + count(stood_out::MILD_WINTER);
        // About one month in eleven, one year in six and one winter in seven stand out.
        assert!((350..=750).contains(&months), "{months} months of 6,000");
        assert!((50..=120).contains(&years), "{years} years of 500");
        assert!((40..=110).contains(&winters), "{winters} winters of 499");
        for f in [
            stood_out::WET,
            stood_out::DRY,
            stood_out::COLD,
            stood_out::WARM,
            stood_out::LONG_WINTER,
            stood_out::MILD_WINTER,
        ] {
            assert!(count(f) > 0, "flag {f}");
        }
        for n in &notes {
            assert!(
                n.words.ends_with('.') && n.words.contains(" the valley floor"),
                "{}",
                n.words
            );
        }
    }

    #[test]
    fn a_note_says_what_stood_out_against_the_usual() {
        let p = params();
        let mut c = climate(7, landscape_key("core:worldgen/river_valley"));
        c.month_precip_mm = [80.0; 12];
        // A winter usually has snow lying on 30 days.
        c.month_snow_days = [10.0, 8.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 2.0, 8.0];
        let month = |year: i64, month: u8, precip: f32, mean: f64, snow: u8| {
            let days = MONTH_LENGTHS[usize::from(month)] as u8;
            MonthRecord {
                year,
                month,
                days,
                precip_mm: precip,
                temp_sum_c: (mean * f64::from(days)) as f32,
                snow_days: snow,
                ..MonthRecord::default()
            }
        };
        let usual = |m: u8| p.mean_c[usize::from(m)];
        // October's normal is 9.5 °C.
        let n = month_note(&month(3, 9, 168.0, 3.5, 0), &p, &c).expect("stands out");
        assert_eq!(n.flags, stood_out::WET | stood_out::COLD);
        assert_eq!(
            n.words,
            "October was wet and cold on the valley floor: 168 mm fell, 2.1 times what October \
             usually brings; a mean of 3.5 °C, 6.0 °C below its usual."
        );
        // July's is 19 °C.
        let n = month_note(&month(3, 6, 0.0, 22.5, 0), &p, &c).expect("stands out");
        assert_eq!(n.flags, stood_out::DRY | stood_out::WARM);
        assert_eq!(
            n.words,
            "July was dry and warm on the valley floor: nothing fell, where July usually brings \
             80 mm; a mean of 22.5 °C, 3.5 °C above its usual."
        );
        let n = month_note(&month(3, 1, 160.0, usual(1), 0), &p, &c).expect("stands out");
        assert_eq!(
            n.words,
            "February was wet on the valley floor: 160 mm fell, twice what February usually \
             brings."
        );
        assert_eq!(month_note(&month(3, 4, 100.0, 15.0, 0), &p, &c), None);
        // A whole year, each month of it ordinary, ends dry; a year begun in March has no note.
        let mut w = Weather::new(&p, &c, 100.0, 1100.0, 0);
        w.months = (0..12).map(|m| month(4, m, 48.0, usual(m), 0)).collect();
        assert_eq!(
            w.notes(&p, &c),
            vec![WeatherNote {
                flags: stood_out::YEAR | stood_out::DRY,
                words: "Year 4 was dry on the valley floor: 576 mm fell, 60% of what a year \
                        usually brings."
                    .to_owned(),
            }]
        );
        w.months.drain(..2);
        assert!(w.notes(&p, &c).is_empty());
        // A winter from October to April, noted on the first of May.
        let winter = [(4, 9), (4, 10), (4, 11), (5, 0), (5, 1), (5, 2), (5, 3)];
        let lying = |snow: [u8; 7]| -> Vec<MonthRecord> {
            winter
                .iter()
                .zip(snow)
                .map(|(&(y, m), s)| month(y, m, 80.0, usual(m), s))
                .collect()
        };
        w.months = lying([0, 10, 31, 31, 28, 20, 0]);
        assert_eq!(
            w.notes(&p, &c),
            vec![WeatherNote {
                flags: stood_out::LONG_WINTER,
                words: "The winter was long: snow lay on the valley floor on 120 days, where a \
                        winter usually has it on 30."
                    .to_owned(),
            }]
        );
        w.months = lying([0, 0, 0, 1, 0, 0, 0]);
        let n = w.notes(&p, &c);
        assert_eq!(n.len(), 1);
        assert_eq!(n[0].flags, stood_out::MILD_WINTER);
        assert!(n[0].words.contains("on 1 day,"), "{}", n[0].words);
        w.months = lying([0; 7]);
        assert_eq!(
            w.notes(&p, &c)[0].words,
            "The winter was mild: no snow lay on the valley floor, where a winter usually has it \
             on 30 days."
        );
        // A winter within its usual says nothing, nor one whose record is not all there.
        w.months = lying([0, 2, 8, 10, 8, 2, 0]);
        assert!(w.notes(&p, &c).is_empty());
        w.months = lying([0, 10, 31, 31, 28, 20, 0]);
        w.months.remove(0);
        assert!(w.notes(&p, &c).is_empty());
    }

    #[test]
    fn a_month_has_one_storm_for_the_whole_world_and_steep_roofs_shed_snow() {
        let p = params();
        let key = landscape_key("core:worldgen/river_valley");
        let (c, other_seed, coast) = (
            climate(7, key),
            climate(8, key),
            climate(7, landscape_key("core:worldgen/coast")),
        );
        let mut loads = Vec::new();
        for year in 1..=100 {
            for month in 0..12 {
                let (day, pa) = c.storm(&p, year, month);
                assert!((1..=28).contains(&day), "{day}");
                assert!(pa > 0.0);
                // The same storm whenever it is asked for, and a world's own.
                assert_eq!(c.storm(&p, year, month), (day, pa));
                assert_eq!(climate(7, key).storm(&p, year, month), (day, pa));
                loads.push(pa);
            }
        }
        assert_ne!(c.storm(&p, 3, 4), other_seed.storm(&p, 3, 4));
        assert_ne!(c.storm(&p, 3, 4), coast.storm(&p, 3, 4));
        loads.sort_by(f64::total_cmp);
        let median = loads[loads.len() / 2];
        assert!((median - 250.0).abs() < 25.0, "{median}");
        // One month in twenty above about 0.7 kPa (the stand-in's figures).
        let over = loads.iter().filter(|&&l| l > 700.0).count() as f64 / loads.len() as f64;
        assert!((0.03..0.08).contains(&over), "{over}");
        // A roof keeps less of the snow the steeper it is.
        assert_eq!(p.roof_snow_share_at(20.0), 0.8);
        assert_eq!(p.roof_snow_share_at(30.0), 0.8);
        assert!((p.roof_snow_share_at(45.0) - 0.4).abs() < 1e-12);
        assert_eq!(p.roof_snow_share_at(60.0), 0.0);
        assert_eq!(p.roof_snow_share_at(75.0), 0.0);
    }

    #[test]
    fn bankfull_is_the_peak_flow_most_years_reach() {
        let water = crate::WaterParams::default();
        let days = DAYS_PER_YEAR as usize;
        // An even surplus: the rivers never rise above their mean.
        let even = vec![2.0; 10 * days];
        assert!((bankfull_flow_factor(&even, 2.0, &water) - 1.0).abs() < 1e-9);
        // One storm a year of 20 to 92 mm, dry between: bankfull is well above the mean.
        let storms = |scale: f64| {
            let mut s = vec![0.0; 10 * days];
            for y in 0..10 {
                s[y * days + 100] = scale * (20.0 + 8.0 * y as f64);
            }
            s
        };
        let flows = storms(1.0);
        let mean = flows.iter().sum::<f64>() / flows.len() as f64;
        let bf = bankfull_flow_factor(&flows, mean, &water);
        assert!(bf > 1.5, "{bf}");
        let wetter = storms(2.0);
        let wetter_mean = wetter.iter().sum::<f64>() / wetter.len() as f64;
        // The same storms, twice the size, against twice the mean: the same factor.
        assert!((bankfull_flow_factor(&wetter, wetter_mean, &water) - bf).abs() < 1e-9);
        // The landscape's own climatology finds a bankfull above the mean.
        let c = climate(1, 1);
        assert!(c.bankfull_flow_factor > 1.0, "{}", c.bankfull_flow_factor);
    }
}
