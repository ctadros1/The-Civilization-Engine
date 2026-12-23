//! Initial channel relief within alluvial floors. This is erosional removal, not a
//! sediment budget. Width follows catchment discharge; depth/width is an authored prior.

use crate::SECONDS_PER_YEAR;
use crate::floodplain::retreat_banks;
use crate::lem::Landscape;
use crate::params::TerrainParams;
use crate::routing::stack_order;

/// Cut shallow channel bowls before final routing, basin classification and lake levels.
pub(crate) fn incise(
    ls: &mut Landscape,
    params: &TerrainParams,
    receivers: &[u32],
    area: &[f64],
    water: &[u8],
) -> usize {
    if params.channel_depth_ratio == 0.0 {
        return 0;
    }
    let order = stack_order(receivers);
    let before = ls.z.clone();
    let protected: Vec<_> = (0..before.len())
        .map(|i| ls.base[i] || before[i] <= params.sea_level_m || water[i] != crate::WATER_LAND)
        .collect();
    let mut target = before.clone();
    let mut widths = vec![0.0; before.len()];
    // Downstream first: incision must not make a new uphill step at fixed outlets,
    // retained basin floors or a change of channel width at a confluence.
    for &cell in &order {
        let i = cell as usize;
        if protected[i] || area[i] < params.channel_area_km2 * 1e6 {
            continue;
        }
        let receiver = receivers[i] as usize;
        let q = area[i] * params.runoff_m_per_yr() / SECONDS_PER_YEAR;
        widths[i] = params.channel_width_coefficient * q.sqrt();
        target[i] = (before[i] - widths[i] * params.channel_depth_ratio)
            .max(target[receiver])
            .min(before[i]);
    }
    let point = |i: usize| {
        (
            ((i % ls.w) as f64 + 0.5) * ls.cell,
            ((i / ls.w) as f64 + 0.5) * ls.cell,
        )
    };
    for i in 0..before.len() {
        if widths[i] == 0.0 || target[i] == before[i] {
            continue;
        }
        let j = receivers[i] as usize;
        let a = point(i);
        let b = point(j);
        let dx = b.0 - a.0;
        let dy = b.1 - a.1;
        let length2 = dx * dx + dy * dy;
        if length2 == 0.0 {
            continue;
        }
        let radius = widths[i].max(widths[j]) * 0.5;
        let min_x = ((a.0.min(b.0) - radius) / ls.cell).floor().max(0.0) as usize;
        let max_x = (((a.0.max(b.0) + radius) / ls.cell).floor() as usize).min(ls.w - 1);
        let min_y = ((a.1.min(b.1) - radius) / ls.cell).floor().max(0.0) as usize;
        let max_y = (((a.1.max(b.1) + radius) / ls.cell).floor() as usize).min(ls.h - 1);
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let k = y * ls.w + x;
                if protected[k] {
                    continue;
                }
                let p = point(k);
                let t = ((p.0 - a.0) * dx + (p.1 - a.1) * dy) / length2;
                // End caps would carry an upstream cut past a fixed outlet and create
                // an artificial pond. Adjacent cross-sections meet at their endpoints.
                if !(0.0..=1.0).contains(&t) {
                    continue;
                }
                let distance = (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy);
                let width = widths[i] + t * (widths[j].max(widths[i]) - widths[i]);
                let across = distance / (width * 0.5);
                if across >= 1.0 {
                    continue;
                }
                let depth = (before[i] - target[i]) * (1.0 - t) + (before[j] - target[j]) * t;
                // A broad bed and sloping shoulders; overlapping cuts take the deepest
                // envelope, never add their depths or depend on traversal order.
                let cut = depth * (1.0 - across.powi(4));
                ls.z[k] = ls.z[k].min(before[k] - cut);
            }
        }
    }
    // Reuse the existing erosion slope constraint, retaining fixed water/basin cells.
    let original_base = std::mem::replace(&mut ls.base, protected);
    retreat_banks(ls, &before, params.talus_slope);
    ls.base = original_base;
    ls.z.iter()
        .zip(&before)
        .filter(|(new, old)| new < old)
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::is_edge;

    fn cut(land: &mut Landscape, params: &TerrainParams) -> usize {
        let route = land.route();
        incise(
            land,
            params,
            &route.receivers,
            &route.area,
            &vec![crate::WATER_LAND; land.z.len()],
        )
    }

    fn valley() -> Landscape {
        let (w, h, cell) = (41, 60, 2.0);
        let mut inflow = vec![0.0; w * h];
        inflow[w + 20] = 1500e6;
        Landscape {
            w,
            h,
            cell,
            origin: (0.0, 0.0),
            z: (0..w * h)
                .map(|i| 100.0 - (i / w) as f64 * 0.1 + ((i % w) as f64 - 20.0).abs() * 0.004)
                .collect(),
            uplift: vec![0.0; w * h],
            erodibility: vec![0.0; w * h],
            base: (0..w * h).map(|i| is_edge(w, h, i)).collect(),
            inflow,
            routing_seed: 0,
            steps: 0,
            jitter: 0.0,
            endorheic_depth: 0.0,
        }
    }

    #[test]
    fn flat_valley_gains_channel_relief_without_raising_ground_or_moving_outlets() {
        let mut land = valley();
        let before = land.z.clone();
        let route = land.route();
        assert!(cut(&mut land, &TerrainParams::default()) > 0);
        let centre = 30 * land.w + 20;
        assert!(before[centre] - land.z[centre] > 1.0);
        assert!(land.z[centre + 7] - land.z[centre] > 1.0);
        assert_eq!(land.z[centre + 15], before[centre + 15]);
        for (i, &old) in before.iter().enumerate() {
            assert!(land.z[i] <= old);
            if land.base[i] {
                assert_eq!(land.z[i], old);
            }
            let j = route.receivers[i] as usize;
            if i % land.w == 20 && !land.base[i] {
                assert!(
                    land.z[i] >= land.z[j] - 1e-9,
                    "new uphill channel step at {i}"
                );
            }
        }
    }

    #[test]
    fn disabled_pass_and_subsea_ground_stay_exact() {
        let mut land = valley();
        let before = land.z.clone();
        let mut params = TerrainParams {
            channel_depth_ratio: 0.0,
            ..TerrainParams::default()
        };
        assert_eq!(cut(&mut land, &params), 0);
        assert_eq!(land.z, before);
        params.channel_depth_ratio = 0.1;
        params.sea_level_m = 200.0;
        assert_eq!(cut(&mut land, &params), 0);
        assert_eq!(land.z, before);
    }
}
