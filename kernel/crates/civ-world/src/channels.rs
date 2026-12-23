//! Channel banks and the grid cells their surface occupies. No flow is simulated here.

use crate::RiverReach;

/// A channel cross-section in world metres, with banks at centre ± half-span.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChannelSection {
    pub centre_m: (f32, f32),
    pub half_span_m: (f32, f32),
}

type Point = (f64, f64);

fn normal(a: Point, b: Point) -> Point {
    let (x, y) = (b.0 - a.0, b.1 - a.1);
    let length = x.hypot(y);
    if length > 0.0 {
        (-y / length, x / length)
    } else {
        (0.0, 0.0)
    }
}

/// Shared bank corners, with miters limited to twice the half-width at sharp bends.
pub fn sections(points: &[(f32, f32)], width_m: f32) -> Vec<ChannelSection> {
    if !width_m.is_finite()
        || width_m <= 0.0
        || points.iter().any(|p| !p.0.is_finite() || !p.1.is_finite())
    {
        return Vec::new();
    }
    let mut points: Vec<Point> = points
        .iter()
        .map(|&(x, y)| (f64::from(x), f64::from(y)))
        .collect();
    points.dedup();
    if points.len() < 2 {
        return Vec::new();
    }
    let half = f64::from(width_m) * 0.5;
    points
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            let incoming = normal(points[i.saturating_sub(1)], p);
            let outgoing = normal(p, points[(i + 1).min(points.len() - 1)]);
            let span = if i == 0 {
                (outgoing.0 * half, outgoing.1 * half)
            } else if i + 1 == points.len() {
                (incoming.0 * half, incoming.1 * half)
            } else {
                let sum = (incoming.0 + outgoing.0, incoming.1 + outgoing.1);
                let length = sum.0.hypot(sum.1);
                let miter = if length > 1e-10 {
                    (sum.0 / length, sum.1 / length)
                } else {
                    outgoing
                };
                let scale = half / (miter.0 * outgoing.0 + miter.1 * outgoing.1).max(0.5);
                (miter.0 * scale, miter.1 * scale)
            };
            ChannelSection {
                centre_m: (p.0 as f32, p.1 as f32),
                half_span_m: (span.0 as f32, span.1 as f32),
            }
        })
        .collect()
}

fn bank(section: ChannelSection, sign: f64) -> Point {
    (
        f64::from(section.centre_m.0) + sign * f64::from(section.half_span_m.0),
        f64::from(section.centre_m.1) + sign * f64::from(section.half_span_m.1),
    )
}

// Strict separating axes exclude edge-only contact. Each included cell contains water area.
fn triangle_meets_cell(triangle: [Point; 3], min: Point, max: Point) -> bool {
    let [a, b, c] = triangle;
    if ((b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)).abs() < 1e-10 {
        return false;
    }
    let corners = [min, (min.0, max.1), max, (max.0, min.1)];
    for axis in [
        (1.0, 0.0),
        (0.0, 1.0),
        (a.1 - b.1, b.0 - a.0),
        (b.1 - c.1, c.0 - b.0),
        (c.1 - a.1, a.0 - c.0),
    ] {
        let project = |p: Point| p.0 * axis.0 + p.1 * axis.1;
        let lo = triangle
            .iter()
            .map(|&p| project(p))
            .fold(f64::INFINITY, f64::min);
        let hi = triangle
            .iter()
            .map(|&p| project(p))
            .fold(f64::NEG_INFINITY, f64::max);
        let cell_lo = corners
            .iter()
            .map(|&p| project(p))
            .fold(f64::INFINITY, f64::min);
        let cell_hi = corners
            .iter()
            .map(|&p| project(p))
            .fold(f64::NEG_INFINITY, f64::max);
        if hi <= cell_lo + 1e-9 || cell_hi <= lo + 1e-9 {
            return false;
        }
    }
    true
}

