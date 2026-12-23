//! Boundary payloads built from a world (ADR-0001): the world and clock tables of a `Snapshot`,
//! and the `Response` bodies of raster and hydrography queries. People, settlements, trips and
//! the chronicle are in [`people`]; fields in [`fields`]; markets in [`markets`]; workshops in
//! [`firms`]; property regimes and wealth in [`wealth`].
//!
//! Rasters are served at power-of-two downsampling levels, so a client can show a whole 2048² map
//! without moving 16 MB. Level `L` has `ceil(side / 2^L)` cells per side, each summarising the
//! `2^L × 2^L` block of map cells it covers:
//!
//! | Layer | Format | Summary of a block |
//! |---|---|---|
//! | Elevation | U16; `value = raw · scale + offset` over the map's elevation range | mean |
//!
//! Elevation is the ground in use: the generated bed plus what earthworks have done to it (wire
//! 1.20; ADR-0010 §3). Water, drainage area and lake ids stay as generated.
//! | Water | U8 water class | most common class (ties go to the wetter class) |
//! | DrainageArea | F32, m² | maximum |
//! | LakeId | U32 | most common id (ties go to the higher id) |
//! | FloodDepth | F32, m | maximum current flood depth |
//! | Woodland | U8 scaled by 1/255 | share of cells that are dry woodland habitat |

use std::fmt;

use civ_land::earth::GroundDelta;
use civ_schema::flatbuffers::{FlatBufferBuilder, WIPOffset};
use civ_schema::wire;
use civ_world::{MapStats, WorldMap};

use crate::Sim;

pub mod buildings;
pub mod coverage;
pub mod crossings;
pub mod deposits;
pub mod earthworks;
pub mod fields;
pub mod firms;
pub mod government;
pub mod incidents;
pub mod knowledge;
pub mod land;
pub mod markets;
pub mod order;
pub mod paths;
pub mod people;
pub mod plans;
pub mod sickness;
pub mod standing;
pub mod traffic;
pub mod vehicles;
pub mod water;
pub mod ways;
pub mod wealth;
pub mod weather;
pub mod word;

/// Largest region one raster query may ask for, in cells of its level.
pub const MAX_QUERY_CELLS: u64 = 1024 * 1024;
/// Coarsest downsampling level.
pub const MAX_LEVEL: u8 = 12;
/// Largest polyline simplification tolerance, metres.
pub const MAX_TOLERANCE_M: f32 = 1000.0;

/// A raster query, as decoded from `GetRaster`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RasterQuery {
    /// Which raster.
    pub layer: wire::RasterLayer,
    /// Downsampling level.
    pub level: u8,
    /// Region, in cells of the level.
    pub x0: u32,
    /// Region, in cells of the level.
    pub y0: u32,
    /// Region, in cells of the level.
    pub width: u32,
    /// Region, in cells of the level.
    pub height: u32,
}

impl RasterQuery {
    /// The query a `GetRaster` table asks.
    pub fn from_wire(q: &wire::GetRaster<'_>) -> Self {
        RasterQuery {
            layer: q.layer(),
            level: q.level(),
            x0: q.x0(),
            y0: q.y0(),
            width: q.width(),
            height: q.height(),
        }
    }
}

/// Why a query could not be answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueryError(pub String);

impl fmt::Display for QueryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for QueryError {}

/// The `WorldInfo` table of a snapshot.
pub fn world_info<'a>(
    fbb: &mut FlatBufferBuilder<'a>,
    sim: &Sim,
) -> WIPOffset<wire::WorldInfo<'a>> {
    let (meta, map, stats) = (sim.meta(), sim.map(), sim.stats());
    let world_id = fbb.create_string(&meta.world_id_hex());
    let name = fbb.create_string(&meta.name);
    let preset_id = fbb.create_string(&meta.preset_id);
    let regime_id = fbb.create_string(&sim.regime().id);
    let regime_name = fbb.create_string(&sim.regime().name);
    wire::WorldInfo::create(
        fbb,
        &wire::WorldInfoArgs {
            world_id: Some(world_id),
            name: Some(name),
            seed: meta.seed,
            preset_id: Some(preset_id),
            width: map.width,
            height: map.height,
            cell_size_m: map.cell_size_m,
            sea_level_m: map.sea_level_m,
            min_elevation_m: stats.min_elevation_m,
            max_elevation_m: stats.max_elevation_m,
            generator_version: meta.generator_version,
            lakes: stats.lakes,
            reaches: stats.reaches,
            river_length_km: stats.river_length_km,
            max_discharge_m3s: stats.max_discharge_m3s,
            gentle_land_fraction: stats.gentle_land_fraction,
            land_fraction: stats.land_fraction,
            ocean_fraction: stats.ocean_fraction,
            generation: sim.generation(),
            content_changed: sim.content_changed(),
            created_unix_ms: meta.created_unix_ms,
            regime_id: Some(regime_id),
            regime_name: Some(regime_name),
        },
    )
}

