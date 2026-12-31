//! Whether people could ever come by what the content offers, worked out from the content alone
//! (slice B02; `docs/briefs/breadth-first.md` §2, §3 and §7): which techniques can be found from
//! the founders' crafts, by the cheapest route, in how many hours; which of them ask for goods
//! nobody would want before they are known, nor could make a handful of; which goods do nothing;
//! and which nobody could put a cost to. The loader refuses content by it (E3008 to E3011), and
//! `cargo run --release -p civ-sim --example reach` prints it.
//!
//! It says what is open, never what will happen: nobody in a world reads it.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use civ_agents::effects::Verb;
use civ_agents::knowledge::{AtHand, HANDFUL_STEPS, handful};
use civ_agents::make;
use civ_agents::params::{Behavior, Catalog, GoodUse, RecipeDef};
use civ_land::LandParams;
use civ_land::fields::FieldTask;

/// The ores the report weighs a route by, as they are gathered or dug.
pub const ORES: [&str; 2] = ["core:good/iron_ore", "core:good/copper_ore"];

/// The most hours of trying to a median find a technique of any pack but the core may ask: the
/// hardest of the core's own (`docs/briefs/breadth-first.md` §3).
pub const MAX_E50_H: f64 = 600_000.0;

/// The report's assumptions (`docs/briefs/breadth-first.md` §3), openly the least a real world
/// takes: the share of people who are grown, the share of those who try, and the hours a year
/// each gives to it, all of it at the right thing, and every find shared at once.
const GROWN: f64 = 0.7;
const TRYING: f64 = 1.0 / 3.0;
const TRYING_H_YEAR: f64 = 100.0;

/// Steps back from a tool that a household wants what it is made of
/// (`civ_agents::population::market`, `MATERIAL_DEPTH`).
const MATERIAL_DEPTH: u32 = 3;

/// Goods the kernel builds with by their ids, which no content table names.
const BUILT_WITH: [&str; 1] = ["core:good/roof_tile"];

/// Kilograms of each of [`ORES`].
pub type OreKg = [f64; 2];

/// The cheapest route found from the founders' crafts to a technique.
#[derive(Clone, Debug, PartialEq)]
pub struct Route {
    /// What must be found on the way, itself included, by index in the techniques.
    pub finds: Vec<usize>,
    /// Hours of trying the finds take on average, added up: each its `e50_h / ln 2`.
    pub hours: f64,
    /// Ore the work it is tried at takes along the whole route: one unit of each, and one of each
    /// tool any of them needs.
    pub ore_to_find: OreKg,
    /// Ore in the one thing it opens that takes the most.
    pub ore_to_make: OreKg,
}

/// How one technique can be come by.
#[derive(Clone, Debug, PartialEq)]
pub struct TechniqueReach {
    /// Founders bring it.
    pub founders: bool,
    /// The cheapest route found; `None` where there is none, and empty for a founders' craft.
    pub route: Option<Route>,
    /// Goods it must be tried with that nobody would want before it is known, nor could make a
    /// handful of, by index.
    pub unwanted: Vec<usize>,
    /// Everything it is tried in is work nobody would do before it is known.
    pub idle_work: bool,
}

/// What the content's own rules say can be come by.
#[derive(Clone, Debug, PartialEq)]
pub struct Reach {
    /// By index in the catalogue's techniques.
    pub techniques: Vec<TechniqueReach>,
    /// Goods with no use, by index: byproducts, in the core.
    pub idle_goods: Vec<usize>,
    /// Goods no household could put a cost to in its own hours, by index.
    pub uncosted_goods: Vec<usize>,
}

/// A fixed tool nobody wants, so work at it is never done.
fn unwanted_tool(catalog: &Catalog, g: usize) -> bool {
    catalog.goods[g]
        .tool
        .as_ref()
        .is_some_and(|t| t.fixed && t.per_worker <= 0.0)
}

/// A way of bringing a good home that is no recipe's.
struct Way {
    /// What must be done, by activity index: one of each group (a crop's sowing, its reaping).
    work: Vec<Vec<usize>>,
    /// The tool it is what is left of, as that wears away.
    from: Option<usize>,
}

/// How each good comes to people but by a recipe, by index in the goods.
struct Sources {
    /// Gathering, digging, picking over and growing it. The work may ask a technique of its own, as
    /// digging coal does.
    ways: Vec<Vec<Way>>,
    /// Nothing people do brings it: the kernel hands it out (provisions, notes, refuse, sludge).
    handed: Vec<bool>,
    /// The land lays down deposits of it, so a settlement may know where it lies.
    ground: Vec<bool>,
}