/// Reach owning each channel cell, or `u32::MAX`. Overlaps use the greatest mean flow.
/// Callers retain lake/ocean classes. This function does not mutate or reinterpret saves.
pub fn owner_grid(width: u32, height: u32, cell_size_m: f32, reaches: &[RiverReach]) -> Vec<u32> {
    let mut owners = vec![u32::MAX; width as usize * height as usize];
    if width == 0 || height == 0 || !cell_size_m.is_finite() || cell_size_m <= 0.0 {
        return owners;
    }
    let cell = f64::from(cell_size_m);
    for (id, reach) in reaches.iter().enumerate() {
        let mut assign = |index: usize| {
            if index >= owners.len() {
                return;
            }
            let old = owners[index];
            if old == u32::MAX || reach.discharge_m3s > reaches[old as usize].discharge_m3s {
                owners[index] = id as u32;
            }
        };
        // A one-cell source still has a water classification even without a drawable segment.
        for &c in &reach.cells {
            assign(c as usize);
        }
        let points: Vec<_> = reach
            .cells
            .iter()
            .filter(|&&c| (c as usize) < width as usize * height as usize)
            .map(|&c| {
                (
                    ((c % width) as f32 + 0.5) * cell_size_m,
                    ((c / width) as f32 + 0.5) * cell_size_m,
                )
            })
            .collect();
        for pair in sections(&points, reach.width_m).windows(2) {
            let [a, b, c, d] = [
                bank(pair[0], -1.0),
                bank(pair[0], 1.0),
                bank(pair[1], -1.0),
                bank(pair[1], 1.0),
            ];
            for triangle in [[a, b, c], [c, b, d]] {
                let x0 = (triangle.iter().map(|p| p.0).fold(f64::INFINITY, f64::min) / cell)
                    .floor()
                    .max(0.0) as u32;
                let y0 = (triangle.iter().map(|p| p.1).fold(f64::INFINITY, f64::min) / cell)
                    .floor()
                    .max(0.0) as u32;
                let x1 = ((triangle
                    .iter()
                    .map(|p| p.0)
                    .fold(f64::NEG_INFINITY, f64::max)
                    / cell)
                    .floor()
                    .max(0.0) as u32)
                    .min(width - 1);
                let y1 = ((triangle
                    .iter()
                    .map(|p| p.1)
                    .fold(f64::NEG_INFINITY, f64::max)
                    / cell)
                    .floor()
                    .max(0.0) as u32)
                    .min(height - 1);
                for y in y0..=y1 {
                    for x in x0..=x1 {
                        if triangle_meets_cell(
                            triangle,
                            (f64::from(x) * cell, f64::from(y) * cell),
                            (f64::from(x + 1) * cell, f64::from(y + 1) * cell),
                        ) {
                            assign((y * width + x) as usize);
                        }
                    }
                }
            }
        }
    }
    owners
}

/// A straight crossing from dry bank to dry bank through a river cell.
#[derive(Clone, Debug, PartialEq)]
pub struct ChannelCrossing {
    pub banks: [u32; 2],
    /// Wet cells in order from the first bank.
    pub cells: Vec<u32>,
    /// Physical water span along the crossing, not the coarse grid's cell count.
    pub span_m: f32,
}

