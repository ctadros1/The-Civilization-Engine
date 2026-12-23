//! What stands in a place, and a settlement described by it (breadth first, slice B04): the
//! walls of its buildings, the machines its households and workshops hold, and the lines and
//! engines among them. Like [`crate::labels`] it is worked out afterwards from the world as it
//! is, for the observer alone: nothing is saved, and nothing that decides what people do can
//! read it, since the people live in `civ-agents`, which cannot see this crate. It says what
//! stands and never names an age or an era.
//!
//! What counts as a machine is the content's own mark: a good that stays where it is built
//! (`tool.fixed`), so a machine added to the content is described without a change here.

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

use civ_agents::firm::{BookKind, Firm};
use civ_agents::params::{GoodDef, PowerSource};
use civ_agents::person::{Batch, Household};
use civ_agents::{make, rules::wall_kind};
use civ_core::PermanentId;
use civ_grammar::{ProgramRules, frame_params};
use civ_land::Building;

use crate::Sim;

/// Days back a workshop's books are looked over for work done with a machine (a display
/// convention: about a month).
pub const LATELY_DAYS: i64 = 30;

/// Walls in words, by the kind code of [`wall_kind`].
const WALLS: [&str; 4] = ["wattle and daub", "rubble", "mud brick", "fired brick"];

/// What walls hung on a steel skeleton are said to stand on.
const STEEL_FRAME: &str = " on a steel frame";

/// A kind of machine, line or engine-driven vehicle that stands somewhere.
#[derive(Clone, Debug, PartialEq)]
pub struct Installed {
    /// What it is, for tests and styling: a good's or a vehicle's content id, or a line's name.
    pub key: String,
    /// One of it and several: "water wheel", "water wheels".
    pub one: String,
    pub many: String,
    /// How many stand whole.
    pub standing: u32,
    /// Of them, how many are in use now; `None` where the kernel keeps no count of use.
    pub in_use: Option<u32>,
    /// How its use is told.
    pub why: &'static str,
    /// Whether it gives or takes power, holds gas, sends messages or wants a crew: a machine the
    /// map marks a building by, not a home's oven.
    pub works: bool,
}

impl Installed {
    /// "2 water wheels".
    pub fn words(&self) -> String {
        let name = if self.standing == 1 {
            &self.one
        } else {
            &self.many
        };
        format!("{} {name}", self.standing)
    }
}

/// What a building's walls are of, by its design: "fired brick", "fired brick on a steel frame".
pub fn walls_words(sim: &Sim, b: &Building) -> String {
    let Some(def) = sim
        .rules
        .catalog
        .building_index(&b.spec.program)
        .and_then(|i| sim.rules.catalog.buildings.get(i))
    else {
        return String::new();
    };
    let kind = usize::from(wall_kind(&b.spec, &def.rules));
    let walls = WALLS.get(kind).copied().unwrap_or("another kind");
    let steel = matches!(def.rules, ProgramRules::Frame(_))
        && b.spec.version >= 3
        && b.spec.params[frame_params::POST_SYSTEM] == 2;
    format!("{walls}{}", if steel { STEEL_FRAME } else { "" })
}

/// Whether fixed good `g` does a tool's work in one of `recipes` or in a batch under way.
fn worked_with(sim: &Sim, g: usize, recipes: &[usize], batches: &[Batch]) -> bool {
    let catalog = &sim.rules.catalog;
    recipes
        .iter()
        .copied()
        .chain(batches.iter().map(|b| b.recipe))
        .filter_map(|r| catalog.recipes.get(r))
        .any(|r| {
            r.tools
                .iter()
                .any(|&t| make::serving(&catalog.goods, t).any(|x| x == g))
        })
}

/// Whether any of `recipes` or the batches under way takes a powered station's work.
fn worked_by_power(sim: &Sim, recipes: &[usize], batches: &[Batch]) -> bool {
    recipes
        .iter()
        .copied()
        .chain(batches.iter().map(|b| b.recipe))
        .filter_map(|r| sim.rules.catalog.recipes.get(r))
        .any(|r| r.kwh_per_unit > 0.0)
}

/// How use is told, by what kind of machine it is.
fn why(d: &GoodDef) -> &'static str {
    match (&d.power, &d.holder, &d.telegraph) {
        (Some(p), _, _) => match p.source {
            PowerSource::Water => "in use while its river turns it",
            PowerSource::Shaft => "in use where a home had its current when last asked for",
            PowerSource::Fuel => {
                "in use where it pumps a pit, holds the fuel it burns, or drove a workshop's work \
                 in the last 30 days"
            }
        },
        (_, Some(_), _) => "in use while it holds gas",
        (_, _, Some(_)) => "in use where a whole line runs from it",
        _ => {
            "in use where a workshop made something with it in the last 30 days; a household's own \
             use is not counted"
        }
    }
}