impl Sources {
    fn of(catalog: &Catalog, land: &LandParams) -> Sources {
        let n = catalog.goods.len();
        let mut ways: Vec<Vec<Way>> = (0..n).map(|_| Vec::new()).collect();
        let mut handed = vec![true; n];
        for &(g, _) in catalog.recipes.iter().flat_map(|r| &r.outputs) {
            handed[g] = false;
        }
        for r in &land.resources {
            handed[r.good] = false;
        }
        for (a, d) in catalog.activities.iter().enumerate() {
            let gathered = d.resource.map(|r| land.resources[r].good);
            for g in gathered.into_iter().chain(d.digs) {
                ways[g].push(Way {
                    work: vec![vec![a]],
                    from: None,
                });
            }
        }
        // What lies whole in a heap: the ash of a fire, and what is left of a worn tool.
        for g in 0..n {
            let tools: Vec<usize> = catalog
                .goods
                .iter()
                .enumerate()
                .filter(|(_, d)| {
                    let scrap = d.tool.as_ref().and_then(|t| t.scrap);
                    scrap.is_some_and(|(left, _)| left == g)
                })
                .map(|(t, _)| t)
                .collect();
            handed[g] &= tools.is_empty();
            let picked: Vec<usize> = (0..catalog.activities.len())
                .filter(|&a| catalog.activities[a].picks == Some(g))
                .collect();
            if picked.is_empty() {
                continue;
            }
            let from = if tools.is_empty() {
                vec![None]
            } else {
                tools.into_iter().map(Some).collect()
            };
            ways[g].extend(from.into_iter().map(|from| Way {
                work: vec![picked.clone()],
                from,
            }));
        }
        // An untended crop still yields something, and few are manured.
        let field = || -> Vec<Vec<usize>> {
            [
                FieldTask::Prepare,
                FieldTask::Sow,
                FieldTask::Reap,
                FieldTask::Carry,
                FieldTask::Thresh,
            ]
            .into_iter()
            .map(|task| {
                (0..catalog.activities.len())
                    .filter(|&a| catalog.activities[a].task == Some(task))
                    .collect::<Vec<usize>>()
            })
            .filter(|acts| !acts.is_empty())
            .collect()
        };
        for c in &catalog.crops {
            let straw = c.straw.map(|(g, _)| g);
            for g in [c.good, c.seed_good].into_iter().chain(straw) {
                ways[g].push(Way {
                    work: field(),
                    from: None,
                });
            }
        }
        for (g, w) in ways.iter().enumerate() {
            handed[g] &= w.is_empty();
        }
        let mut ground = vec![false; n];
        for d in &land.deposits {
            ground[d.good] = true;
        }
        Sources {
            ways,
            handed,
            ground,
        }
    }
}

/// The recipe each good is first made by where `known` techniques are known, each worked from
/// goods had before it, so following it back always ends; and whether each good is to be had. A
/// good is had where the work of one of its [`Way`]s is done, or a recipe that makes it worked: its
/// technique known, its inputs and tools to be had, and no fixed tool asked for that nobody wants
/// (`per_worker` 0).
fn ways(catalog: &Catalog, sources: &Sources, known: &[bool]) -> (Vec<Option<usize>>, Vec<bool>) {
    let mut had = sources.handed.clone();
    let mut by = vec![None; catalog.goods.len()];
    loop {
        let mut more = false;
        for (g, ways) in sources.ways.iter().enumerate() {
            let brought = |w: &Way| {
                w.from.is_none_or(|t| had[t])
                    && w.work
                        .iter()
                        .all(|acts| acts.iter().any(|&a| done(catalog, a, known, &had)))
            };
            if !had[g] && ways.iter().any(brought) {
                had[g] = true;
                more = true;
            }
        }
        for (ri, r) in catalog.recipes.iter().enumerate() {
            if works(catalog, r, known, &had) {
                for &(g, _) in &r.outputs {
                    if !had[g] {
                        had[g] = true;
                        by[g] = Some(ri);
                        more = true;
                    }
                }
            }
        }
        if !more {
            return (by, had);
        }
    }
}

/// Whether activity `a` can be done: its technique known, its tools to be had, and its recipe
/// worked.
fn done(catalog: &Catalog, a: usize, known: &[bool], had: &[bool]) -> bool {
    let a = &catalog.activities[a];
    a.technique.is_none_or(|t| known[t])
        && a.tools
            .iter()
            .all(|&g| had[g] && !unwanted_tool(catalog, g))
        && a.recipe
            .is_none_or(|r| works(catalog, &catalog.recipes[r], known, had))
}

fn works(catalog: &Catalog, r: &RecipeDef, known: &[bool], had: &[bool]) -> bool {
    r.technique.is_none_or(|t| known[t])
        && r.inputs
            .iter()
            .chain(&r.session_inputs)
            .all(|&(g, _)| had[g])
        && r.tools
            .iter()
            .all(|&g| had[g] && !unwanted_tool(catalog, g))
}

