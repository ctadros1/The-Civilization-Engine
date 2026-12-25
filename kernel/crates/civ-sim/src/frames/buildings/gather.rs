//! What each building of an answer is looked up in, gathered once for the answer (live-scale
//! slice L09a): its household's first building, its fires, its firm, its gas and its current, its
//! lets and records, and the rounds and road line its household keeps. Read one building at a time
//! these cost the buildings times each list, and the fires and firms only ever grow longer. Made
//! anew for every answer and dropped with it, so there is nothing to go stale.
//!
//! What is still read whole: the wells and the other buildings, by a building begun under a law
//! that keeps it from them; the few polities and settlements, by each; and the mains, lines,
//! telegraphs and telegrams, by the works, stations and offices alone, once each.

use civ_agents::fire::Fire;
use civ_agents::firm::Firm;
use civ_agents::knowledge::Record;
use civ_agents::letting::Let;
use civ_agents::polity::{Polity, RefuseRound};
use civ_agents::population;
use civ_core::{FastMap, PermanentId};
use civ_land::Building;
use civ_land::gas::{Connection, Main};
use civ_land::trains::RoadLine;
use civ_land::wire::{Hookup, Line};

use crate::Sim;

/// The lists one answer looks each building up in, by the ids it asks for.
#[derive(Default)]
pub(super) struct Gather<'a> {
    /// The room each building gives for goods, by kind ([`population::room_of`]), in the order of
    /// the land's buildings. The figures alone: a design expanded is far larger, and is wanted
    /// for one building at a time.
    pub room: Vec<[f64; 3]>,
    /// Each household's first building.
    first: FastMap<PermanentId, PermanentId>,
    /// Every fire of each building, oldest first: its char is the sum over all of them.
    fires: FastMap<PermanentId, Vec<&'a Fire>>,
    firms: FastMap<PermanentId, &'a Firm>,
    /// Each building's gas connection and current, and the mains and lines by their own ids.
    connections: FastMap<PermanentId, &'a Connection>,
    mains: FastMap<PermanentId, &'a Main>,
    hookups: FastMap<PermanentId, &'a Hookup>,
    lines: FastMap<PermanentId, &'a Line>,
    /// The lets in each building, and the records kept in it, in the order of their lists.
    lets: FastMap<PermanentId, Vec<&'a Let>>,
    records: FastMap<PermanentId, Vec<&'a Record>>,
    /// The refuse rounds each household works, with the polity of each, in the polities' order.
    rounds: FastMap<PermanentId, Vec<(&'a Polity, &'a RefuseRound)>>,
    /// The road line each household keeps.
    roads: FastMap<PermanentId, &'a RoadLine>,
}

/// `list` by the id `key` reads from each, the first kept where several share one, as a search
/// from the list's start finds it.
fn firsts<'a, T>(list: &'a [T], key: impl Fn(&T) -> PermanentId) -> FastMap<PermanentId, &'a T> {
    let mut by = FastMap::default();
    for x in list {
        by.entry(key(x)).or_insert(x);
    }
    by
}

/// `list` parted by the id `key` reads from each, each part in the list's order; one with no id
/// is in none.
fn parted<'a, T>(
    list: &'a [T],
    key: impl Fn(&T) -> Option<PermanentId>,
) -> FastMap<PermanentId, Vec<&'a T>> {
    let mut by: FastMap<PermanentId, Vec<&'a T>> = FastMap::default();
    for x in list {
        if let Some(id) = key(x) {
            by.entry(id).or_default().push(x);
        }
    }
    by
}

/// The part of `by` under `id`, empty for none.
fn part<T>(by: &FastMap<PermanentId, Vec<T>>, id: PermanentId) -> &[T] {
    by.get(&id).map(Vec::as_slice).unwrap_or_default()
}

fn rooms(sim: &Sim) -> Vec<[f64; 3]> {
    let catalog = &sim.rules.catalog;
    sim.land
        .buildings
        .iter()
        .map(|b| population::room_of(b, catalog))
        .collect()
}