/// The `Clock` table of a snapshot.
pub fn clock<'a>(fbb: &mut FlatBufferBuilder<'a>, sim: &Sim) -> WIPOffset<wire::Clock<'a>> {
    let date = sim.date();
    let season = fbb.create_string(date.season().name());
    let weather = weather::day_weather(fbb, sim);
    let latitude = sim.rules().people.latitude_deg;
    let day = civ_land::day_of_year(sim.now().day_index());
    let (declination, sunrise, sunset) = civ_agents::needs::solar_day(latitude, day);
    let sun = wire::SolarDay::create(
        fbb,
        &wire::SolarDayArgs {
            latitude_deg: latitude as f32,
            declination_deg: declination.to_degrees() as f32,
            sunrise_minute: sunrise as u16,
            sunset_minute: sunset as u16,
        },
    );
    wire::Clock::create(
        fbb,
        &wire::ClockArgs {
            minute: sim.now().minutes(),
            year: date.year,
            month: date.month,
            day: date.day,
            hour: date.hour,
            minute_of_hour: date.minute,
            season: Some(season),
            paused: sim.paused(),
            speed: sim.speed(),
            mode: match sim.mode() {
                crate::Mode::Detailed => wire::ClockMode::Detailed,
                crate::Mode::Accelerated => wire::ClockMode::Accelerated,
            },
            weather: Some(weather),
            sun: Some(sun),
            resolution_by_focus: sim.focus_policy().is_some(),
            lit_homes: sim.people().lit_homes(
                &sim.rules().catalog,
                &sim.rules().people,
                &sim.land.gas,
                sim.now(),
            ) as u32,
            first_lamp_minute: sim
                .people()
                .order
                .lamp_first_lit
                .map_or(-1, |t| t.minutes()),
        },
    )
}

/// Cells per side of the map at a downsampling level.
pub fn level_size(map: &WorldMap, level: u8) -> (u32, u32) {
    let block = 1u32 << level.min(MAX_LEVEL);
    (map.width.div_ceil(block), map.height.div_ceil(block))
}

/// A `Response` holding a raster region, clipped to the map. `stats` gives the elevation range
/// that elevation is quantised over, so tiles of one map share a scale; elevation adds `ground`,
/// what earthworks have done to the generated bed.
pub fn raster_response(
    map: &WorldMap,
    ground: &GroundDelta,
    stats: &MapStats,
    flood_depths: &[f32],
    query: &RasterQuery,
) -> Result<Vec<u8>, QueryError> {
    raster_with_habitat(map, ground, stats, flood_depths, query, None)
}

/// Current mass per hectare in the patches intersecting a square around the observer.
pub fn wild_stocks_response(
    sim: &Sim,
    centre: (f32, f32),
    radius_m: f32,
    ids: &[String],
) -> Result<Vec<u8>, QueryError> {
    let land = sim.land();
    let grid = &land.patches;
    let (x, y) = centre;
    if !x.is_finite()
        || !y.is_finite()
        || !(0.0..=256.0).contains(&radius_m)
        || x < 0.0
        || y < 0.0
        || x > sim.map().width as f32 * grid.cell_size_m
        || y > sim.map().height as f32 * grid.cell_size_m
        || ids.is_empty()
        || ids.len() > 8
    {
        return Err(QueryError(
            "invalid local stock region or resource count".into(),
        ));
    }
    let first = grid.of_point(x - radius_m, y - radius_m) as u32;
    let last = grid.of_point(x + radius_m, y + radius_m) as u32;
    let (x0, y0) = (first % grid.cols, first / grid.cols);
    let (width, height) = (last % grid.cols + 1 - x0, last / grid.cols + 1 - y0);
    if u64::from(width) * u64::from(height) * ids.len() as u64 > MAX_QUERY_CELLS {
        return Err(QueryError("too many wild stock samples".into()));
    }
    let mut fbb = FlatBufferBuilder::new();
    let mut layers = Vec::new();
    for (r, resource) in sim.rules().land.resources.iter().enumerate() {
        if !ids.contains(&resource.id) {
            continue;
        }
        let kg_per_unit_ha = resource.unit_kg / grid.area_ha();
        let mut samples = Vec::with_capacity((width * height) as usize);
        for row in y0..y0 + height {
            let start = (row * grid.cols + x0) as usize;
            samples.extend(
                land.stocks[r][start..start + width as usize]
                    .iter()
                    .map(|&units| (f64::from(units) * kg_per_unit_ha) as f32),
            );
        }
        let resource_id = fbb.create_string(&resource.id);
        let kg_per_ha = fbb.create_vector(&samples);
        layers.push(wire::PatchStock::create(
            &mut fbb,
            &wire::PatchStockArgs {
                resource_id: Some(resource_id),
                kg_per_ha: Some(kg_per_ha),
            },
        ));
    }
    let layers = fbb.create_vector(&layers);
    let body = wire::WildStocks::create(
        &mut fbb,
        &wire::WildStocksArgs {
            x0,
            y0,
            width,
            height,
            patch_side_m: grid.side_m(),
            minute: sim.now().minutes(),
            layers: Some(layers),
        },
    );
    Ok(response(fbb, wire::ResponseBody::WildStocks, body))
}

