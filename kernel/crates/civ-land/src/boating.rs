//! The river for boats (M8b slice CO; ADR-0029 §5, §7): which reaches a hull of a given draft can
//! use today, its speed over the ground along each, and the quickest way by water between two
//! places, directed. A reach is navigable today where its stage at today's discharge exceeds the
//! hull's draft; downstream a boat goes at its paddlers' speed plus the reach's mean velocity,
//! upstream at their speed less the current it meets keeping to the slack water along the banks
//! (a share of the mean, ADR-0029 §5 as amended), and not at all where that is not positive. Low
//! water closes reaches and high water speeds or stops them by the day's discharge, never by a
//! calendar.
//! Lakes and the sea are not yet water a boat uses.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

use civ_world::hydraulics::ReachHydraulics;
use civ_world::{WATER_LAND, WATER_RIVER, WorldMap, grid};

/// A boat as the river sees it: its draft loaded and its paddlers' speed through still water.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hull {
    /// Metres of water it needs under it, loaded.
    pub draft_m: f64,
    /// Metres a second through still water.
    pub paddle_m_s: f64,
    /// The share of a reach's mean velocity it meets going upstream along the banks.
    pub slack_share: f64,
}

/// A reach's mean velocity at discharge `q_m3s`, metres a second: the discharge over the wetted
/// section, `q / (width · stage)` (continuity, with Manning's stage).
pub fn velocity(rh: &ReachHydraulics, q_m3s: f64) -> f64 {
    let stage = rh.stage(q_m3s);
    if stage <= 0.0 || rh.width_m <= 0.0 {
        0.0
    } else {
        q_m3s / (rh.width_m * stage)
    }
}

/// How a hull fares on one reach today.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Going {
    /// Today's stage, metres.
    pub stage_m: f64,
    /// Today's mean velocity, metres a second.
    pub velocity_m_s: f64,
    /// Speed over the ground downstream, metres a second; `None` where the reach is too shallow.
    pub down_m_s: Option<f64>,
    /// Speed over the ground upstream; `None` where too shallow or the current is too strong.
    pub up_m_s: Option<f64>,
}

/// How `hull` fares on reach hydraulics `rh` at today's discharge `q_m3s`.
pub fn going(rh: &ReachHydraulics, q_m3s: f64, hull: Hull) -> Going {
    let stage_m = rh.stage(q_m3s);
    let velocity_m_s = velocity(rh, q_m3s);
    let deep = stage_m > hull.draft_m;
    let down = hull.paddle_m_s + velocity_m_s;
    let up = hull.paddle_m_s - velocity_m_s * hull.slack_share;
    Going {
        stage_m,
        velocity_m_s,
        down_m_s: (deep && down > 0.0).then_some(down),
        up_m_s: (deep && up > 0.0).then_some(up),
    }
}

/// The longest straight run of river cells a boat crosses from bank to bank (the ferry brief
/// §7.1): 64 cells, half a kilometre on an 8 m grid, wider than any reach a dugout is paddled
/// across.
pub const CROSSING_CELLS: usize = 64;

/// The seconds a boat of `hull` takes across a channel `width_m` wide on reach hydraulics `rh`
/// at today's discharge `q_m3s` (the ferry brief §7.1): `board_s`, the width at paddling speed,
/// and back up along the bank the drift the current gave while crossing. None where the hull
/// would not float or could not be brought back up (closed).
pub fn crossing_seconds(
    rh: &ReachHydraulics,
    q_m3s: f64,
    hull: Hull,
    width_m: f64,
    board_s: f64,
) -> Option<f64> {
    let g = going(rh, q_m3s, hull);
    let up = g.up_m_s?;
    g.down_m_s?;
    let across = width_m / hull.paddle_m_s;
    let drift = g.velocity_m_s * across;
    Some(board_s + across + drift / up)
}

/// One step along a reach from one river cell to the next downstream, by node index.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Edge {
    from: u32,
    to: u32,
    reach: u32,
    metres: f64,
}

/// The rivers as a graph of cells, derived from the map: every step along a reach downstream,
/// and from a reach's last cell into the reach it joins. Each step is gone either way, at the
/// speed its own reach's water gives.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RiverGraph {
    /// River cells, ascending.
    nodes: Vec<u32>,
    edges: Vec<Edge>,
    /// For each node, the edges touching it (either end), by index.
    touching: Vec<Vec<u32>>,
    /// Land cells beside a river cell, where a boat can be drawn up or left: ascending.
    banks: Vec<u32>,
    cell_m: f32,
    width: u32,
    height: u32,
}