/// The techniques that people who begin with the `founders`' crafts alone can come to know, those
/// crafts included, with technique `barred` never found. A technique is findable where, of what
/// can already be known: one of its routes (`requires`) is wholly known; some work it is tried in
/// is done ([`done`]); each good it needs at home is to be had ([`ways`]); and each it needs known in
/// the ground lies there, whether or not anyone can dig it yet. It says a route is open, not that
/// anyone would want the goods it is tried at before they know it ([`TechniqueReach::unwanted`] says
/// that).
fn open_to(
    catalog: &Catalog,
    sources: &Sources,
    founders: &[usize],
    barred: Option<usize>,
) -> Vec<bool> {
    let mut known = vec![false; catalog.techniques.len()];
    for &t in founders {
        known[t] = true;
    }
    loop {
        let (_, had) = ways(catalog, sources, &known);
        let mut more = false;
        for (t, d) in catalog.techniques.iter().enumerate() {
            if known[t] || barred == Some(t) {
                continue;
            }
            let route =
                d.requires.is_empty() || d.requires.iter().any(|r| r.iter().all(|&u| known[u]));
            if route
                && d.tried_in.iter().any(|&a| done(catalog, a, &known, &had))
                && d.needs.iter().all(|&g| had[g])
                && d.needs_known.iter().all(|&g| sources.ground[g])
            {
                known[t] = true;
                more = true;
            }
        }
        if !more {
            return known;
        }
    }
}

/// Techniques of `catalog` that are neither one of the `founders`' crafts nor findable by people
/// who begin with those crafts alone, by id.
pub fn beyond_finding(catalog: &Catalog, land: &LandParams, founders: &[usize]) -> Vec<String> {
    let sources = Sources::of(catalog, land);
    catalog
        .techniques
        .iter()
        .zip(open_to(catalog, &sources, founders, None))
        .filter(|(_, known)| !known)
        .map(|(d, _)| d.id.clone())
        .collect()
}

/// Goods some household would gather, dig or make for a use of its own where `known` techniques
/// are known, as the kernel decides it today (`population.rs`, `best_make` and the needs before
/// it): food; a fuel gathered or dug that its hearth may burn; tools for work it does, and what
/// they are made of; what a store it can make is plaited or thrown from; what its homes, boats and
/// lines are built of; and a good with a live effect but `know`. A slice that makes people want more says so
/// here. Goods only a law or a works wants are left out.
fn wanted(
    catalog: &Catalog,
    land: &LandParams,
    programs: &[usize],
    sources: &Sources,
    known: &[bool],
    live: &[Verb],
) -> Vec<bool> {
    let knows = |t: usize| known[t];
    let open = |t: Option<usize>| t.is_none_or(knows);
    let goods = &catalog.goods;
    let mut out = vec![false; goods.len()];
    // The most steps back from a tool each good has been followed with.
    let mut followed: Vec<Option<u32>> = vec![None; goods.len()];
    let made_here = |g: usize| {
        catalog
            .recipes
            .iter()
            .any(|r| open(r.technique) && r.outputs.iter().any(|&(o, _)| o == g))
    };
    fn toward(
        catalog: &Catalog,
        known: &[bool],
        out: &mut [bool],
        followed: &mut [Option<u32>],
        g: usize,
        depth: u32,
    ) {
        out[g] = true;
        if followed[g].is_some_and(|d| d >= depth) {
            return;
        }
        followed[g] = Some(depth);
        if depth == 0 {
            return;
        }
        for r in &catalog.recipes {
            if r.technique.is_none_or(|t| known[t]) && r.outputs.iter().any(|&(o, _)| o == g) {
                for &(i, _) in r.inputs.iter().chain(&r.session_inputs) {
                    toward(catalog, known, out, followed, i, depth - 1);
                }
            }
        }
    }
    let grown = [30.0, 30.0];
    let mut tools: Vec<bool> = make::tool_wants_for(catalog, &grown, 15.0, &knows)
        .into_iter()
        .map(|w| w > 0.0)
        .collect();
    for (g, d) in goods.iter().enumerate() {
        // A lamp it can make is wanted for its evenings; a good with a live effect for that, but
        // for what helps people find things out (`know`), which nobody sets out to get yet.
        let lamp = d.light.as_ref().is_some_and(|l| !l.piped);
        let mut effects = catalog.effects.of(g);
        let effect = effects.any(|e| e.verb != Verb::Know && live.contains(&e.verb));
        if (lamp || effect) && made_here(g) {
            tools[g] = true;
        }
    }
    for (g, d) in goods.iter().enumerate() {
        if d.tool
            .as_ref()
            .and_then(|t| t.serves)
            .is_some_and(|s| tools[s])
        {
            tools[g] = true;
        }
    }
    let brought = |g: usize| {
        land.resources.iter().any(|r| r.good == g)
            || catalog.activities.iter().any(|a| a.digs == Some(g))
    };
    for (g, d) in goods.iter().enumerate() {
        let eaten = d.purpose == GoodUse::Food;
        let burnt = d.purpose == GoodUse::Fuel
            && brought(g)
            && d.fuel.as_ref().is_some_and(|f| open(f.technique));
        if eaten || burnt {
            out[g] = true;
        }
        if tools[g] {
            out[g] = true;
            for r in &catalog.recipes {
                if open(r.technique) && r.outputs.iter().any(|&(o, _)| o == g) {
                    for &(i, _) in &r.inputs {
                        toward(catalog, known, &mut out, &mut followed, i, MATERIAL_DEPTH);
                    }
                }
            }
            if let Some(fuel) = d.light.as_ref().and_then(|l| l.fuel) {
                toward(catalog, known, &mut out, &mut followed, fuel, 0);
            }
        }
        // What a store is made of is brought home; what of it is made is not followed here.
        if d.store.is_some() && made_here(g) {
            out[g] = true;
            for r in &catalog.recipes {
                if open(r.technique) && r.outputs.iter().any(|&(o, _)| o == g) {
                    for &(i, _) in r
                        .inputs
                        .iter()
                        .filter(|&&(i, _)| !sources.ways[i].is_empty())
                    {
                        out[i] = true;
                    }
                }
            }
        }
    }
    for b in programs.iter().filter_map(|&b| catalog.buildings.get(b)) {
        if !open(b.technique) {
            continue;
        }
        for (slot, &g) in b.materials.iter().enumerate() {
            // A steel skeleton and a cast frame are designed only by those who know them.
            let system = match u8::try_from(slot) {
                Ok(civ_grammar::frame::frame_materials::FRAME) => b.systems[3],
                Ok(
                    civ_grammar::frame::frame_materials::CONCRETE
                    | civ_grammar::frame::frame_materials::BAR,
                ) => b.systems[4],
                _ => None,
            };
            if open(system) {
                out[g] = true;
            }
        }
    }
    for b in catalog.bridges.iter().filter(|b| open(b.technique)) {
        out[b.good] = true;
    }
    for v in catalog.vehicles.iter().filter(|v| open(v.technique)) {
        out[v.good] = true;
        if let Some(e) = &v.engine {
            out[e.fuel] = true;
        }
    }
    out
}