/// Cardinal crossings of the saved wet raster, sized against the shared channel geometry.
/// An oblique crossing includes its extra span; connected bends/tributaries are included.
pub fn crossings_at(map: &crate::WorldMap, cell: u32) -> Vec<ChannelCrossing> {
    if map.water.get(cell as usize) != Some(&crate::WATER_RIVER) {
        return Vec::new();
    }
    let w = map.width as usize;
    let h = map.height as usize;
    let size = map.cell_size_m;
    let mut out = Vec::new();
    for axis in 0..2 {
        let delta = if axis == 0 { (1, 0) } else { (0, 1) };
        let scan = |sign| {
            let mut cells = Vec::new();
            let mut at = cell as usize;
            loop {
                at = crate::grid::neighbor(w, h, at, (delta.0 * sign, delta.1 * sign))?;
                match map.water[at] {
                    crate::WATER_LAND => return Some((at as u32, cells)),
                    crate::WATER_RIVER => cells.push(at as u32),
                    _ => return None,
                }
            }
        };
        let (Some((a, mut left)), Some((b, right))) = (scan(-1), scan(1)) else {
            continue;
        };
        left.reverse();
        left.push(cell);
        left.extend(right);
        let point = |c: u32| {
            [
                ((c % map.width) as f32 + 0.5) * size,
                ((c / map.width) as f32 + 0.5) * size,
            ]
        };
        let line = f64::from(point(cell)[1 - axis]);
        let limits = [f64::from(point(a)[axis]), f64::from(point(b)[axis])];
        let mut extent = (f64::INFINITY, f64::NEG_INFINITY);
        for reach in &map.reaches {
            let points: Vec<_> = reach
                .cells
                .iter()
                .map(|&c| {
                    let p = point(c);
                    (p[0], p[1])
                })
                .collect();
            for pair in sections(&points, reach.width_m).windows(2) {
                let corners = [
                    bank(pair[0], -1.0),
                    bank(pair[0], 1.0),
                    bank(pair[1], -1.0),
                    bank(pair[1], 1.0),
                ];
                for ids in [[0, 1, 2], [2, 1, 3]] {
                    let mut cuts = Vec::new();
                    for (i, j) in [(0, 1), (1, 2), (2, 0)] {
                        let p = corners[ids[i]];
                        let q = corners[ids[j]];
                        let (p, q) = ([p.0, p.1], [q.0, q.1]);
                        let (u, v) = (p[1 - axis], q[1 - axis]);
                        if (u - v).abs() < 1e-9 {
                            if (u - line).abs() < 1e-9 {
                                cuts.extend([p[axis], q[axis]]);
                            }
                        } else if line >= u.min(v) && line <= u.max(v) {
                            cuts.push(p[axis] + (q[axis] - p[axis]) * (line - u) / (v - u));
                        }
                    }
                    let lo = cuts
                        .iter()
                        .copied()
                        .fold(f64::INFINITY, f64::min)
                        .max(limits[0]);
                    let hi = cuts
                        .iter()
                        .copied()
                        .fold(f64::NEG_INFINITY, f64::max)
                        .min(limits[1]);
                    if hi > lo {
                        extent.0 = extent.0.min(lo);
                        extent.1 = extent.1.max(hi);
                    }
                }
            }
        }
        if extent.1 > extent.0 {
            out.push(ChannelCrossing {
                banks: [a, b],
                cells: left,
                span_m: (extent.1 - extent.0) as f32,
            });
        }
    }
    out.sort_by(|a, b| a.span_m.total_cmp(&b.span_m).then(a.banks.cmp(&b.banks)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Terminus;

    fn reach(cells: Vec<u32>, width_m: f32, discharge_m3s: f32) -> RiverReach {
        RiverReach {
            id: 0,
            cells,
            downstream: None,
            terminus: Terminus::Outlet,
            order: 1,
            discharge_m3s,
            width_m,
            drainage_area_km2: 1.0,
        }
    }

    fn map_with_channel(cells: Vec<u32>, width_m: f32) -> crate::WorldMap {
        let (width, height) = (16, 16);
        let reaches = vec![reach(cells, width_m, 1.0)];
        let water = owner_grid(width, height, 8.0, &reaches)
            .iter()
            .map(|&o| {
                if o == u32::MAX {
                    crate::WATER_LAND
                } else {
                    crate::WATER_RIVER
                }
            })
            .collect();
        crate::WorldMap {
            width,
            height,
            cell_size_m: 8.0,
            sea_level_m: 0.0,
            elevation: vec![100.0; 256],
            receivers: vec![8; 256],
            water,
            lake_id: vec![0; 256],
            lakes: Vec::new(),
            reaches,
            inflows: Vec::new(),
            climate: crate::Climate {
                precipitation_mm_per_yr: 800.0,
                evapotranspiration_mm_per_yr: 500.0,
                lake_evaporation_mm_per_yr: 900.0,
            },
            drainage_area_m2: vec![64.0; 256],
        }
    }

    #[test]
    fn crossings_span_the_water_and_include_every_wet_cell() {
        let map = map_with_channel((1..15).map(|y| y * 16 + 8).collect(), 24.0);
        let crossing = &crossings_at(&map, 8 * 16 + 8)[0];
        assert_eq!(crossing.banks, [8 * 16 + 6, 8 * 16 + 10]);
        assert_eq!(crossing.cells, vec![8 * 16 + 7, 8 * 16 + 8, 8 * 16 + 9]);
        assert!((crossing.span_m - 24.0).abs() < 1e-5);
        assert!(
            crossing
                .banks
                .iter()
                .all(|&c| map.water[c as usize] == crate::WATER_LAND)
        );
    }

    #[test]
    fn a_diagonal_crossing_pays_the_oblique_span_not_the_raster_width() {
        let map = map_with_channel((1..15).map(|y| y * 16 + y).collect(), 2.0);
        let crossings = crossings_at(&map, 8 * 16 + 8);
        assert_eq!(crossings.len(), 2);
        for crossing in crossings {
            assert_eq!(crossing.cells.len(), 3);
            assert!((crossing.span_m - 2.0 * 2.0_f32.sqrt()).abs() < 1e-4);
        }
    }

    #[test]
    fn diagonal_channel_has_area_in_the_connecting_cells() {
        let owners = owner_grid(4, 4, 8.0, &[reach(vec![5, 10], 2.0, 1.0)]);
        for cell in [5, 6, 9, 10] {
            assert_eq!(
                owners[cell], 0,
                "diagonal water must not meet only at a corner"
            );
        }
        assert_eq!(owners[0], u32::MAX);
        assert_eq!(owners[15], u32::MAX);
    }

    #[test]
    fn wide_channel_covers_banks_but_not_edge_only_neighbours() {
        let owners = owner_grid(5, 5, 8.0, &[reach(vec![10, 11, 12, 13, 14], 24.0, 5.0)]);
        for x in 0..5 {
            for y in 0..5 {
                assert_eq!(
                    owners[y * 5 + x],
                    if (1..=3).contains(&y) { 0 } else { u32::MAX }
                );
            }
        }
    }

    #[test]
    fn large_flow_owns_a_confluence_independent_of_input_order() {
        let small = reach(vec![5, 10], 2.0, 1.0);
        let large = reach(vec![8, 9, 10, 11], 10.0, 20.0);
        let a = owner_grid(4, 4, 8.0, &[small.clone(), large.clone()]);
        let b = owner_grid(4, 4, 8.0, &[large, small]);
        for cell in [9, 10] {
            assert_eq!(a[cell], 1);
            assert_eq!(b[cell], 0);
        }
    }

    #[test]
    fn bend_spans_are_shared_finite_and_bounded() {
        let bend = sections(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0)], 4.0);
        assert_eq!(bend[1].half_span_m, (-2.0, 2.0));
        assert!(sections(&[(0.0, 0.0), (0.0, 0.0)], 4.0).is_empty());
        for s in sections(&[(0.0, 0.0), (10.0, 0.0), (0.0, 0.01)], 4.0) {
            assert!(s.half_span_m.0.hypot(s.half_span_m.1) <= 4.0001);
        }
    }
}