/// The quickest way by water.
#[derive(Clone, Debug, PartialEq)]
pub struct RiverRoute {
    /// River cells from the one boarded to the one left, in order.
    pub cells: Vec<u32>,
    /// Seconds afloat on reaching each of `cells`, from 0.
    pub at_s: Vec<f64>,
    /// Seconds afloat.
    pub seconds: f64,
    /// Metres afloat.
    pub metres: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Open {
    seconds: f64,
    node: u32,
}

impl Eq for Open {}

impl Ord for Open {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .seconds
            .total_cmp(&self.seconds)
            .then(other.node.cmp(&self.node))
    }
}

impl PartialOrd for Open {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Seconds to go one step today, from its `from` to its `to` and back.
type Costs = Vec<(Option<f64>, Option<f64>)>;

impl RiverGraph {
    /// Bytes it holds ([`civ_core::heap`]).
    pub fn heap_bytes(&self) -> usize {
        use civ_core::heap::{list, lists};
        list(&self.nodes) + list(&self.edges) + lists(&self.touching) + list(&self.banks)
    }

    /// The graph of `map`'s rivers.
    pub fn new(map: &WorldMap) -> Self {
        let cell_m = f64::from(map.cell_size_m);
        let w = map.width as usize;
        let mut nodes: Vec<u32> = map
            .reaches
            .iter()
            .flat_map(|r| r.cells.iter().copied())
            .filter(|&c| map.water.get(c as usize) == Some(&WATER_RIVER))
            .collect();
        nodes.sort_unstable();
        nodes.dedup();
        let index = |c: u32| nodes.binary_search(&c).ok().map(|i| i as u32);
        let metres = |a: u32, b: u32| {
            let (a, b) = (nodes[a as usize] as usize, nodes[b as usize] as usize);
            let dx = (a % w) as f64 - (b % w) as f64;
            let dy = (a / w) as f64 - (b / w) as f64;
            dx.hypot(dy) * cell_m
        };
        let mut edges = Vec::new();
        for r in &map.reaches {
            let cells: Vec<u32> = r.cells.iter().copied().filter_map(index).collect();
            for pair in cells.windows(2) {
                if pair[0] != pair[1] {
                    edges.push(Edge {
                        from: pair[0],
                        to: pair[1],
                        reach: r.id,
                        metres: metres(pair[0], pair[1]),
                    });
                }
            }
            // Into the reach it joins, unless its last cell is already that reach's.
            let Some(dr) = r.downstream.and_then(|d| map.reaches.get(d as usize)) else {
                continue;
            };
            let Some(&last) = cells.last() else {
                continue;
            };
            let shared = dr.cells.iter().any(|&c| index(c) == Some(last));
            if let Some(next) = dr.cells.iter().copied().find_map(index)
                && !shared
                && next != last
            {
                edges.push(Edge {
                    from: last,
                    to: next,
                    reach: dr.id,
                    metres: metres(last, next),
                });
            }
        }
        let mut touching = vec![Vec::new(); nodes.len()];
        for (i, e) in edges.iter().enumerate() {
            touching[e.from as usize].push(i as u32);
            touching[e.to as usize].push(i as u32);
        }
        let h = map.height as usize;
        let mut banks: Vec<u32> = nodes
            .iter()
            .flat_map(|&c| {
                grid::D8
                    .iter()
                    .filter_map(move |&o| grid::neighbor(w, h, c as usize, o))
            })
            .filter(|&c| map.water.get(c) == Some(&WATER_LAND))
            .map(|c| c as u32)
            .collect();
        banks.sort_unstable();
        banks.dedup();
        RiverGraph {
            nodes,
            edges,
            touching,
            banks,
            cell_m: map.cell_size_m,
            width: map.width,
            height: map.height,
        }
    }

    /// Whether `cell` is a river cell of the graph.
    pub fn is_river(&self, cell: u32) -> bool {
        self.nodes.binary_search(&cell).is_ok()
    }

    /// How many river cells the graph has.
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Whether the map has no river.
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// The land cells beside a river, ascending.
    pub fn banks(&self) -> &[u32] {
        &self.banks
    }

    /// The centre of cell `c`, metres.
    pub fn centre(&self, c: u32) -> (f32, f32) {
        let w = self.width as usize;
        (
            ((c as usize % w) as f32 + 0.5) * self.cell_m,
            ((c as usize / w) as f32 + 0.5) * self.cell_m,
        )
    }