/// Whether good `g` is a raw thing people may fetch a little of for a try: a material or a fuel
/// that grows, lies about or is dug.
fn fetched(catalog: &Catalog, land: &LandParams, g: usize) -> bool {
    matches!(catalog.goods[g].purpose, GoodUse::Material | GoodUse::Fuel)
        && (land.resources.iter().any(|r| r.good == g) || land.deposits.iter().any(|r| r.good == g))
}

/// What people have to try with who know `known` and hold what they want of what is to be had, for
/// the rule a household's own tries go by ([`handful`]).
struct Everyones<'a> {
    catalog: &'a Catalog,
    land: &'a LandParams,
    known: &'a [bool],
    had: &'a [bool],
    want: &'a [bool],
}

impl AtHand for Everyones<'_> {
    fn has(&self, g: usize) -> bool {
        // A raw thing of the ground is fetched for a try by those who know where it lies, whatever
        // else it is good for (slice B06).
        self.want[g] || fetched(self.catalog, self.land, g)
    }

    fn knows(&self, t: usize) -> bool {
        self.known[t]
    }

    fn stands(&self, g: usize) -> bool {
        self.want[g] && self.had[g]
    }
}

/// Goods that do something: eaten, kept as seed, burnt, paid with, a store, a tool of work, a
/// drive, light, lift or line, an arm, built with, named by a law or a treatment (`named`), of a live
/// effect; or made into something that does.
fn used(catalog: &Catalog, land: &LandParams, named: &[usize], live: &[Verb]) -> Vec<bool> {
    let goods = &catalog.goods;
    let mut out: Vec<bool> = goods
        .iter()
        .enumerate()
        .map(|(g, d)| {
            d.edible()
                || d.kept_back()
                || d.store.is_some()
                || d.fuel.is_some()
                || d.money.is_some()
                || d.power.is_some()
                || d.light.is_some()
                || d.holder.is_some()
                || d.telegraph.is_some()
                || d.lift.is_some()
                || d.arms.is_some()
                || BUILT_WITH.contains(&d.id.as_str())
                || catalog.effects.of(g).any(|e| live.contains(&e.verb))
        })
        .collect();
    let mut also: Vec<usize> = named.to_vec();
    for d in goods {
        also.extend(d.money.as_ref().and_then(|m| m.metal));
        also.extend(d.power.as_ref().and_then(|p| p.fuel));
        also.extend(d.light.as_ref().and_then(|l| l.fuel));
        also.extend(d.holder.as_ref().and_then(|h| h.good));
    }
    also.extend(catalog.crops.iter().map(|c| c.seed_good));
    also.extend(catalog.activities.iter().flat_map(|a| a.tools.clone()));
    also.extend(catalog.buildings.iter().flat_map(|b| b.materials.clone()));
    also.extend(catalog.bridges.iter().map(|b| b.good));
    for v in &catalog.vehicles {
        also.push(v.good);
        also.extend(v.tool);
        also.extend(v.engine.as_ref().map(|e| e.fuel));
    }
    also.extend(land.track.as_ref().map(|t| t.good));
    also.extend(land.gas_main.as_ref().map(|t| t.good));
    also.extend(land.wire.as_ref().map(|t| t.good));
    for g in also {
        out[g] = true;
    }
    loop {
        let before = out.clone();
        for r in &catalog.recipes {
            if r.outputs.iter().any(|&(g, _)| out[g]) {
                for g in r
                    .inputs
                    .iter()
                    .chain(&r.session_inputs)
                    .map(|&(g, _)| g)
                    .chain(r.tools.iter().copied())
                {
                    out[g] = true;
                }
            }
        }
        for (g, d) in goods.iter().enumerate() {
            if d.tool
                .as_ref()
                .and_then(|t| t.serves)
                .is_some_and(|s| out[s])
            {
                out[g] = true;
            }
        }
        if before == out {
            return out;
        }
    }
}