/// What the use of machines is told by, gathered once over the world's works so that no owner's
/// machines are looked up through all of them.
struct Uses {
    /// The goods the content marks as fixed.
    fixed: Vec<usize>,
    /// By owner: the wheels a river turns now, and the engines that pump a pit.
    turning: BTreeMap<PermanentId, u32>,
    pits: BTreeMap<PermanentId, u32>,
    /// The stations a home had its current from when last asked for.
    served: BTreeSet<PermanentId>,
    /// The owners a whole telegraph line runs from.
    telegraphs: BTreeSet<PermanentId>,
}

impl Uses {
    fn of(sim: &Sim) -> Uses {
        let land = &sim.land;
        let mut turning: BTreeMap<PermanentId, u32> = BTreeMap::new();
        for (i, x) in land.installations.iter().enumerate() {
            if land.installation_kw(&sim.rules.land, i) > 0.0 {
                *turning.entry(x.owner).or_default() += 1;
            }
        }
        let mut pits: BTreeMap<PermanentId, u32> = BTreeMap::new();
        for e in &land.engines {
            *pits.entry(e.owner).or_default() += 1;
        }
        let lit: BTreeSet<_> = land
            .wires
            .hookups
            .iter()
            .filter(|h| had_current(h))
            .map(|h| h.line)
            .collect();
        Uses {
            fixed: sim
                .rules
                .catalog
                .goods
                .iter()
                .enumerate()
                .filter(|(_, d)| d.tool.as_ref().is_some_and(|t| t.fixed))
                .map(|(g, _)| g)
                .collect(),
            turning,
            pits,
            served: land
                .wires
                .lines
                .iter()
                .filter(|l| lit.contains(&l.id))
                .map(|l| l.station)
                .collect(),
            telegraphs: land
                .wires
                .telegraphs
                .iter()
                .filter(|t| t.whole() && !t.broken)
                .flat_map(|t| [t.a, t.b])
                .collect(),
        }
    }
}

/// Whether a home on a line of current had it when last asked for.
fn had_current(h: &civ_land::wire::Hookup) -> bool {
    h.cause == civ_land::wire::Cause::Served && h.served & 1 == 1
}

/// How many of the `whole` machines `g` owner `owner` holds are in use now.
#[allow(clippy::too_many_arguments)]
fn in_use(
    sim: &Sim,
    uses: &Uses,
    owner: PermanentId,
    g: usize,
    whole: u32,
    stores: &[f64],
    recipes: Option<&[usize]>,
    batches: &[Batch],
) -> Option<u32> {
    let d = &sim.rules.catalog.goods[g];
    let all = |on: bool| Some(if on { whole } else { 0 });
    let count = |of: &BTreeMap<PermanentId, u32>| of.get(&owner).copied().unwrap_or(0).min(whole);
    let made = recipes.unwrap_or(&[]);
    if let Some(p) = &d.power {
        return match p.source {
            PowerSource::Water => Some(count(&uses.turning)),
            PowerSource::Fuel => {
                let fuelled = p
                    .fuel
                    .is_some_and(|f| stores.get(f).copied().unwrap_or(0.0) > 0.01);
                if fuelled || worked_by_power(sim, made, batches) {
                    Some(whole)
                } else {
                    Some(count(&uses.pits))
                }
            }
            PowerSource::Shaft => all(uses.served.contains(&owner)),
        };
    }
    if let Some(h) = &d.holder {
        return all(h
            .good
            .is_some_and(|x| stores.get(x).copied().unwrap_or(0.0) > 0.01));
    }
    if d.telegraph.is_some() {
        return all(uses.telegraphs.contains(&owner));
    }
    if worked_with(sim, g, made, batches) {
        Some(whole)
    } else if recipes.is_some() {
        Some(0)
    } else {
        None
    }
}

/// The whole machines in `stores`: good and how many. A machine part built, or worn below whole,
/// does no work until it is finished or mended ([`make::in_use`]) and is not counted.
fn machines(uses: &Uses, stores: &[f64]) -> Vec<(usize, u32)> {
    uses.fixed
        .iter()
        .filter_map(|&g| {
            let held = stores.get(g).copied().unwrap_or(0.0);
            (held >= 1.0 - 1e-9).then(|| (g, (held + 1e-9).floor() as u32))
        })
        .collect()
}