    /// Whether a boat of `hull` floats today beside bank `bank`: a river cell it can be boarded
    /// into is on a reach deep enough at today's discharges `q` (by reach, with hydraulics
    /// `hyd`).
    pub fn floats(
        &self,
        map: &WorldMap,
        bank: u32,
        hyd: &[ReachHydraulics],
        q: &[f32],
        hull: Hull,
    ) -> bool {
        self.boarding(map, bank).iter().any(|&c| {
            self.nodes.binary_search(&c).is_ok_and(|i| {
                self.touching[i].iter().any(|&e| {
                    let r = self.edges[e as usize].reach as usize;
                    match (hyd.get(r), q.get(r)) {
                        (Some(rh), Some(&q)) => going(rh, f64::from(q), hull).down_m_s.is_some(),
                        _ => false,
                    }
                })
            })
        })
    }

    /// The bank nearest `at` within `within_m` metres that `keep` accepts, ties to the lower
    /// cell.
    pub fn nearest_bank(
        &self,
        at: (f32, f32),
        within_m: f32,
        keep: impl Fn(u32) -> bool,
    ) -> Option<u32> {
        let d = |c: u32| {
            let p = self.centre(c);
            (p.0 - at.0).hypot(p.1 - at.1)
        };
        self.banks
            .iter()
            .copied()
            .filter(|&c| d(c) <= within_m && keep(c))
            .min_by(|&a, &b| d(a).total_cmp(&d(b)).then(a.cmp(&b)))
    }

    /// The place a boat drawn up at bank cell `bank` crosses to (the ferry brief §7.1): the land
    /// cell reached by the shortest straight run of river cells in one of the eight directions
    /// (diagonal steps the longer), ties to the lower cell, where the river cells it boards into
    /// at either end are of one reach; with that reach. None where no such run of at most
    /// [`CROSSING_CELLS`] cells reaches land. A function of the map.
    pub fn far_bank(&self, map: &WorldMap, bank: u32) -> Option<(u32, u32)> {
        if map.water.get(bank as usize) != Some(&WATER_LAND) {
            return None;
        }
        let (w, h) = (self.width as usize, self.height as usize);
        let mut best: Option<(f64, u32, u32)> = None;
        for &o in grid::D8.iter() {
            let mut at = bank as usize;
            let mut run = Vec::new();
            let end = loop {
                let Some(next) = grid::neighbor(w, h, at, o) else {
                    break None;
                };
                at = next;
                if self.is_river(at as u32) {
                    run.push(at as u32);
                    if run.len() > CROSSING_CELLS {
                        break None;
                    }
                    continue;
                }
                break (map.water.get(at) == Some(&WATER_LAND)).then_some(at as u32);
            };
            let (Some(end), Some(&first), Some(&last)) = (end, run.first(), run.last()) else {
                continue;
            };
            let Some(reach) = self.shared_reach(first, last) else {
                continue;
            };
            let (a, b) = (self.centre(bank), self.centre(end));
            let metres = f64::from((a.0 - b.0).hypot(a.1 - b.1));
            if best.is_none_or(|(m, c, _)| metres < m || (metres == m && end < c)) {
                best = Some((metres, end, reach));
            }
        }
        best.map(|(_, end, reach)| (end, reach))
    }

    /// A reach both river cells `a` and `b` lie on (by the steps touching them), the lowest.
    fn shared_reach(&self, a: u32, b: u32) -> Option<u32> {
        let reaches = |c: u32| -> Vec<u32> {
            self.nodes.binary_search(&c).map_or(Vec::new(), |i| {
                let mut r: Vec<u32> = self.touching[i]
                    .iter()
                    .map(|&e| self.edges[e as usize].reach)
                    .collect();
                r.sort_unstable();
                r.dedup();
                r
            })
        };
        let (ra, rb) = (reaches(a), reaches(b));
        ra.into_iter().find(|r| rb.contains(r))
    }

    /// The river cells a boat can be boarded into from land cell `bank`: its D8 neighbours that
    /// are river cells, ascending. Empty for a cell that is not a bank.
    pub fn boarding(&self, map: &WorldMap, bank: u32) -> Vec<u32> {
        if map.water.get(bank as usize) != Some(&WATER_LAND) {
            return Vec::new();
        }
        let (w, h) = (self.width as usize, self.height as usize);
        let mut out: Vec<u32> = grid::D8
            .iter()
            .filter_map(|&o| grid::neighbor(w, h, bank as usize, o))
            .map(|c| c as u32)
            .filter(|&c| self.is_river(c))
            .collect();
        out.sort_unstable();
        out
    }