impl<'a> Gather<'a> {
    /// Each list read once.
    pub fn of(sim: &'a Sim) -> Gather<'a> {
        let (land, people) = (&sim.land, &sim.people);
        let mut first = FastMap::default();
        for b in &land.buildings {
            first.entry(b.household).or_insert(b.id);
        }
        let mut rounds: FastMap<PermanentId, Vec<(&'a Polity, &'a RefuseRound)>> =
            FastMap::default();
        for p in &people.polities {
            for r in &p.rounds {
                rounds.entry(r.operator).or_default().push((p, r));
            }
        }
        Gather {
            room: rooms(sim),
            first,
            fires: parted(&people.fires.list, |f| Some(f.building)),
            firms: firsts(&people.firms, |f| f.id),
            connections: firsts(&land.gas.connections, |c| c.building),
            mains: firsts(&land.gas.mains, |m| m.id),
            hookups: firsts(&land.wires.hookups, |k| k.building),
            lines: firsts(&land.wires.lines, |l| l.id),
            lets: parted(&people.letting.lets, |l| Some(l.building)),
            records: parted(&people.writings, |r| r.building),
            rounds,
            roads: firsts(&land.runs.roads, |l| l.operator),
        }
    }

    /// The same, each building's looked for through the whole of each list as they were before
    /// they were gathered: what a test holds [`Self::of`] to.
    pub fn by_reading(sim: &'a Sim) -> Gather<'a> {
        let (land, people) = (&sim.land, &sim.people);
        let mut g = Gather {
            room: rooms(sim),
            ..Gather::default()
        };
        for b in &land.buildings {
            if let Some(o) = land.buildings.iter().find(|o| o.household == b.household) {
                g.first.insert(b.household, o.id);
            }
            let fires = people.fires.list.iter().filter(|f| f.building == b.id);
            g.fires.insert(b.id, fires.collect());
            if let Some(f) = b.firm.and_then(|id| people.firm(id)) {
                g.firms.insert(f.id, f);
            }
            let gas = &land.gas;
            if let Some(c) = gas.connections.iter().find(|c| c.building == b.id) {
                g.connections.insert(b.id, c);
                if let Some(m) = gas.mains.iter().find(|m| m.id == c.main) {
                    g.mains.insert(m.id, m);
                }
            }
            let wires = &land.wires;
            if let Some(k) = wires.hookups.iter().find(|k| k.building == b.id) {
                g.hookups.insert(b.id, k);
                if let Some(l) = wires.lines.iter().find(|l| l.id == k.line) {
                    g.lines.insert(l.id, l);
                }
            }
            let lets = people.letting.lets.iter().filter(|l| l.building == b.id);
            g.lets.insert(b.id, lets.collect());
            let records = people.writings.iter().filter(|r| r.building == Some(b.id));
            g.records.insert(b.id, records.collect());
            let rounds = people
                .polities
                .iter()
                .flat_map(|p| p.rounds.iter().map(move |r| (p, r)))
                .filter(|(_, r)| r.operator == b.household);
            g.rounds.insert(b.household, rounds.collect());
            if let Some(l) = land.runs.roads.iter().find(|l| l.operator == b.household) {
                g.roads.insert(b.household, l);
            }
        }
        g
    }

    /// Whether `b` is its household's first building.
    pub fn is_first(&self, b: &Building) -> bool {
        self.first.get(&b.household) == Some(&b.id)
    }

    pub fn fires(&self, building: PermanentId) -> &[&'a Fire] {
        part(&self.fires, building)
    }

    pub fn firm(&self, id: PermanentId) -> Option<&'a Firm> {
        self.firms.get(&id).copied()
    }

    pub fn connection(&self, building: PermanentId) -> Option<&'a Connection> {
        self.connections.get(&building).copied()
    }

    pub fn main(&self, id: PermanentId) -> Option<&'a Main> {
        self.mains.get(&id).copied()
    }

    pub fn hookup(&self, building: PermanentId) -> Option<&'a Hookup> {
        self.hookups.get(&building).copied()
    }

    pub fn line(&self, id: PermanentId) -> Option<&'a Line> {
        self.lines.get(&id).copied()
    }

    pub fn lets(&self, building: PermanentId) -> &[&'a Let] {
        part(&self.lets, building)
    }

    pub fn records(&self, building: PermanentId) -> &[&'a Record] {
        part(&self.records, building)
    }

    pub fn rounds(&self, operator: PermanentId) -> &[(&'a Polity, &'a RefuseRound)] {
        part(&self.rounds, operator)
    }

    pub fn road(&self, operator: PermanentId) -> Option<&'a RoadLine> {
        self.roads.get(&operator).copied()
    }
}