/// Goods a household that knew every technique could put a cost to in its own hours, by the rounds
/// [`civ_agents::value::own_costs`] takes: gathered, dug, picked over, grown, or made of such.
fn costed(catalog: &Catalog, land: &LandParams) -> Vec<bool> {
    let n = catalog.goods.len();
    let mut brought = civ_agents::value::gathered_costs(&land.resources, &[], n);
    for a in &catalog.activities {
        // A dug or picked good is priced where it lies: that it can be is all that is asked here.
        for g in a.digs.into_iter().chain(a.picks) {
            brought[g].get_or_insert(1.0);
        }
    }
    let grown = civ_agents::value::grown_costs(&catalog.crops, n, 1.0, 0, &|_| 0.0);
    let mut costs = civ_agents::value::own_costs(catalog, &|_| Some(0.5), &brought, &grown);
    civ_agents::value::food_by_energy(&catalog.goods, &mut costs, &|_| true);
    costs.iter().map(Option::is_some).collect()
}

/// A set of techniques, a bit each.
type Set = Vec<u64>;

fn join(into: &mut Set, other: &Set) {
    for (a, b) in into.iter_mut().zip(other) {
        *a |= b;
    }
}

fn members(set: &Set) -> impl Iterator<Item = usize> + '_ {
    set.iter().enumerate().flat_map(|(w, &bits)| {
        (0..64)
            .filter(move |b| bits >> b & 1 == 1)
            .map(move |b| w * 64 + b)
    })
}

/// Hours of trying to find technique `t`, on average.
fn mean_h(catalog: &Catalog, t: usize) -> f64 {
    civ_agents::knowledge::mean_find_h(catalog.techniques[t].e50_h, 1.0)
}