    fn costs(&self, hyd: &[ReachHydraulics], q: &[f32], hull: Hull) -> Costs {
        let going: Vec<Option<Going>> = hyd
            .iter()
            .enumerate()
            .map(|(r, rh)| q.get(r).map(|&q| going(rh, f64::from(q), hull)))
            .collect();
        self.edges
            .iter()
            .map(|e| {
                going
                    .get(e.reach as usize)
                    .copied()
                    .flatten()
                    .map_or((None, None), |g| {
                        (
                            g.down_m_s.map(|v| e.metres / v),
                            g.up_m_s.map(|v| e.metres / v),
                        )
                    })
            })
            .collect()
    }

    /// The quickest way by water today for `hull` from any of the river cells `from` to any of
    /// `to`, with reach hydraulics `hyd` and today's discharges `q` (both by reach); `None` where
    /// no navigable way joins them. Ties go to the lower cell, so it is the same every run.
    pub fn route(
        &self,
        hyd: &[ReachHydraulics],
        q: &[f32],
        hull: Hull,
        from: &[u32],
        to: &[u32],
    ) -> Option<RiverRoute> {
        let costs = self.costs(hyd, q, hull);
        let targets: Vec<u32> = to
            .iter()
            .filter_map(|&c| self.nodes.binary_search(&c).ok().map(|i| i as u32))
            .collect();
        let n = self.nodes.len();
        let mut best = vec![f64::INFINITY; n];
        let mut came: Vec<Option<(u32, u32)>> = vec![None; n];
        let mut heap = BinaryHeap::new();
        for &c in from {
            if let Ok(i) = self.nodes.binary_search(&c) {
                best[i] = 0.0;
                heap.push(Open {
                    seconds: 0.0,
                    node: i as u32,
                });
            }
        }
        while let Some(Open { seconds, node }) = heap.pop() {
            if seconds > best[node as usize] {
                continue;
            }
            if targets.contains(&node) {
                return Some(self.path(node, &came, &best, seconds));
            }
            for &ei in &self.touching[node as usize] {
                let e = self.edges[ei as usize];
                let (next, cost) = if e.from == node {
                    (e.to, costs[ei as usize].0)
                } else {
                    (e.from, costs[ei as usize].1)
                };
                let Some(cost) = cost else { continue };
                let s = seconds + cost;
                if s < best[next as usize] {
                    best[next as usize] = s;
                    came[next as usize] = Some((node, ei));
                    heap.push(Open {
                        seconds: s,
                        node: next,
                    });
                }
            }
        }
        None
    }

    fn path(
        &self,
        end: u32,
        came: &[Option<(u32, u32)>],
        best: &[f64],
        seconds: f64,
    ) -> RiverRoute {
        let mut cells = vec![self.nodes[end as usize]];
        let mut at_s = vec![best[end as usize]];
        let mut metres = 0.0;
        let mut at = end;
        while let Some((prev, ei)) = came[at as usize] {
            metres += self.edges[ei as usize].metres;
            cells.push(self.nodes[prev as usize]);
            at_s.push(best[prev as usize]);
            at = prev;
        }
        cells.reverse();
        at_s.reverse();
        RiverRoute {
            cells,
            at_s,
            seconds,
            metres,
        }
    }

    /// The seconds of [`RiverGraph::route`] found again by relaxing every step until nothing
    /// changes (Bellman-Ford): the oracle a test checks routes against (ADR-0029 §7).
    #[doc(hidden)]
    pub fn oracle_seconds(
        &self,
        hyd: &[ReachHydraulics],
        q: &[f32],
        hull: Hull,
        from: &[u32],
        to: &[u32],
    ) -> Option<f64> {
        let costs = self.costs(hyd, q, hull);
        let mut best = vec![f64::INFINITY; self.nodes.len()];
        for &c in from {
            if let Ok(i) = self.nodes.binary_search(&c) {
                best[i] = 0.0;
            }
        }
        loop {
            let mut changed = false;
            for (e, cost) in self.edges.iter().zip(&costs) {
                let (a, b) = (e.from as usize, e.to as usize);
                if let Some(c) = cost.0
                    && best[a] + c < best[b]
                {
                    best[b] = best[a] + c;
                    changed = true;
                }
                if let Some(c) = cost.1
                    && best[b] + c < best[a]
                {
                    best[a] = best[b] + c;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        to.iter()
            .filter_map(|&c| self.nodes.binary_search(&c).ok())
            .map(|i| best[i])
            .filter(|s| s.is_finite())
            .min_by(f64::total_cmp)
    }
}