/// The recipes workshop `f` has made something by in the last [`LATELY_DAYS`], by its books.
fn made_lately(sim: &Sim, f: &Firm) -> Vec<usize> {
    let since = sim.now().minutes() - LATELY_DAYS * 1440;
    let goods: Vec<usize> = f
        .books
        .entries
        .iter()
        .rev()
        .take_while(|e| e.at.minutes() >= since)
        .filter(|e| e.kind == BookKind::Made)
        .map(|e| usize::from(e.good))
        .collect();
    sim.rules
        .catalog
        .recipes
        .iter()
        .enumerate()
        .filter(|(_, r)| r.outputs.iter().any(|(g, _)| goods.contains(g)))
        .map(|(r, _)| r)
        .collect()
}

/// Several of a thing named in English: "dynamos", "gas mains", "homes on gas".
fn many(one: &str) -> String {
    match one.split_once(' ') {
        Some((head, rest)) if rest.starts_with("on ") || rest.starts_with("of ") => {
            format!("{head}s {rest}")
        }
        _ => format!("{one}s"),
    }
}

/// Adds `row` to what `rows` holds under `key`.
fn add<K: Ord>(rows: &mut BTreeMap<K, Installed>, key: K, row: Installed) {
    match rows.entry(key) {
        Entry::Vacant(e) => {
            e.insert(row);
        }
        Entry::Occupied(mut e) => {
            let same = e.get_mut();
            same.standing += row.standing;
            // One whose use is not known leaves the kind's use unknown, never understated.
            same.in_use = same.in_use.zip(row.in_use).map(|(a, b)| a + b);
        }
    }
}

/// The machines among one owner's stores, by their good, in the content's order.
fn held(
    sim: &Sim,
    uses: &Uses,
    owner: PermanentId,
    stores: &[f64],
    recipes: Option<&[usize]>,
    batches: &[Batch],
) -> Vec<(usize, Installed)> {
    machines(uses, stores)
        .into_iter()
        .map(|(g, whole)| {
            let d = &sim.rules.catalog.goods[g];
            let one = d.name.to_lowercase();
            let row = Installed {
                key: d.id.clone(),
                many: many(&one),
                one,
                standing: whole,
                in_use: in_use(sim, uses, owner, g, whole, stores, recipes, batches),
                why: why(d),
                works: d.power.is_some()
                    || d.holder.is_some()
                    || d.telegraph.is_some()
                    || d.lift.is_some()
                    || d.tool.as_ref().is_some_and(|t| t.crew > 1),
            };
            (g, row)
        })
        .collect()
}

/// The machines household `h` holds.
fn held_at_home(sim: &Sim, uses: &Uses, h: &Household) -> Vec<(usize, Installed)> {
    held(sim, uses, h.id, &h.stores, None, &h.batches)
}

/// The machines workshop `f` holds; none once it has closed.
fn held_at_work(sim: &Sim, uses: &Uses, f: &Firm) -> Vec<(usize, Installed)> {
    if f.closed.is_some() || machines(uses, &f.stores).is_empty() {
        return Vec::new();
    }
    let made = made_lately(sim, f);
    held(sim, uses, f.id, &f.stores, Some(&made), &f.batches)
}

/// The machines one household or workshop holds.
pub fn machines_of(sim: &Sim, owner: PermanentId) -> Vec<Installed> {
    let uses = Uses::of(sim);
    let rows = if let Some(h) = sim.people.household(owner) {
        held_at_home(sim, &uses, h)
    } else if let Some(f) = sim.people.firm(owner) {
        held_at_work(sim, &uses, f)
    } else {
        Vec::new()
    };
    rows.into_iter().map(|(_, row)| row).collect()
}

/// Machines in words, for a page: "1 water wheel, 2 kilns".
pub fn list_words(rows: &[Installed]) -> String {
    rows.iter()
        .map(Installed::words)
        .collect::<Vec<_>>()
        .join(", ")
}