/// The finds each technique takes by the cheapest route found, and the work it is tried in on it:
/// each choice (a route, the work, the way a good is brought or made) is improved until none gets cheaper.
/// Finds shared by two parts of a route count once within each choice, so the route is a good one
/// and always open, though not proved the least there is.
fn cheapest(catalog: &Catalog, sources: &Sources, founders: &[usize]) -> Vec<Option<(Set, usize)>> {
    let words = catalog.techniques.len().div_ceil(64);
    let none: Set = vec![0; words];
    let cost = |s: &Set| members(s).map(|t| mean_h(catalog, t)).sum::<f64>();
    let mut known: Vec<Option<Set>> = vec![None; catalog.techniques.len()];
    let mut tried: Vec<usize> = vec![usize::MAX; catalog.techniques.len()];
    for &t in founders {
        known[t] = Some(none.clone());
    }
    let mut had: Vec<Option<Set>> = sources
        .handed
        .iter()
        .map(|&h| h.then(|| none.clone()))
        .collect();
    let all = |parts: &mut dyn Iterator<Item = Option<Set>>| -> Option<Set> {
        let mut out = none.clone();
        for p in parts {
            join(&mut out, &p?);
        }
        Some(out)
    };
    let cheaper =
        |new: &Set, old: &Option<Set>| old.as_ref().is_none_or(|old| cost(new) + 1e-6 < cost(old));
    loop {
        let mut more = false;
        let mut work: Vec<Option<Set>> = Vec::with_capacity(catalog.recipes.len());
        for r in &catalog.recipes {
            let set = if r.tools.iter().any(|&g| unwanted_tool(catalog, g)) {
                None
            } else {
                all(&mut r.technique.iter().map(|&t| known[t].clone()).chain(
                    r.inputs
                        .iter()
                        .chain(&r.session_inputs)
                        .map(|&(g, _)| g)
                        .chain(r.tools.iter().copied())
                        .map(|g| had[g].clone()),
                ))
            };
            if let Some(s) = &set {
                for &(g, _) in &r.outputs {
                    if cheaper(s, &had[g]) {
                        had[g] = Some(s.clone());
                        more = true;
                    }
                }
            }
            work.push(set);
        }
        // What each activity takes, its tools and its recipe's work with it.
        let acts: Vec<Option<Set>> = catalog
            .activities
            .iter()
            .map(|a| {
                if a.tools.iter().any(|&g| unwanted_tool(catalog, g)) {
                    return None;
                }
                all(&mut a
                    .technique
                    .iter()
                    .map(|&t| known[t].clone())
                    .chain(a.tools.iter().map(|&g| had[g].clone()))
                    .chain(a.recipe.iter().map(|&r| work[r].clone())))
            })
            .collect();
        let least = |group: &Vec<usize>| {
            group
                .iter()
                .filter_map(|&a| acts[a].clone())
                .min_by(|a, b| cost(a).total_cmp(&cost(b)))
        };
        for (g, ways) in sources.ways.iter().enumerate() {
            for w in ways {
                let set = all(&mut w
                    .work
                    .iter()
                    .map(least)
                    .chain(w.from.iter().map(|&t| had[t].clone())));
                if let Some(s) = set.filter(|s| cheaper(s, &had[g])) {
                    had[g] = Some(s);
                    more = true;
                }
            }
        }
        for (t, d) in catalog.techniques.iter().enumerate() {
            if d.needs_known.iter().any(|&g| !sources.ground[g]) {
                continue;
            }
            let Some(goods) = all(&mut d.needs.iter().map(|&g| had[g].clone())) else {
                continue;
            };
            let routes: Vec<Set> = if d.requires.is_empty() {
                vec![none.clone()]
            } else {
                d.requires
                    .iter()
                    .filter_map(|r| all(&mut r.iter().map(|&u| known[u].clone())))
                    .collect()
            };
            for &a in &d.tried_in {
                let Some(at) = &acts[a] else {
                    continue;
                };
                for r in &routes {
                    let mut s = r.clone();
                    join(&mut s, &goods);
                    join(&mut s, at);
                    s[t / 64] |= 1 << (t % 64);
                    if cheaper(&s, &known[t]) {
                        known[t] = Some(s);
                        tried[t] = a;
                        more = true;
                    }
                }
            }
        }
        if !more {
            break;
        }
    }
    known
        .into_iter()
        .zip(tried)
        .map(|(s, a)| s.map(|s| (s, a)))
        .collect()
}

/// What things are made of, followed back to the ores by one way for each good.
struct Bill<'a> {
    catalog: &'a Catalog,
    /// The recipe each good is made by ([`ways`]).
    by: Vec<Option<usize>>,
    ores: [Option<usize>; 2],
    kg: OreKg,
    /// Tools any of it needed, one of each.
    tools: BTreeSet<usize>,
}

impl Bill<'_> {
    fn good(&mut self, g: usize, amount: f64) {
        for (i, ore) in self.ores.into_iter().enumerate() {
            if ore == Some(g) {
                self.kg[i] += amount;
            }
        }
        let Some(r) = self.by[g].map(|r| &self.catalog.recipes[r]) else {
            return;
        };
        let per = r
            .outputs
            .iter()
            .find(|&&(o, _)| o == g)
            .map_or(1.0, |&(_, a)| a);
        self.recipe(r, amount / per);
    }

    fn recipe(&mut self, r: &RecipeDef, units: f64) {
        let sessions = if r.max_units > 0.0 {
            (units / r.max_units).ceil()
        } else {
            1.0
        };
        self.tools.extend(r.tools.iter().copied());
        for &(g, a) in &r.inputs {
            self.good(g, a * units);
        }
        for &(g, a) in &r.session_inputs {
            self.good(g, a * sessions);
        }
    }

    /// One of each tool needed so far, and of each those need.
    fn tools(&mut self) {
        let mut paid = BTreeSet::new();
        while let Some(&t) = self.tools.difference(&paid).next() {
            paid.insert(t);
            self.good(t, 1.0);
        }
    }
}

/// The sizes of world whose years of finding are told where a pace is chosen.
pub const FINDING_PEOPLE: [u32; 3] = [150, 1_000, 5_000];

