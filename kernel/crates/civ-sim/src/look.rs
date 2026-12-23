//! What stands in a place, and a settlement described by it (breadth first, slice B04): the
//! walls of its buildings, the machines its households and workshops hold, and the lines and
//! engines among them. Like [`crate::labels`] it is worked out afterwards from the world as it
//! is, for the observer alone: nothing is saved, and nothing that decides what people do can
//! read it, since the people live in `civ-agents`, which cannot see this crate. It says what
//! stands and never names an age or an era.
//!
//! What counts as a machine is the content's own mark: a good that stays where it is built
//! (`tool.fixed`), so a machine added to the content is described without a change here.

use std::collections::BTreeMap;

use civ_agents::params::{GoodDef, PowerSource};
use civ_agents::person::Batch;
use civ_agents::{firm::BookKind, make, rules::wall_kind};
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

/// The settlement household or workshop `owner` is of.
fn settlement_of(sim: &Sim, owner: PermanentId) -> Option<PermanentId> {
    sim.people
        .household(owner)
        .and_then(|h| h.settlement)
        .or_else(|| sim.people.firm(owner).and_then(|f| f.settlement))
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

/// How many of the `whole` machines `g` owner `owner` holds are in use now.
fn in_use(
    sim: &Sim,
    owner: PermanentId,
    g: usize,
    whole: u32,
    stores: &[f64],
    recipes: Option<&[usize]>,
    batches: &[Batch],
) -> Option<u32> {
    let land = &sim.land;
    let d = &sim.rules.catalog.goods[g];
    let all = |on: bool| Some(if on { whole } else { 0 });
    let made = recipes.unwrap_or(&[]);
    if let Some(p) = &d.power {
        return match p.source {
            PowerSource::Water => {
                let turning = land
                    .installations
                    .iter()
                    .enumerate()
                    .filter(|(i, x)| {
                        x.owner == owner && land.installation_kw(&sim.rules.land, *i) > 0.0
                    })
                    .count() as u32;
                Some(turning.min(whole))
            }
            PowerSource::Fuel => {
                let pits = land.engines.iter().filter(|e| e.owner == owner).count() as u32;
                let fuelled = p
                    .fuel
                    .is_some_and(|f| stores.get(f).copied().unwrap_or(0.0) > 0.01);
                if fuelled || worked_by_power(sim, made, batches) {
                    Some(whole)
                } else {
                    Some(pits.min(whole))
                }
            }
            PowerSource::Shaft => all(land.wires.hookups.iter().any(|h| {
                h.cause == civ_land::wire::Cause::Served
                    && h.served & 1 == 1
                    && land
                        .wires
                        .lines
                        .iter()
                        .any(|l| l.id == h.line && l.station == owner)
            })),
        };
    }
    if let Some(h) = &d.holder {
        return all(h
            .good
            .is_some_and(|x| stores.get(x).copied().unwrap_or(0.0) > 0.01));
    }
    if d.telegraph.is_some() {
        return all(land
            .wires
            .telegraphs
            .iter()
            .any(|t| (t.a == owner || t.b == owner) && t.whole() && !t.broken));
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
fn machines(sim: &Sim, stores: &[f64]) -> Vec<(usize, u32)> {
    sim.rules
        .catalog
        .goods
        .iter()
        .zip(stores)
        .enumerate()
        .filter(|(_, (d, held))| d.tool.as_ref().is_some_and(|t| t.fixed) && **held >= 1.0 - 1e-9)
        .map(|(g, (_, held))| (g, (held + 1e-9).floor() as u32))
        .collect()
}

/// `rev` over the whole machines each household and workshop holds: it changes when one is
/// finished, wears out, is mended or changes hands.
pub(crate) fn machines_rev(sim: &Sim, rev: u64) -> u64 {
    let fixed: Vec<usize> = sim
        .rules
        .catalog
        .goods
        .iter()
        .enumerate()
        .filter(|(_, d)| d.tool.as_ref().is_some_and(|t| t.fixed))
        .map(|(g, _)| g)
        .collect();
    let homes = sim.people.households.iter().map(|(_, h)| (h.id, &h.stores));
    let works = sim
        .people
        .firms
        .iter()
        .filter(|f| f.closed.is_none())
        .map(|f| (f.id, &f.stores));
    homes.chain(works).fold(rev, |rev, (id, stores)| {
        fixed
            .iter()
            .filter_map(|&g| {
                let whole = (stores.get(g).copied().unwrap_or(0.0) + 1e-9).floor() as u64;
                (whole > 0).then_some((g as u64) << 32 | whole)
            })
            .fold(rev, |rev, m| {
                rev.wrapping_mul(31)
                    .wrapping_add(id.get())
                    .wrapping_mul(31)
                    .wrapping_add(m)
            })
    })
}

/// The recipes workshop `f` has made something by in the last [`LATELY_DAYS`], by its books.
fn made_lately(sim: &Sim, f: &civ_agents::firm::Firm) -> Vec<usize> {
    let since = sim.now().minutes() - LATELY_DAYS * 1440;
    let goods: Vec<usize> = f
        .books
        .entries
        .iter()
        .filter(|e| e.kind == BookKind::Made && e.at.minutes() >= since)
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

/// Adds to `rows` the machines among one owner's stores.
fn add_machines(
    sim: &Sim,
    rows: &mut BTreeMap<usize, Installed>,
    owner: PermanentId,
    stores: &[f64],
    recipes: Option<&[usize]>,
    batches: &[Batch],
) {
    for (g, whole) in machines(sim, stores) {
        let d = &sim.rules.catalog.goods[g];
        let used = in_use(sim, owner, g, whole, stores, recipes, batches);
        let one = d.name.to_lowercase();
        let row = rows.entry(g).or_insert_with(|| Installed {
            key: d.id.clone(),
            many: many(&one),
            one,
            standing: 0,
            in_use: Some(0),
            why: why(d),
            works: d.power.is_some()
                || d.holder.is_some()
                || d.telegraph.is_some()
                || d.lift.is_some()
                || d.tool.as_ref().is_some_and(|t| t.crew > 1),
        });
        row.standing += whole;
        // One whose use is not known leaves the kind's use unknown, never understated.
        row.in_use = row.in_use.zip(used).map(|(a, b)| a + b);
    }
}

/// The machines one household or workshop holds.
pub fn machines_of(sim: &Sim, owner: PermanentId) -> Vec<Installed> {
    let mut rows = BTreeMap::new();
    if let Some(h) = sim.people.household(owner) {
        add_machines(sim, &mut rows, owner, &h.stores, None, &h.batches);
    } else if let Some(f) = sim.people.firm(owner).filter(|f| f.closed.is_none()) {
        let made = made_lately(sim, f);
        add_machines(sim, &mut rows, owner, &f.stores, Some(&made), &f.batches);
    }
    rows.into_values().collect()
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
    let mut out: BTreeMap<PermanentId, Vec<Installed>> = BTreeMap::new();
    let households = homes.iter().map(|(h, b)| (*h, *b));
    let firms = sim.people.firms.iter().filter_map(|f| {
        let at = works.get(&f.id).or_else(|| homes.get(&f.owner))?;
        Some((f.id, *at))
    });
    for (owner, at) in households.chain(firms) {
        for row in machines_of(sim, owner) {
            let here = out.entry(at).or_default();
            if let Some(same) = here.iter_mut().find(|m| m.key == row.key) {
                same.standing += row.standing;
                same.in_use = same.in_use.zip(row.in_use).map(|(a, b)| a + b);
            } else {
                here.push(row);
            }
        }
    }
    out
}

/// Every kind of machine, line and engine-driven vehicle that stands in settlement `place`, or
/// anywhere for `None`: the machines in the content's order, then the lines, then the vehicles.
/// A line is where its works, station or keeper is.
pub fn installed(sim: &Sim, place: Option<PermanentId>) -> Vec<Installed> {
    let here = |s: Option<PermanentId>| place.is_none() || s == place;
    let mut rows = BTreeMap::new();
    for (_, h) in sim.people.households.iter() {
        if here(h.settlement) {
            add_machines(sim, &mut rows, h.id, &h.stores, None, &h.batches);
        }
    }
    for f in sim.people.firms.iter() {
        if f.closed.is_none() && here(f.settlement) {
            let made = made_lately(sim, f);
            add_machines(sim, &mut rows, f.id, &f.stores, Some(&made), &f.batches);
        }
    }
    let mut out: Vec<Installed> = rows.into_values().collect();
    let land = &sim.land;
    let mut line =
        |key: &str, one: &str, why: &'static str, each: &mut dyn Iterator<Item = bool>| {
            let (mut standing, mut used) = (0, 0);
            for on in each {
                standing += 1;
                used += u32::from(on);
            }
            if standing > 0 {
                out.push(Installed {
                    key: key.to_owned(),
                    one: one.to_owned(),
                    many: many(one),
                    standing,
                    in_use: Some(used),
                    why,
                    works: true,
                });
            }
        };
    line(
        "gas_main",
        "gas main",
        "in use once laid whole, and not broken",
        &mut land
            .gas
            .mains
            .iter()
            .filter(|m| here(settlement_of(sim, m.works)))
            .map(|m| m.whole() && !m.broken),
    );
    line(
        "gas_home",
        "home on gas",
        "in use where its burners were lit when last asked for",
        &mut land
            .gas
            .connections
            .iter()
            .filter(|c| here(settlement_of(sim, c.household)))
            .map(|c| c.cause == civ_land::gas::Cause::Served && c.lit_until > 0 && !c.cut_off),
    );
    line(
        "current_line",
        "line of current",
        "in use once laid whole, and not broken",
        &mut land
            .wires
            .lines
            .iter()
            .filter(|l| l.length_m > 0.0 && here(settlement_of(sim, l.station)))
            .map(|l| l.whole() && !l.broken),
    );
    line(
        "current_home",
        "home on current",
        "in use where it had its current when last asked for",
        &mut land
            .wires
            .hookups
            .iter()
            .filter(|h| here(settlement_of(sim, h.household)))
            .map(|h| h.cause == civ_land::wire::Cause::Served && h.served & 1 == 1),
    );
    line(
        "telegraph_line",
        "telegraph line",
        "in use once strung whole, and not broken",
        &mut land
            .wires
            .telegraphs
            .iter()
            .filter(|t| here(settlement_of(sim, t.a)) || here(settlement_of(sim, t.b)))
            .map(|t| t.whole() && !t.broken),
    );
    line(
        "road_line",
        "road line",
        "in use while its cart runs to a timetable",
        &mut land
            .runs
            .roads
            .iter()
            .filter(|r| here(settlement_of(sim, r.operator)))
            .map(|r| r.runs_a_day > 0),
    );
    for (v, def) in sim.rules.catalog.vehicles.iter().enumerate() {
        if def.engine.is_none() {
            continue;
        }
        let one = def.name.to_lowercase();
        line(
            &def.id,
            &one,
            "in use while it is out or on a run",
            &mut land
                .carts
                .list
                .iter()
                .chain(&land.wagons.list)
                .filter(|x| {
                    usize::from(x.vehicle) == v && x.made() && here(settlement_of(sim, x.owner))
                })
                .map(|x| crate::frames::vehicles::out_or_running(sim, x)),
        );
    }
    out
}

/// What settlement `s`'s standing buildings are of: the walls in words with how many, the most
/// first, and the most storeys any has.
pub fn walls_of(sim: &Sim, s: PermanentId) -> (Vec<(String, u32)>, u8) {
    let mut walls: BTreeMap<String, u32> = BTreeMap::new();
    let mut storeys = 0;
    for b in &sim.land.buildings {
        let at = b.settlement.or_else(|| settlement_of(sim, b.household));
        if at == Some(s) && b.finished() && b.standing() {
            *walls.entry(walls_words(sim, b)).or_default() += 1;
            storeys = storeys.max(b.spec.storeys);
        }
    }
    let mut walls: Vec<_> = walls.into_iter().collect();
    walls.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    (walls, storeys)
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
    let (walls, storeys) = walls_of(sim, s);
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
    let things: Vec<String> = installed(sim, Some(s))
        .iter()
        .map(Installed::words)
        .collect();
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
