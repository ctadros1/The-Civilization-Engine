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
use civ_agents::market::month_of;
use civ_agents::params::{GoodDef, PowerSource};
use civ_agents::person::Household;
use civ_agents::population::{DriveBy, Population};
use civ_agents::{make, rules::wall_kind};
use civ_core::PermanentId;
use civ_grammar::{ProgramRules, frame_params};
use civ_land::Building;
use civ_land::trains::RunState;
use civ_land::ways::Keeper;

use crate::Sim;

/// The most of a machine that wear may have taken while it is still told as standing (a display
/// convention): every session at a machine leaves it a little under whole until it is mended, and
/// one much under whole is still being built.
const WORN: f64 = 0.1;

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
    /// How many stand, finished.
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

/// Whether workshop `f`'s books show fixed good `g` at work this month or last: worn by it, and
/// everything put in and something made by one of `recipes`, those it does a tool's work in, or a
/// batch of one under way. A session at a machine wears it even where a missing hand idles it, so
/// the wear alone does not tell; and a good made does not tell by which way it was made, so what
/// was made alone does not either.
fn worked(sim: &Sim, f: &Firm, g: usize, recipes: &[usize]) -> bool {
    let since = month_of(sim.now()).saturating_sub(1);
    f.books
        .months
        .iter()
        .rev()
        .take_while(|m| m.month >= since)
        .filter(|m| m.amount(BookKind::Used, g as u16) > 0.0)
        .any(|m| {
            recipes.iter().any(|&r| {
                let recipe = &sim.rules.catalog.recipes[r];
                let booked = |kind| move |&(x, _): &(usize, f64)| m.amount(kind, x as u16) > 0.0;
                f.batches.iter().any(|b| b.recipe == r)
                    || recipe.inputs.iter().all(booked(BookKind::Used))
                        && recipe.outputs.iter().any(booked(BookKind::Made))
            })
        })
}

/// How many machines `held` of a good is.
fn count_of(held: f64) -> u32 {
    (held.max(0.0) + WORN + 1e-9).floor() as u32
}

/// The station standing among `stores` that does tool `t`'s work: the longest-lived, as
/// [`make::wear`] takes it.
fn station(sim: &Sim, stores: &[f64], t: usize) -> Option<usize> {
    let goods = &sim.rules.catalog.goods;
    let life = |g: usize| goods[g].tool.as_ref().map_or(0.0, |x| x.life_h);
    make::serving(goods, t)
        .filter(|&g| count_of(stores.get(g).copied().unwrap_or(0.0)) > 0)
        .max_by(|&a, &b| life(a).total_cmp(&life(b)).then(b.cmp(&a)))
}

/// How many of household `h`'s batches under way fixed good `g` works in.
fn batches_in(sim: &Sim, h: &Household, g: usize) -> u32 {
    h.batches
        .iter()
        .filter_map(|b| sim.rules.catalog.recipes.get(b.recipe))
        .filter(|r| {
            r.tools
                .iter()
                .any(|&t| station(sim, &h.stores, t) == Some(g))
        })
        .count() as u32
}

/// How use is told, by what kind of machine it is.
fn why(d: &GoodDef) -> &'static str {
    match (&d.power, &d.holder, &d.telegraph) {
        (Some(p), _, _) => match p.source {
            PowerSource::Water => "in use while its river turns it",
            PowerSource::Shaft => "in use where a home had its current when last asked for",
            PowerSource::Fuel if p.fuel.is_some() => {
                "in use where a home had its current when last asked for or, where it sends none, it \
                 has turned something today; not counted where a wheel turns the same dynamo"
            }
            PowerSource::Sky | PowerSource::Current => "in use where it has turned something today",
            PowerSource::Fuel => "in use where it is set at a pit to pump it",
        },
        (_, Some(_), _) => "in use while it holds gas",
        (_, _, Some(_)) => "in use where a whole line runs from it",
        _ => {
            "in use where a workshop's books show it at work this month or last; not counted where \
             a workshop works with several, nor a household's but for a batch under way in it"
        }
    }
}