/// The years `hours` of trying take `people` people of whom [`GROWN`] are grown and [`TRYING`] of
/// those try [`TRYING_H_YEAR`] hours a year.
fn trying_years(hours: f64, people: f64) -> f64 {
    hours / (people * GROWN * TRYING * TRYING_H_YEAR)
}

/// The fewest years in which `people` people would find out every technique the `founders` lack, at
/// `find_scale`: always trying at something they could find, each find known to all at once.
pub fn years_to_find_all(
    catalog: &Catalog,
    founders: &[usize],
    find_scale: f64,
    people: u32,
) -> f64 {
    let hours: f64 = (0..catalog.techniques.len())
        .filter(|t| !founders.contains(t))
        .map(|t| mean_h(catalog, t))
        .sum();
    trying_years(hours / find_scale, f64::from(people))
}

impl Reach {
    /// What the content of `catalog` and `land` leaves open to people who begin with the
    /// `founders`' crafts and build by `programs`, where goods in `named` are asked for by a law
    /// or a treatment and the verbs in `live` are read.
    pub fn of(
        catalog: &Catalog,
        land: &LandParams,
        founders: &[usize],
        programs: &[usize],
        named: &[usize],
        live: &[Verb],
    ) -> Reach {
        let good = |id: &str| catalog.goods.iter().position(|g| g.id == id);
        let ores = ORES.map(good);
        let sources = Sources::of(catalog, land);
        let routes = cheapest(catalog, &sources, founders);
        let techniques = catalog
            .techniques
            .iter()
            .enumerate()
            .map(|(t, d)| {
                if founders.contains(&t) {
                    return TechniqueReach {
                        founders: true,
                        route: Some(Route {
                            finds: Vec::new(),
                            hours: 0.0,
                            ore_to_find: [0.0; 2],
                            ore_to_make: [0.0; 2],
                        }),
                        unwanted: Vec::new(),
                        idle_work: false,
                    };
                }
                let route = routes[t].as_ref().map(|(set, _)| {
                    let finds: Vec<usize> = members(set).collect();
                    let mut known = vec![false; catalog.techniques.len()];
                    for &u in founders.iter().chain(&finds) {
                        known[u] = true;
                    }
                    let (by, _) = ways(catalog, &sources, &known);
                    let bill = || Bill {
                        catalog,
                        by: by.clone(),
                        ores,
                        kg: [0.0; 2],
                        tools: BTreeSet::new(),
                    };
                    let mut find = bill();
                    for &u in &finds {
                        for &g in &catalog.techniques[u].needs {
                            find.good(g, civ_agents::knowledge::NEEDS_MIN);
                        }
                        let a = &catalog.activities[routes[u].as_ref().map_or(0, |r| r.1)];
                        find.tools.extend(a.tools.iter().copied());
                        if let Some(r) = a.recipe {
                            find.recipe(&catalog.recipes[r], 1.0);
                        }
                    }
                    find.tools();
                    let made = catalog
                        .recipes
                        .iter()
                        .filter(|r| r.technique == Some(t))
                        .map(|r| {
                            let mut b = bill();
                            b.recipe(r, 1.0);
                            b.kg
                        })
                        .chain(
                            catalog
                                .vehicles
                                .iter()
                                .filter(|v| v.technique == Some(t))
                                .map(|v| {
                                    let mut b = bill();
                                    b.good(v.good, v.material_kg);
                                    b.kg
                                }),
                        )
                        .max_by(|a, b| (a[0] + a[1]).total_cmp(&(b[0] + b[1])));
                    Route {
                        hours: finds.iter().map(|&u| mean_h(catalog, u)).sum(),
                        finds,
                        ore_to_find: find.kg,
                        ore_to_make: made.unwrap_or([0.0; 2]),
                    }
                });
                // What people would want who knew all that can be known without it.
                let without = open_to(catalog, &sources, founders, Some(t));
                let (_, had) = ways(catalog, &sources, &without);
                let want = wanted(catalog, land, programs, &sources, &without, live);
                let worth_doing = |a: usize| {
                    let open = done(catalog, a, &without, &had);
                    let a = &catalog.activities[a];
                    open && match (a.behavior, a.recipe) {
                        (_, Some(r)) => catalog.recipes[r].outputs.iter().any(|&(g, _)| want[g]),
                        (Behavior::Dig, _) => a.digs.is_none_or(|g| want[g]),
                        (Behavior::Gather, _) => {
                            a.resource.is_none_or(|r| want[land.resources[r].good])
                        }
                        _ => true,
                    }
                };
                let at_hand = Everyones {
                    catalog,
                    land,
                    known: &without,
                    had: &had,
                    want: &want,
                };
                TechniqueReach {
                    founders: false,
                    route,
                    unwanted: d
                        .needs
                        .iter()
                        .copied()
                        .filter(|&g| !handful(catalog, &at_hand, g, HANDFUL_STEPS))
                        .collect(),
                    // What answers a trouble at home is tried there in spare hours too (ADR-0008 §3).
                    idle_work: !d.tried_in.iter().any(|&a| worth_doing(a))
                        && !d.answers_spoilage.iter().any(|&g| want[g])
                        && !d.answers.goods.iter().any(|&g| want[g])
                        && !d.answers.activities.iter().any(|&a| worth_doing(a))
                        && d.answers.hazards.is_empty()
                        && d.answers.wants.is_empty(),
                }
            })
            .collect();
        let missing = |has: Vec<bool>| {
            has.into_iter()
                .enumerate()
                .filter(|(_, x)| !x)
                .map(|(g, _)| g)
                .collect()
        };
        Reach {
            techniques,
            idle_goods: missing(used(catalog, land, named, live)),
            uncosted_goods: missing(costed(catalog, land)),
        }
    }