/// Raster queries including baseline woodland from saved habitat classes.
/// Field clearance and buildings are separate land-use overlays, not changes to habitat.
pub fn environment_raster_response(sim: &Sim, query: &RasterQuery) -> Result<Vec<u8>, QueryError> {
    raster_with_habitat(
        sim.map(),
        &sim.land().ground,
        sim.stats(),
        &sim.land().flood_depths,
        query,
        Some((&sim.land().patches, &sim.rules().land)),
    )
}

fn raster_with_habitat(
    map: &WorldMap,
    ground: &GroundDelta,
    stats: &MapStats,
    flood_depths: &[f32],
    query: &RasterQuery,
    habitat: Option<(&civ_land::Patches, &civ_land::LandParams)>,
) -> Result<Vec<u8>, QueryError> {
    if query.level > MAX_LEVEL {
        return Err(QueryError(format!(
            "level {} is coarser than the coarsest, {MAX_LEVEL}",
            query.level
        )));
    }
    let (lw, lh) = level_size(map, query.level);
    if query.width == 0 || query.height == 0 || query.x0 >= lw || query.y0 >= lh {
        return Err(QueryError(format!(
            "region {}×{} at ({}, {}) is outside the {lw}×{lh} map at level {}",
            query.width, query.height, query.x0, query.y0, query.level
        )));
    }
    let (w, h) = (
        query.width.min(lw - query.x0),
        query.height.min(lh - query.y0),
    );
    if u64::from(w) * u64::from(h) > MAX_QUERY_CELLS {
        return Err(QueryError(format!(
            "region {w}×{h} is larger than {MAX_QUERY_CELLS} cells; ask for tiles"
        )));
    }

    let block = 1usize << query.level;
    let (mw, mh) = (map.width as usize, map.height as usize);
    // The map cells under output cell (x, y) of the region.
    let cells = |x: u32, y: u32| {
        let bx = (query.x0 + x) as usize * block;
        let by = (query.y0 + y) as usize * block;
        (bx..(bx + block).min(mw), by..(by + block).min(mh))
    };
    let mut data = Vec::new();
    let (format, scale, offset) = match query.layer {
        wire::RasterLayer::Elevation => {
            let offset = stats.min_elevation_m;
            let range = stats.max_elevation_m - stats.min_elevation_m;
            let scale = if range > 0.0 { range / 65535.0 } else { 1.0 };
            data.reserve(w as usize * h as usize * 2);
            // The changes under the region, in map cells, if earthworks have touched it.
            let (cx0, cy0) = (query.x0 as usize * block, query.y0 as usize * block);
            let (cw, ch) = (
                ((query.x0 + w) as usize * block).min(mw) - cx0,
                ((query.y0 + h) as usize * block).min(mh) - cy0,
            );
            let changes = ground.region((cx0 as u32, cy0 as u32), (cw as u32, ch as u32));
            for y in 0..h {
                for x in 0..w {
                    let (xs, ys) = cells(x, y);
                    let count = (xs.len() * ys.len()) as f64;
                    let mut sum = 0.0f64;
                    for yy in ys {
                        for &z in &map.elevation[yy * mw + xs.start..yy * mw + xs.end] {
                            sum += f64::from(z);
                        }
                        if let Some(dz) = &changes {
                            let row = (yy - cy0) * cw;
                            for &d in &dz[row + xs.start - cx0..row + xs.end - cx0] {
                                sum += f64::from(d);
                            }
                        }
                    }
                    let mean = (sum / count) as f32;
                    let raw = ((mean - offset) / scale).round().clamp(0.0, 65535.0) as u16;
                    data.extend_from_slice(&raw.to_le_bytes());
                }
            }
            (wire::RasterFormat::U16, scale, offset)
        }
        wire::RasterLayer::Water => {
            data.reserve(w as usize * h as usize);
            for y in 0..h {
                for x in 0..w {
                    let (xs, ys) = cells(x, y);
                    let mut counts = [0u32; 4];
                    for yy in ys {
                        for &c in &map.water[yy * mw + xs.start..yy * mw + xs.end] {
                            counts[usize::from(c.min(3))] += 1;
                        }
                    }
                    let mut best = 0u8;
                    for class in 1..4u8 {
                        if counts[usize::from(class)] >= counts[usize::from(best)] {
                            best = class;
                        }
                    }
                    data.push(best);
                }
            }
            (wire::RasterFormat::U8, 1.0, 0.0)
        }
        wire::RasterLayer::DrainageArea => {
            data.reserve(w as usize * h as usize * 4);
            for y in 0..h {
                for x in 0..w {
                    let (xs, ys) = cells(x, y);
                    let mut max = 0.0f32;
                    for yy in ys {
                        for &a in &map.drainage_area_m2[yy * mw + xs.start..yy * mw + xs.end] {
                            max = max.max(a);
                        }
                    }
                    data.extend_from_slice(&max.to_le_bytes());
                }
            }
            (wire::RasterFormat::F32, 1.0, 0.0)
        }
        wire::RasterLayer::LakeId => {
            data.reserve(w as usize * h as usize * 4);
            let mut counts: Vec<(u32, u32)> = Vec::new();
            for y in 0..h {
                for x in 0..w {
                    let (xs, ys) = cells(x, y);
                    counts.clear();
                    for yy in ys {
                        for &id in &map.lake_id[yy * mw + xs.start..yy * mw + xs.end] {
                            match counts.iter_mut().find(|(v, _)| *v == id) {
                                Some((_, n)) => *n += 1,
                                None => counts.push((id, 1)),
                            }
                        }
                    }
                    counts.sort_unstable();
                    let mut best = (0u32, 0u32);
                    for &(id, n) in &counts {
                        if n >= best.1 {
                            best = (id, n);
                        }
                    }
                    data.extend_from_slice(&best.0.to_le_bytes());
                }
            }
            (wire::RasterFormat::U32, 1.0, 0.0)
        }
        wire::RasterLayer::FloodDepth => {
            data.reserve(w as usize * h as usize * 4);
            for y in 0..h {
                for x in 0..w {
                    let (xs, ys) = cells(x, y);
                    let mut max = 0.0f32;
                    for yy in ys {
                        let row = yy * mw;
                        if row < flood_depths.len() {
                            let end = (row + xs.end).min(flood_depths.len());
                            let start = (row + xs.start).min(end);
                            for &d in &flood_depths[start..end] {
                                max = max.max(d);
                            }
                        }
                    }
                    data.extend_from_slice(&max.to_le_bytes());
                }
            }
            (wire::RasterFormat::F32, 1.0, 0.0)
        }
        wire::RasterLayer::Woodland => {
            let (patches, params) =
                habitat.ok_or_else(|| QueryError("woodland requires saved habitat data".into()))?;
            data.reserve(w as usize * h as usize);
            for y in 0..h {
                for x in 0..w {
                    let (xs, ys) = cells(x, y);
                    let total = xs.len() * ys.len();
                    let mut wooded = 0usize;
                    for yy in ys {
                        for xx in xs.clone() {
                            let cell = yy * mw + xx;
                            let patch = patches.of_cell(cell, map.width);
                            let rule = &params.habitats[usize::from(patches.class[patch])];
                            if map.water[cell] == 0 && rule.clear_h_per_ha > 0.0 {
                                wooded += 1;
                            }
                        }
                    }
                    data.push(((wooded * 255 + total / 2) / total) as u8);
                }
            }
            (wire::RasterFormat::U8, 1.0 / 255.0, 0.0)
        }
        other => {
            return Err(QueryError(format!(
                "raster layer {} does not exist",
                other.0
            )));
        }
    };

    let mut fbb = FlatBufferBuilder::with_capacity(data.len() + 256);
    let data = fbb.create_vector(&data);
    let tile = wire::RasterTile::create(
        &mut fbb,
        &wire::RasterTileArgs {
            layer: query.layer,
            level: query.level,
            x0: query.x0,
            y0: query.y0,
            width: w,
            height: h,
            format,
            scale,
            offset,
            data: Some(data),
            full_width: lw,
            full_height: lh,
        },
    );
    Ok(response(fbb, wire::ResponseBody::RasterTile, tile))
}