/// What the use of machines is told by, gathered once over the world's works so that no owner's
/// machines are looked up through all of them.
struct Uses {
    /// The goods the content marks as fixed, each with the recipes it does a tool's work in.
    fixed: Vec<(usize, Vec<usize>)>,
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
        let (land, catalog) = (&sim.land, &sim.rules.catalog);
        let mut works_in: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (r, recipe) in catalog.recipes.iter().enumerate() {
            for g in recipe
                .tools
                .iter()
                .flat_map(|&t| make::serving(&catalog.goods, t))
            {
                works_in.entry(g).or_default().push(r);
            }
        }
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
            fixed: catalog
                .goods
                .iter()
                .enumerate()
                .filter(|(_, d)| d.tool.as_ref().is_some_and(|t| t.fixed))
                .map(|(g, _)| (g, works_in.remove(&g).unwrap_or_default()))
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

/// Whose machines are told.
#[derive(Clone, Copy)]
enum Owner<'a> {
    Home(&'a Household),
    Work(&'a Firm),
}

impl Owner<'_> {
    fn id(&self) -> PermanentId {
        match self {
            Owner::Home(h) => h.id,
            Owner::Work(f) => f.id,
        }
    }

    fn stores(&self) -> &[f64] {
        match self {
            Owner::Home(h) => &h.stores,
            Owner::Work(f) => &f.stores,
        }
    }
}

/// Whether `id` sends current along a line.
fn keeps_station(sim: &Sim, id: PermanentId) -> bool {
    sim.land.wires.lines.iter().any(|l| l.station == id)
}

/// How many of the `whole` machines `g` that `owner` holds are in use now, `recipes` being those
/// it does a tool's work in; `None` where the kernel cannot say.
fn in_use(
    sim: &Sim,
    uses: &Uses,
    owner: Owner<'_>,
    (g, recipes): (usize, &[usize]),
    whole: u32,
) -> Option<u32> {
    let d = &sim.rules.catalog.goods[g];
    let id = owner.id();
    let all = |on: bool| Some(if on { whole } else { 0 });
    let count = |of: &BTreeMap<PermanentId, u32>| of.get(&id).copied().unwrap_or(0).min(whole);
    if let Some(p) = &d.power {
        let gave = sim
            .people
            .drive_day(id, sim.now().day_index())
            .and_then(|x| x.given.get(&DriveBy::Good(g as u16)))
            .is_some_and(|kwh| *kwh > 0.0);
        return match p.source {
            PowerSource::Water => Some(count(&uses.turning)),
            // An engine that burns one named fuel turns a dynamo by what its owner's wheels do
            // not give, or, where it keeps no station, a machine; any other pumps a pit.
            PowerSource::Fuel if p.fuel.is_some() && gave && !keeps_station(sim, id) => all(true),
            PowerSource::Sky | PowerSource::Current => all(gave),
            PowerSource::Fuel if p.fuel.is_some() => match uses.served.contains(&id) {
                true if uses.turning.contains_key(&id) => None,
                served => all(served),
            },
            PowerSource::Fuel => Some(count(&uses.pits)),
            PowerSource::Shaft => all(uses.served.contains(&id)),
        };
    }
    if let Some(h) = &d.holder {
        return all(h
            .good
            .is_some_and(|x| owner.stores().get(x).copied().unwrap_or(0.0) > 0.01));
    }
    if d.telegraph.is_some() {
        return all(uses.telegraphs.contains(&id));
    }
    match owner {
        // What no recipe takes (a lift, a settling tank) no book tells the use of.
        _ if recipes.is_empty() => None,
        // The books tell the kind at work, not how many of it.
        Owner::Work(f) if worked(sim, f, g, recipes) => (whole == 1).then_some(1),
        Owner::Work(_) => Some(0),
        Owner::Home(h) => (batches_in(sim, h, g) >= whole).then_some(whole),
    }
}

/// The machines in `stores`: good, the recipes it works in and how many stand. A machine part
/// built is not counted; one a little worn by its work is ([`WORN`]).
fn machines<'u>(uses: &'u Uses, stores: &[f64]) -> Vec<(usize, &'u [usize], u32)> {
    uses.fixed
        .iter()
        .filter_map(|(g, recipes)| {
            let n = count_of(stores.get(*g).copied().unwrap_or(0.0));
            (n > 0).then_some((*g, recipes.as_slice(), n))
        })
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

/// The machines `owner` holds, by their good, in the content's order; none of a workshop closed.
fn held(sim: &Sim, uses: &Uses, owner: Owner<'_>) -> Vec<(usize, Installed)> {
    if matches!(owner, Owner::Work(f) if f.closed.is_some()) {
        return Vec::new();
    }
    machines(uses, owner.stores())
        .into_iter()
        .map(|(g, recipes, whole)| {
            let d = &sim.rules.catalog.goods[g];
            let one = d.name.to_lowercase();
            let row = Installed {
                key: d.id.clone(),
                many: many(&one),
                one,
                standing: whole,
                in_use: in_use(sim, uses, owner, (g, recipes), whole),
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

/// The machines one household or workshop holds.
pub fn machines_of(sim: &Sim, owner: PermanentId) -> Vec<Installed> {
    let uses = Uses::of(sim);
    let rows = if let Some(h) = sim.people.household(owner) {
        held(sim, &uses, Owner::Home(h))
    } else if let Some(f) = sim.people.firm(owner) {
        held(sim, &uses, Owner::Work(f))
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
            for (g, row) in held(sim, &uses, Owner::Home(h)) {
                add(out.entry(*at).or_default(), g, row);
            }
        }
    }
    for f in &sim.people.firms {
        if let Some(at) = works.get(&f.id).or_else(|| homes.get(&f.owner)) {
            for (g, row) in held(sim, &uses, Owner::Work(f)) {
                add(out.entry(*at).or_default(), g, row);
            }
        }
    }
    out.into_iter()
        .map(|(b, rows)| (b, rows.into_values().collect()))
        .collect()
}

/// Which places are told.
#[derive(Clone, Copy, PartialEq)]
enum Places {
    /// The whole world, together.
    Together,
    /// Each settlement apart.
    Each,
    /// One settlement alone: what stands elsewhere is passed over before it is looked into.
    One(PermanentId),
}

impl Places {
    /// Where something in settlement `s` is told: under what name, if at all.
    fn at(self, s: Option<PermanentId>) -> Option<Option<PermanentId>> {
        match self {
            Places::Together => Some(None),
            Places::Each => s.map(Some),
            Places::One(only) => (s == Some(only)).then_some(s),
        }
    }
}

/// Every kind of machine, line and engine-driven vehicle that stands in settlement `place`, or
/// anywhere for `None`: the machines in the content's order, then the lines, then the vehicles.
/// A line is where its works, station or keeper is.
pub fn installed(sim: &Sim, place: Option<PermanentId>) -> Vec<Installed> {
    installed_by(sim, place.map_or(Places::Together, Places::One))
        .remove(&place)
        .unwrap_or_default()
}

/// The settlement of each polity, by the polity's id.
fn polity_places(sim: &Sim) -> BTreeMap<PermanentId, PermanentId> {
    sim.people
        .polities
        .iter()
        .map(|p| (p.id, p.settlement))
        .collect()
}

/// What stands in the `places` told, in one pass over the world however many settlements it has.
fn installed_by(sim: &Sim, places: Places) -> BTreeMap<Option<PermanentId>, Vec<Installed>> {
    let uses = Uses::of(sim);
    // Under each place: machines, lines and vehicles, each in its own order.
    let mut rows: BTreeMap<(Option<PermanentId>, u8, usize), Installed> = BTreeMap::new();
    for (_, h) in sim.people.households.iter() {
        if let Some(at) = places.at(h.settlement) {
            for (g, row) in held(sim, &uses, Owner::Home(h)) {
                add(&mut rows, (at, 0, g), row);
            }
        }
    }
    let mut firms: BTreeMap<PermanentId, Option<PermanentId>> = BTreeMap::new();
    for f in &sim.people.firms {
        firms.insert(f.id, f.settlement);
        if let Some(at) = places.at(f.settlement) {
            for (g, row) in held(sim, &uses, Owner::Work(f)) {
                add(&mut rows, (at, 0, g), row);
            }
        }
    }
    let polities = polity_places(sim);
    // The settlement a line or a vehicle is told in: its keeper's, a household's, a workshop's or
    // a polity's.
    let of = |owner: PermanentId| {
        sim.people
            .household(owner)
            .and_then(|h| h.settlement)
            .or_else(|| firms.get(&owner).copied().flatten())
            .or_else(|| polities.get(&owner).copied())
    };
    // A line counts once it is laid whole, as a machine once it is built.
    let mut line = |place: Option<PermanentId>, n: usize, on: bool| {
        let Some(at) = places.at(place) else {
            return;
        };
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
        add(&mut rows, (at, 1, n), row);
    };
    let land = &sim.land;
    for m in land.gas.mains.iter().filter(|m| m.whole()) {
        line(of(m.works), 0, !m.broken);
    }
    for c in &land.gas.connections {
        let lit = c.cause == civ_land::gas::Cause::Served && c.lit_until > 0 && !c.cut_off;
        line(of(c.household), 1, lit);
    }
    let strung = |l: &&civ_land::wire::Line| l.length_m > 0.0 && l.whole();
    for l in land.wires.lines.iter().filter(strung) {
        line(of(l.station), 2, !l.broken);
    }
    for h in &land.wires.hookups {
        line(of(h.household), 3, had_current(h));
    }
    for t in land.wires.telegraphs.iter().filter(|t| t.whole()) {
        // In both the places it joins, once in each; in the whole world, once.
        let mut ends = BTreeSet::from([of(t.a), of(t.b)]);
        if places == Places::Together {
            ends = BTreeSet::from([None]);
        }
        for place in ends {
            line(place, 4, !t.broken);
        }
    }
    for r in &land.runs.roads {
        line(of(r.operator), 5, r.runs_a_day > 0);
    }
    // Where wagons and rail engines stand, and the lines trains are under way on.
    let stock: BTreeSet<u32> = land
        .wagons
        .list
        .iter()
        .filter(|x| x.made())
        .map(|x| x.at)
        .collect();
    let running: BTreeSet<PermanentId> = land
        .runs
        .list
        .iter()
        .filter(|r| !matches!(r.state, RunState::Arrived { .. }))
        .map(|r| r.way)
        .collect();
    for w in land.ways.list.iter().filter(|w| Population::laid_whole(w)) {
        let place = w.segments.first().and_then(|s| match s.keeper {
            Keeper::Household(k) | Keeper::Polity(k) => of(k),
            Keeper::Nobody => None,
        });
        let on = running.contains(&w.id)
            || !stock.is_empty()
                && w.segments
                    .iter()
                    .flat_map(|s| &s.cells)
                    .any(|c| stock.contains(c));
        line(place, 6, on);
    }
    for x in land.carts.list.iter().chain(&land.wagons.list) {
        let v = usize::from(x.vehicle);
        let Some(def) = sim.rules.catalog.vehicles.get(v) else {
            continue;
        };
        if def.engine.is_none() || !x.made() {
            continue;
        }
        let Some(at) = places.at(of(x.owner)) else {
            continue;
        };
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
        add(&mut rows, (at, 2, v), row);
    }
    let mut out: BTreeMap<Option<PermanentId>, Vec<Installed>> = BTreeMap::new();
    for ((place, _, _), row) in rows {
        out.entry(place).or_default().push(row);
    }
    out
}

/// The kinds of line, each told once it is laid whole, in the order told: name for tests, one of
/// it, and how its use is told.
const LINES: [(&str, &str, &str); 7] = [
    ("gas_main", "gas main", "in use unless it is broken"),
    (
        "gas_home",
        "home on gas",
        "in use where its burners were lit when last asked for",
    ),
    (
        "current_line",
        "line of current",
        "in use unless it is broken",
    ),
    (
        "current_home",
        "home on current",
        "in use where it had its current when last asked for",
    ),
    (
        "telegraph_line",
        "telegraph line",
        "in use unless it is broken",
    ),
    (
        "road_line",
        "road line",
        "in use while its cart runs to a timetable",
    ),
    (
        "track_line",
        "line of track",
        "in use while a wagon or an engine stands or runs on it",
    ),
];

/// A settlement's standing buildings: how many have each kind of walls and how many are of each
/// program, both in words, and the most storeys any has.
#[derive(Default)]
struct Built {
    walls: BTreeMap<String, u32>,
    programs: BTreeMap<String, u32>,
    storeys: u8,
}

/// What a building is, by its program's name in the content: "hut", "works hall".
fn program_words(sim: &Sim, b: &Building) -> String {
    let catalog = &sim.rules.catalog;
    catalog
        .building_index(&b.spec.program)
        .and_then(|i| catalog.buildings.get(i))
        .map(|d| d.name.to_lowercase())
        .unwrap_or_default()
}

/// The standing buildings of each settlement told, in one pass over them: a building raised
/// together stands in its polity's settlement.
fn built_by(sim: &Sim, places: Places) -> BTreeMap<PermanentId, Built> {
    let polities = polity_places(sim);
    let mut out: BTreeMap<PermanentId, Built> = BTreeMap::new();
    for b in &sim.land.buildings {
        let at = b
            .settlement
            .or_else(|| sim.people.household(b.household).and_then(|h| h.settlement))
            .or_else(|| b.polity.and_then(|p| polities.get(&p).copied()));
        if !(b.finished() && b.standing()) {
            continue;
        }
        if let Some(s) = places.at(at).flatten() {
            let built = out.entry(s).or_default();
            *built.walls.entry(walls_words(sim, b)).or_default() += 1;
            *built.programs.entry(program_words(sim, b)).or_default() += 1;
            built.storeys = built.storeys.max(b.spec.storeys);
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

/// Kinds with how many there are of each, the most first: "wattle and daub (8) and rubble (2)". A
/// count in brackets, since a program's name may be a plural already ("rooms").
fn counted(kinds: BTreeMap<String, u32>) -> String {
    let mut kinds: Vec<_> = kinds.into_iter().collect();
    kinds.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let words: Vec<String> = kinds.iter().map(|(k, n)| format!("{k} ({n})")).collect();
    and_list(&words)
}

/// Settlement `s` described by what stands there: "Walls of wattle and daub (8) and fired brick
/// (2), up to 2 storeys: hut (7), workshop (2) and works hall (1); 1 water wheel, 4 ovens and 1
/// line of current."
pub fn describe(sim: &Sim, s: PermanentId) -> String {
    description(
        built_by(sim, Places::One(s)).remove(&s).unwrap_or_default(),
        &installed(sim, Some(s)),
    )
}

/// Every settlement so described, in the world's order, in one pass over the world.
pub fn describe_all(sim: &Sim) -> Vec<String> {
    let (mut built, mut stands) = (built_by(sim, Places::Each), installed_by(sim, Places::Each));
    sim.land
        .settlements
        .iter()
        .map(|s| {
            description(
                built.remove(&s.id).unwrap_or_default(),
                &stands.remove(&Some(s.id)).unwrap_or_default(),
            )
        })
        .collect()
}

fn description(built: Built, stands: &[Installed]) -> String {
    let built = if built.walls.is_empty() {
        "No finished building stands".to_owned()
    } else {
        let high = match built.storeys {
            0 | 1 => "one storey high".to_owned(),
            n => format!("up to {n} storeys"),
        };
        format!(
            "Walls of {}, {high}: {}",
            counted(built.walls),
            counted(built.programs)
        )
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
    fn buildings_are_counted_by_their_walls_and_by_what_they_are() {
        assert_eq!(
            description(Built::default(), &[]),
            "No finished building stands; no machine stands."
        );
        let of = |rows: &[(&str, u32)]| rows.iter().map(|&(k, n)| (k.to_owned(), n)).collect();
        let mut built = Built {
            walls: of(&[("wattle and daub", 1)]),
            programs: of(&[("hut", 1)]),
            storeys: 1,
        };
        assert_eq!(
            description(built, &[]),
            "Walls of wattle and daub (1), one storey high: hut (1); no machine stands."
        );
        built = Built {
            walls: of(&[("fired brick", 2), ("wattle and daub", 9)]),
            programs: of(&[
                ("hut", 8),
                ("power house", 1),
                ("rooms", 1),
                ("works hall", 1),
            ]),
            storeys: 3,
        };
        assert_eq!(
            description(built, &[]),
            "Walls of wattle and daub (9) and fired brick (2), up to 3 storeys: hut (8), \
             power house (1), rooms (1) and works hall (1); no machine stands."
        );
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