    /// The report, as text: every technique by what finding it takes, at `find_scale` (what
    /// divides every technique's hours in the world asked about; 1 for the hours as authored);
    /// the finds that wait on goods or work nobody would want; and the goods without a use or a
    /// cost. `held` is the ore a world holds, if one was asked about.
    pub fn report(&self, catalog: &Catalog, find_scale: f64, held: Option<OreKg>) -> String {
        let mut out = String::new();
        let years = |hours: f64, people: f64| trying_years(hours / find_scale, people);
        let _ = writeln!(
            out,
            "Routes from the founders' crafts, least hours first, the hours of finding divided by \
             {find_scale}.\nYears if 70 % of people are grown, a third of those try 100 hours a \
             year, always at the right thing, and every find is shared at once: the least, not a \
             forecast.\nOre in kg: `to find` is one of each work and tool the route is tried at; \
             `to make` is the one thing it opens that takes the most."
        );
        if let Some([iron, copper]) = held {
            let _ = writeln!(
                out,
                "The world asked about holds {iron:.0} kg of iron ore and {copper:.0} kg of copper \
                 ore; `!` marks more than that."
            );
        }
        let _ = writeln!(
            out,
            "\n{:<44}{:>6}{:>12}{:>9}{:>9}{:>9}{:>19}{:>19}",
            "technique",
            "finds",
            "hours",
            "150 p",
            "1,000 p",
            "5,000 p",
            "Fe/Cu to find",
            "Fe/Cu to make"
        );
        let mut rows: Vec<(f64, usize, &Route)> = self
            .techniques
            .iter()
            .enumerate()
            .filter(|(_, x)| !x.founders)
            .filter_map(|(t, x)| x.route.as_ref().map(|r| (r.hours, t, r)))
            .collect();
        rows.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let ore = |kg: OreKg| {
            let over = held.is_some_and(|h| kg[0] > h[0] || kg[1] > h[1]);
            format!("{}{:.0}/{:.0}", if over { "!" } else { "" }, kg[0], kg[1])
        };
        for (hours, t, r) in rows {
            let _ = writeln!(
                out,
                "{:<44}{:>6}{:>12.0}{:>9.1}{:>9.1}{:>9.1}{:>19}{:>19}",
                catalog.techniques[t].id,
                r.finds.len(),
                hours / find_scale,
                years(hours, 150.0),
                years(hours, 1_000.0),
                years(hours, 5_000.0),
                ore(r.ore_to_find),
                ore(r.ore_to_make)
            );
        }
        let ids = |goods: &[usize]| {
            goods
                .iter()
                .map(|&g| catalog.goods[g].id.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        };
        let mut list = |title: &str, lines: Vec<String>| {
            let _ = writeln!(out, "\n{title} ({}):", lines.len());
            for l in lines {
                let _ = writeln!(out, "  {l}");
            }
        };
        let named = |keep: &dyn Fn(&TechniqueReach) -> Option<String>| {
            self.techniques
                .iter()
                .enumerate()
                .filter_map(|(t, x)| keep(x).map(|s| format!("{}{s}", catalog.techniques[t].id)))
                .collect::<Vec<_>>()
        };
        list("No route", named(&|x| x.route.is_none().then(String::new)));
        list(
            "Needs goods nobody would want before it is known, nor could make a handful of",
            named(&|x| (!x.unwanted.is_empty()).then(|| format!(": {}", ids(&x.unwanted)))),
        );
        list(
            "Tried only at work nobody would do before it is known",
            named(&|x| x.idle_work.then(String::new)),
        );
        list(
            "Goods with no use",
            self.idle_goods
                .iter()
                .map(|&g| catalog.goods[g].id.clone())
                .collect(),
        );
        list(
            "Goods no household could put a cost to",
            self.uncosted_goods
                .iter()
                .map(|&g| catalog.goods[g].id.clone())
                .collect(),
        );
        out
    }
}
