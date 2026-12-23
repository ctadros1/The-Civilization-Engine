//! Terrain preconditions for settlement interaction tests; never changes the world's map.
use civ_sim::Sim;
use civ_world::{WATER_LAND, nav::NavGrid};

/// Relocate an unbuilt second founding camp onto connected or isolated dry ground.
/// Connected camps share a dry route, even when the river's discharge changes.
pub fn place_second(sim: &mut Sim, connected: bool) {
    assert!(sim.land().buildings.is_empty() && sim.land().fields.is_empty());
    let first = sim.land().settlements[0].hearth_m;
    let second = sim.land().settlements[1].clone();
    let map = sim.map();
    let mut params = sim.rules().people.nav;
    if connected {
        params.ford_max_discharge_m3s = 0.0;
    }
    let nav = NavGrid::new(map, params);
    let max_seconds = if connected {
        (sim.rules().people.bands.max_walk_minutes * 30.0) as f32
    } else {
        f32::MAX
    };
    let field = nav.travel_field(
        &map.elevation,
        civ_agents::population::cell_of(map, first),
        max_seconds,
        &|_| 0.0,
    );
    let width = map.width as usize;
    let height = map.height as usize;
    let mut candidates: Vec<_> = (0..map.cell_count())
        .filter_map(|c| {
            if map.water[c] != WATER_LAND
                || !nav.walkable(c)
                || field.seconds_to(c).is_some() != connected
            {
                return None;
            }
            let at = civ_agents::population::cell_centre(map, c);
            let distance = (at.0 - first.0).hypot(at.1 - first.1);
            if (connected && !(600.0..1500.0).contains(&distance))
                || (!connected && distance < 2500.0)
            {
                return None;
            }
            Some((
                (at.0 - second.hearth_m.0).hypot(at.1 - second.hearth_m.1),
                c,
                at,
            ))
        })
        .collect();
    candidates.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let (_, _, at) = candidates
        .into_iter()
        .find(|&(_, c, _)| {
            let (x, y) = (c % width, c / width);
            x >= 3
                && y >= 3
                && x + 3 < width
                && y + 3 < height
                && (y - 3..=y + 3).all(|row| {
                    (x - 3..=x + 3).all(|col| {
                        let i = row * width + col;
                        map.water[i] == WATER_LAND && nav.walkable(i)
                    })
                })
        })
        .expect("dry camp with the required geographic access");
    let delta = (at.0 - second.hearth_m.0, at.1 - second.hearth_m.1);
    sim.land_mut_for_tests().settlements[1].hearth_m = at;
    let pop = sim.people_mut_for_tests();
    let homes: std::collections::BTreeSet<_> = pop
        .households
        .iter()
        .filter(|(_, h)| h.settlement == Some(second.id))
        .map(|(_, h)| h.id)
        .collect();
    for (_, h) in pop
        .households
        .iter_mut()
        .filter(|(_, h)| homes.contains(&h.id))
    {
        h.home = (h.home.0 + delta.0, h.home.1 + delta.1);
    }
    for (_, p) in pop
        .people
        .iter_mut()
        .filter(|(_, p)| homes.contains(&p.household))
    {
        p.pos = (p.pos.0 + delta.0, p.pos.1 + delta.1);
    }
}