/// A `Response` holding the rivers and lakes. Reach polylines run downstream through cell
/// centres, in metres from the map's north-west corner, simplified to within `tolerance_m`.
/// Channel stage and current use today's flow and existing boating hydraulics.
pub fn hydrography_response(sim: &Sim, tolerance_m: f32) -> Vec<u8> {
    let map = sim.map();
    let land = sim.land();
    let currents: std::collections::BTreeMap<_, _> = land
        .floodplain
        .reaches
        .iter()
        .map(|hyd| {
            let q = land
                .reach_discharges
                .get(hyd.reach_id as usize)
                .copied()
                .map_or(hyd.mean_discharge_m3s, f64::from);
            (
                hyd.reach_id,
                (
                    hyd.stage(q) as f32,
                    civ_land::boating::velocity(hyd, q) as f32,
                ),
            )
        })
        .collect();
    let tolerance = if tolerance_m.is_finite() {
        tolerance_m.clamp(0.0, MAX_TOLERANCE_M)
    } else {
        0.0
    };
    let mut fbb = FlatBufferBuilder::new();
    let reaches: Vec<_> = map
        .reaches
        .iter()
        .map(|reach| {
            let centres = map.reach_polyline(reach, tolerance);
            let bank_offsets = if tolerance == 0.0 {
                let banks: Vec<_> = civ_world::channels::sections(&centres, reach.width_m)
                    .iter()
                    .map(|s| wire::Vec2::new(s.half_span_m.0, s.half_span_m.1))
                    .collect();
                Some(fbb.create_vector(&banks))
            } else {
                None
            };
            let points: Vec<wire::Vec2> = centres
                .iter()
                .map(|&(x, y)| wire::Vec2::new(x, y))
                .collect();
            let points = fbb.create_vector(&points);
            wire::Reach::create(
                &mut fbb,
                &wire::ReachArgs {
                    id: reach.id,
                    order: reach.order,
                    discharge_m3s: reach.discharge_m3s,
                    width_m: reach.width_m,
                    downstream: reach
                        .downstream
                        .and_then(|d| i32::try_from(d).ok())
                        .unwrap_or(-1),
                    points: Some(points),
                    stage_m: currents.get(&reach.id).map_or(-1.0, |state| state.0),
                    bank_offsets,
                    velocity_m_s: currents.get(&reach.id).map_or(-1.0, |state| state.1),
                },
            )
        })
        .collect();
    let reaches = fbb.create_vector(&reaches);
    let lakes: Vec<_> = map
        .lakes
        .iter()
        .map(|lake| {
            let centroid = wire::Vec2::new(lake.centroid_m.0, lake.centroid_m.1);
            wire::LakeInfo::create(
                &mut fbb,
                &wire::LakeInfoArgs {
                    id: lake.id,
                    level_m: lake.level_m,
                    area_m2: lake.area_m2 as f32,
                    closed: lake.closed,
                    centroid: Some(&centroid),
                },
            )
        })
        .collect();
    let lakes = fbb.create_vector(&lakes);
    let body = wire::Hydrography::create(
        &mut fbb,
        &wire::HydrographyArgs {
            reaches: Some(reaches),
            lakes: Some(lakes),
        },
    );
    response(fbb, wire::ResponseBody::Hydrography, body)
}

/// Finishes a `Response` around a body table.
fn response<T>(
    mut fbb: FlatBufferBuilder<'_>,
    body_type: wire::ResponseBody,
    body: WIPOffset<T>,
) -> Vec<u8> {
    let root = wire::Response::create(
        &mut fbb,
        &wire::ResponseArgs {
            body_type,
            body: Some(body.as_union_value()),
        },
    );
    fbb.finish(root, None);
    fbb.finished_data().to_vec()
}