/// The machines that stand in each building that has any, by the building's id: a workshop's in
/// its own building; in a household's first building the household's own, and those of its
/// workshops that have no building.
pub fn machines_by_building(sim: &Sim) -> BTreeMap<PermanentId, Vec<Installed>> {
    let mut homes: BTreeMap<PermanentId, PermanentId> = BTreeMap::new();
    let mut works: BTreeMap<PermanentId, PermanentId> = BTreeMap::new();
    for b in &sim.land.buildings {
        homes.entry(b.household).or_insert(b.id);
        if let Some(f) = b.firm {
            works.entry(f).or_insert(b.id);
        }
    }
    let uses = Uses::of(sim);
    let mut out: BTreeMap<PermanentId, BTreeMap<usize, Installed>> = BTreeMap::new();
    for (_, h) in sim.people.households.iter() {
        if let Some(at) = homes.get(&h.id) {
            for (g, row) in held_at_home(sim, &uses, h) {
                add(out.entry(*at).or_default(), g, row);
            }
        }
    }
    for f in &sim.people.firms {
        if let Some(at) = works.get(&f.id).or_else(|| homes.get(&f.owner)) {
            for (g, row) in held_at_work(sim, &uses, f) {
                add(out.entry(*at).or_default(), g, row);
            }
        }
    }
    out.into_iter()
        .map(|(b, rows)| (b, rows.into_values().collect()))
        .collect()
}

/// Every kind of machine, line and engine-driven vehicle that stands in settlement `place`, or
/// anywhere for `None`: the machines in the content's order, then the lines, then the vehicles.
/// A line is where its works, station or keeper is.
pub fn installed(sim: &Sim, place: Option<PermanentId>) -> Vec<Installed> {
    installed_by(sim, place.is_none())
        .remove(&place)
        .unwrap_or_default()
}

/// What stands in each settlement, or for `whole` in the whole world under `None`, in one pass
/// over the world however many settlements it has.
fn installed_by(sim: &Sim, whole: bool) -> BTreeMap<Option<PermanentId>, Vec<Installed>> {
    let uses = Uses::of(sim);
    let at = |s: Option<PermanentId>| if whole { None } else { s };
    // Under each place: machines, lines and vehicles, each in its own order.
    let mut rows: BTreeMap<(Option<PermanentId>, u8, usize), Installed> = BTreeMap::new();
    for (_, h) in sim.people.households.iter() {
        for (g, row) in held_at_home(sim, &uses, h) {
            add(&mut rows, (at(h.settlement), 0, g), row);
        }
    }
    let mut firms: BTreeMap<PermanentId, Option<PermanentId>> = BTreeMap::new();
    for f in &sim.people.firms {
        firms.insert(f.id, f.settlement);
        for (g, row) in held_at_work(sim, &uses, f) {
            add(&mut rows, (at(f.settlement), 0, g), row);
        }
    }
    // The place a line or a vehicle is told in: its keeper's, a household's or a workshop's.
    let of = |owner: PermanentId| {
        at(sim
            .people
            .household(owner)
            .and_then(|h| h.settlement)
            .or_else(|| firms.get(&owner).copied().flatten()))
    };
    let mut line = |place: Option<PermanentId>, n: usize, on: bool| {
        let (key, one, why) = LINES[n];
        let row = Installed {
            key: key.to_owned(),
            one: one.to_owned(),
            many: many(one),
            standing: 1,
            in_use: Some(u32::from(on)),
            why,
            works: true,
        };
        add(&mut rows, (place, 1, n), row);
    };
    let land = &sim.land;
    for m in &land.gas.mains {
        line(of(m.works), 0, m.whole() && !m.broken);
    }
    for c in &land.gas.connections {
        let lit = c.cause == civ_land::gas::Cause::Served && c.lit_until > 0 && !c.cut_off;
        line(of(c.household), 1, lit);
    }
    for l in land.wires.lines.iter().filter(|l| l.length_m > 0.0) {
        line(of(l.station), 2, l.whole() && !l.broken);
    }
    for h in &land.wires.hookups {
        line(of(h.household), 3, had_current(h));
    }
    for t in &land.wires.telegraphs {
        // In both the places it joins, once in each.
        for place in BTreeSet::from([of(t.a), of(t.b)]) {
            line(place, 4, t.whole() && !t.broken);
        }
    }
    for r in &land.runs.roads {
        line(of(r.operator), 5, r.runs_a_day > 0);
    }
    for x in land.carts.list.iter().chain(&land.wagons.list) {
        let v = usize::from(x.vehicle);
        let Some(def) = sim.rules.catalog.vehicles.get(v) else {
            continue;
        };
        if def.engine.is_none() || !x.made() {
            continue;
        }
        let one = def.name.to_lowercase();
        let row = Installed {
            key: def.id.clone(),
            many: many(&one),
            one,
            standing: 1,
            in_use: Some(u32::from(crate::frames::vehicles::out_or_running(sim, x))),
            why: "in use while it is out or on a run",
            works: true,
        };
        add(&mut rows, (of(x.owner), 2, v), row);
    }
    let mut out: BTreeMap<Option<PermanentId>, Vec<Installed>> = BTreeMap::new();
    for ((place, _, _), row) in rows {
        out.entry(place).or_default().push(row);
    }
    out
}

