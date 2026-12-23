//! Recognition of connected routes in the surveyed trail polylines.

use super::Trail;
use civ_core::FastMap;
use std::{cmp::Ordering, collections::BinaryHeap};

/// A route at least `length_m` long in a trail network touching `near_m` of `place`.
/// Returns a point on the route and its measured length. Surveyed junctions share endpoints.
/// Two shortest-path sweeps measure a conservative extent of each nearby connected component;
/// separate branches and repeated laps around cycles never add to that distance.
pub fn route_near(
    trails: &[Trail],
    place: (f32, f32),
    near_m: f32,
    length_m: f32,
) -> Option<((f32, f32), f32)> {
    let single = trails
        .iter()
        .filter(|t| t.length_m() >= length_m && near(t, place, near_m))
        .max_by(|a, b| a.length_m().total_cmp(&b.length_m()))
        .map(|t| (t.points[t.points.len() / 2], t.length_m()));
    if single.is_some() {
        return single;
    }
    let mut indices = FastMap::default();
    let mut points = Vec::new();
    let mut edges: Vec<Vec<(usize, f32)>> = Vec::new();
    let mut starts = Vec::new();
    for trail in trails {
        let (Some(&a), Some(&b)) = (trail.points.first(), trail.points.last()) else {
            continue;
        };
        let mut ends = [0; 2];
        for (slot, p) in ends.iter_mut().zip([a, b]) {
            // The survey emits identical coordinates at a shared junction.
            let key = (p.0.to_bits(), p.1.to_bits());
            *slot = *indices.entry(key).or_insert_with(|| {
                points.push(p);
                edges.push(Vec::new());
                points.len() - 1
            });
        }
        let [a, b] = ends;
        let length = trail.length_m();
        edges[a].push((b, length));
        edges[b].push((a, length));
        if near(trail, place, near_m) {
            starts.push(a);
        }
    }
    let mut visited = vec![false; points.len()];
    for start in starts {
        if visited[start] {
            continue;
        }
        let first = farthest(&edges, start, &mut visited);
        let second = farthest(&edges, first.node, &mut visited);
        let best = if first.distance > second.distance {
            first
        } else {
            second
        };
        if best.distance >= length_m {
            return Some((points[best.node], best.distance));
        }
    }
    None
}

#[derive(Clone, Copy, PartialEq)]
struct Visit {
    node: usize,
    distance: f32,
}

impl Eq for Visit {}
impl PartialOrd for Visit {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Visit {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .distance
            .total_cmp(&self.distance)
            .then_with(|| other.node.cmp(&self.node))
    }
}

fn farthest(edges: &[Vec<(usize, f32)>], start: usize, visited: &mut [bool]) -> Visit {
    let mut distance = vec![f32::INFINITY; edges.len()];
    distance[start] = 0.0;
    let mut best = Visit {
        node: start,
        distance: 0.0,
    };
    let mut queue = BinaryHeap::from([best]);
    while let Some(at) = queue.pop() {
        if at.distance > distance[at.node] {
            continue;
        }
        visited[at.node] = true;
        if at.distance > best.distance {
            best = at;
        }
        for &(node, length) in &edges[at.node] {
            let next = at.distance + length;
            if next < distance[node] {
                distance[node] = next;
                queue.push(Visit {
                    node,
                    distance: next,
                });
            }
        }
    }
    best
}

fn near(trail: &Trail, p: (f32, f32), radius: f32) -> bool {
    trail.points.windows(2).any(|w| {
        let (a, b) = (w[0], w[1]);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len2 = dx * dx + dy * dy;
        let t = if len2 > 0.0 {
            (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy) <= radius
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(a: (f32, f32), b: (f32, f32)) -> Trail {
        Trail {
            points: vec![a, b],
            wear: 0.5,
        }
    }

    #[test]
    fn junctions_do_not_hide_a_route_out_of_the_settlement() {
        let mut trails: Vec<_> = (0..8)
            .map(|i| line((i as f32 * 25.0, 0.0), ((i + 1) as f32 * 25.0, 0.0)))
            .collect();
        trails.push(line((100.0, 0.0), (100.0, 25.0)));
        let (_, length) = route_near(&trails, (100.0, 0.0), 10.0, 150.0).expect("joined route");
        assert_eq!(length, 200.0);
        trails.reverse();
        assert!(route_near(&trails, (100.0, 0.0), 10.0, 150.0).is_some());
    }

    #[test]
    fn short_branches_are_not_added_into_a_long_route() {
        let trails: Vec<_> = [(50.0, 0.0), (-50.0, 0.0), (0.0, 50.0), (0.0, -50.0)]
            .into_iter()
            .map(|p| line((0.0, 0.0), p))
            .collect();
        assert!(route_near(&trails, (0.0, 0.0), 10.0, 150.0).is_none());
    }

    #[test]
    fn unjoined_or_distant_trails_do_not_count() {
        let trails = [
            line((0.0, 0.0), (75.0, 0.0)),
            line((76.0, 0.0), (150.0, 0.0)),
            line((1000.0, 0.0), (1200.0, 0.0)),
        ];
        assert!(route_near(&trails, (0.0, 0.0), 80.0, 150.0).is_none());
        assert!(route_near(&[], (0.0, 0.0), 80.0, 150.0).is_none());
    }

    #[test]
    fn a_nearby_unsplit_trail_keeps_its_full_length() {
        assert_eq!(
            route_near(&[line((0.0, 0.0), (200.0, 0.0))], (100.0, 0.0), 10.0, 150.0)
                .expect("single trail")
                .1,
            200.0
        );
    }

    #[test]
    fn a_cycle_is_not_counted_by_walking_round_it_again() {
        let trails = [
            line((0.0, 0.0), (50.0, 0.0)),
            line((50.0, 0.0), (50.0, 50.0)),
            line((50.0, 50.0), (0.0, 50.0)),
            line((0.0, 50.0), (0.0, 0.0)),
        ];
        assert!(route_near(&trails, (0.0, 0.0), 10.0, 150.0).is_none());
    }
}