/// The kinds of line, in the order told: name for tests, one of it, and how its use is told.
const LINES: [(&str, &str, &str); 6] = [
    (
        "gas_main",
        "gas main",
        "in use once laid whole, and not broken",
    ),
    (
        "gas_home",
        "home on gas",
        "in use where its burners were lit when last asked for",
    ),
    (
        "current_line",
        "line of current",
        "in use once laid whole, and not broken",
    ),
    (
        "current_home",
        "home on current",
        "in use where it had its current when last asked for",
    ),
    (
        "telegraph_line",
        "telegraph line",
        "in use once strung whole, and not broken",
    ),
    (
        "road_line",
        "road line",
        "in use while its cart runs to a timetable",
    ),
];

/// A settlement's standing walls in words with how many buildings have them, and the most storeys
/// any of those has.
type Walls = (BTreeMap<String, u32>, u8);

/// What each settlement's standing buildings are of, in one pass over them.
fn walls_by(sim: &Sim) -> BTreeMap<PermanentId, Walls> {
    let mut out: BTreeMap<PermanentId, Walls> = BTreeMap::new();
    for b in &sim.land.buildings {
        let at = b
            .settlement
            .or_else(|| sim.people.household(b.household).and_then(|h| h.settlement));
        if let Some(s) = at.filter(|_| b.finished() && b.standing()) {
            let (walls, storeys) = out.entry(s).or_default();
            *walls.entry(walls_words(sim, b)).or_default() += 1;
            *storeys = (*storeys).max(b.spec.storeys);
        }
    }
    out
}

/// A list in words: "a", "a and b", "a, b and c".
fn and_list(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// Settlement `s` described by what stands there: "Walls of wattle and daub (8) and fired brick
/// (2), up to 2 storeys; 1 water wheel, 4 ovens and 1 line of current."
pub fn describe(sim: &Sim, s: PermanentId) -> String {
    description(
        walls_by(sim).remove(&s).unwrap_or_default(),
        &installed(sim, Some(s)),
    )
}

/// Every settlement so described, in the world's order, in one pass over the world.
pub fn describe_all(sim: &Sim) -> Vec<String> {
    let (mut walls, mut stands) = (walls_by(sim), installed_by(sim, false));
    sim.land
        .settlements
        .iter()
        .map(|s| {
            description(
                walls.remove(&s.id).unwrap_or_default(),
                &stands.remove(&Some(s.id)).unwrap_or_default(),
            )
        })
        .collect()
}

fn description((walls, storeys): Walls, stands: &[Installed]) -> String {
    // The most first.
    let mut walls: Vec<_> = walls.into_iter().collect();
    walls.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let built = if walls.is_empty() {
        "No finished building stands".to_owned()
    } else {
        let walls: Vec<String> = walls.iter().map(|(w, n)| format!("{w} ({n})")).collect();
        let high = match storeys {
            0 | 1 => "one storey high".to_owned(),
            n => format!("up to {n} storeys"),
        };
        format!("Walls of {}, {high}", and_list(&walls))
    };
    let things: Vec<String> = stands.iter().map(Installed::words).collect();
    if things.is_empty() {
        format!("{built}; no machine stands.")
    } else {
        format!("{built}; {}.", and_list(&things))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_read_as_english() {
        let list = |xs: &[&str]| and_list(&xs.iter().map(|x| (*x).to_owned()).collect::<Vec<_>>());
        assert_eq!(list(&[]), "");
        assert_eq!(list(&["a kiln"]), "a kiln");
        assert_eq!(list(&["a", "b", "c"]), "a, b and c");
    }

    #[test]
    fn every_wall_kind_the_people_know_has_words() {
        assert_eq!(WALLS.len(), civ_agents::polity::WALL_KINDS.len());
    }

    #[test]
    fn one_and_several_are_named() {
        let row = |standing| Installed {
            key: "x".to_owned(),
            one: "home on gas".to_owned(),
            many: many("home on gas"),
            standing,
            in_use: None,
            why: "",
            works: false,
        };
        assert_eq!(row(1).words(), "1 home on gas");
        assert_eq!(row(3).words(), "3 homes on gas");
    }
}
