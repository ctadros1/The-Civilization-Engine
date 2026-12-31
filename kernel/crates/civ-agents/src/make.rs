//! Recipes and tools as arithmetic on a household's stores (ADR-0006 §1–2): what a session of a
//! recipe can make, what it takes and gives, what tools a household wants and how use wears them.
//! Pure functions; the population applies them.

use crate::params::{GoodDef, GoodUse, RecipeDef};

/// Recipe steps looked through from a food to a meal (grain to flour to bread is two).
const MEAL_STEPS: usize = 3;

/// The ways from food good `g` to a meal by the recipes `usable`: whether one goes through a
/// fire (a cooked food, or a recipe burning fuel) and whether one goes without.
fn ways_to_a_meal(
    goods: &[GoodDef],
    recipes: &[RecipeDef],
    usable: &dyn Fn(&RecipeDef) -> bool,
    g: usize,
    steps: usize,
) -> (bool, bool) {
    let Some(d) = goods.get(g) else {
        return (false, false);
    };
    if d.edible() {
        return (d.cooked(), !d.cooked());
    }
    if steps == 0 {
        return (false, false);
    }
    let fuel = |&(i, _): &(usize, f64)| goods.get(i).is_some_and(|x| x.purpose == GoodUse::Fuel);
    let (mut fire, mut cold) = (false, false);
    for r in recipes
        .iter()
        .filter(|r| r.inputs.iter().any(|&(i, _)| i == g) && usable(r))
    {
        let burns = r.inputs.iter().chain(&r.session_inputs).any(fuel);
        for &(o, _) in &r.outputs {
            if goods.get(o).is_none_or(|x| x.purpose != GoodUse::Food) {
                continue;
            }
            let (f, c) = ways_to_a_meal(goods, recipes, usable, o, steps - 1);
            fire |= f || (burns && c);
            cold |= c && !burns;
        }
    }
    (fire, cold)
}

/// Food energy in `stores` that waits on a fire before it is eaten, kcal: food eaten cooked, and
/// food the recipes `usable` make a meal of only by way of a fire (grain ground and baked, or
/// pounded and boiled). Goods kept back (seed) are not counted.
pub fn fire_waiting_kcal(
    goods: &[GoodDef],
    recipes: &[RecipeDef],
    stores: &[f64],
    usable: &dyn Fn(&RecipeDef) -> bool,
) -> f64 {
    stores
        .iter()
        .zip(goods)
        .enumerate()
        .filter(|&(_, (&kg, d))| {
            kg > 0.0 && d.purpose == GoodUse::Food && d.kcal_per_kg > 0.0 && !d.kept_back()
        })
        .filter(|&(g, _)| ways_to_a_meal(goods, recipes, usable, g, MEAL_STEPS) == (true, false))
        .map(|(_, (kg, d))| kg * d.kcal_per_kg)
        .sum()
}

/// Spare tool a household keeps beyond the ones its members use, in standard tools: it makes the
/// next one while the last is still worn down to this (a tuning value).
pub const SPARE_TOOL: f64 = 0.25;

/// Tools a household wants, by good index: `per_worker` of each tool for each member old enough
/// for the work that needs it (`workers(tool)`), rounded up, and at least one of any tool it
/// wants at all. `None` workers: no work the household can do needs the tool, and it wants none.
pub fn tool_wants(goods: &[GoodDef], workers: &dyn Fn(usize) -> Option<usize>) -> Vec<f64> {
    goods
        .iter()
        .enumerate()
        .map(|(i, g)| match (&g.tool, workers(i)) {
            (Some(t), Some(n)) if t.per_worker > 0.0 => (t.per_worker * n as f64).ceil().max(1.0),
            _ => 0.0,
        })
        .collect()
}

/// Tools a household whose members are `ages` years old wants (see [`tool_wants`]): for each
/// tool, its members old enough for the work that needs it, or grown (`grown` years) for a tool
/// no work needs. Work needing a technique nobody in the household knows (`known`) does not
/// count (ADR-0008 §1): a household wants no tool for work it cannot do.
pub fn tool_wants_for(
    catalog: &crate::params::Catalog,
    ages: &[f64],
    grown: f64,
    known: &dyn Fn(usize) -> bool,
) -> Vec<f64> {
    let youngest = tool_ages(catalog, known);
    tool_wants(&catalog.goods, &|t| {
        // A tool that serves for another is wanted as that one is (M7d slice CE).
        if catalog.goods[t]
            .tool
            .as_ref()
            .is_some_and(|x| x.serves.is_some())
        {
            return None;
        }
        let from = match youngest.get(t).copied().unwrap_or(ToolAge::NoWork) {
            ToolAge::From(age) => age,
            ToolAge::NoWork => grown,
            ToolAge::Unknown => return None,
        };
        Some(ages.iter().filter(|&&a| a >= from).count())
    })
}

/// The youngest age at which anyone does work that needs a tool (see [`tool_ages`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ToolAge {
    /// Work from this age needs it.
    From(f64),
    /// No work needs it.
    NoWork,
    /// Only work the household does not know needs it.
    Unknown,
}

/// The youngest age at which anyone does work that needs each tool, by good index: the lowest
/// `min_age_years` of the activities that need it, their own or their recipe's, among those
/// whose technique is `known` or that need none.
pub fn tool_ages(catalog: &crate::params::Catalog, known: &dyn Fn(usize) -> bool) -> Vec<ToolAge> {
    let mut ages = vec![ToolAge::NoWork; catalog.goods.len()];
    // Each technique is asked about once: many activities share one.
    let mut asked: Vec<Option<bool>> = vec![None; catalog.techniques.len()];
    let mut knows = |t: usize| match asked.get_mut(t) {
        Some(slot) => *slot.get_or_insert_with(|| known(t)),
        None => known(t),
    };
    for a in &catalog.activities {
        // Work that needs no tool is not asked about: most do, and asking reads every member.
        // (Its own list and its recipe's both empty: what `tools_of` would yield nothing for.)
        let recipe_tools = a
            .recipe
            .and_then(|r| catalog.recipes.get(r))
            .map_or(&[][..], |r| r.tools.as_slice());
        if a.tools.is_empty() && recipe_tools.is_empty() {
            continue;
        }
        let usable = catalog.technique_of(a).is_none_or(&mut knows);
        for t in catalog.tools_of(a) {
            if let Some(age) = ages.get_mut(t) {
                *age = match (*age, usable) {
                    (ToolAge::From(x), true) => ToolAge::From(x.min(a.min_age_years)),
                    (_, true) => ToolAge::From(a.min_age_years),
                    (ToolAge::From(x), false) => ToolAge::From(x),
                    (_, false) => ToolAge::Unknown,
                };
            }
        }
    }
    ages
}

/// The food a recipe keeps from spoiling, if it is one that preserves (drying, smoking): its one
/// food input, by good index, when what it makes keeps at least [`PRESERVES_FACTOR`] times
/// longer. Making other food ready (grinding, baking) is not preserving.
pub fn preserves(recipe: &RecipeDef, goods: &[GoodDef]) -> Option<usize> {
    let keeps = |g: &GoodDef| {
        if g.half_life_days > 0.0 {
            g.half_life_days
        } else {
            f64::INFINITY
        }
    };
    let &(out, _) = recipe.outputs.first()?;
    let out = goods.get(out).filter(|g| g.purpose == GoodUse::Food)?;
    let mut food = recipe
        .inputs
        .iter()
        .filter(|&&(g, _)| goods.get(g).is_some_and(|d| d.purpose == GoodUse::Food));
    let &(input, _) = food.next()?;
    if food.next().is_some() {
        return None;
    }
    let inp = goods.get(input)?;
    (inp.half_life_days > 0.0 && keeps(out) >= PRESERVES_FACTOR * inp.half_life_days)
        .then_some(input)
}

/// How many times longer a recipe's food must keep than its food input for the recipe to count
/// as preserving it (a tuning value).
pub const PRESERVES_FACTOR: f64 = 4.0;

/// Whether good `g` is a hearth tool (`docs/briefs/cooking-fuel.md` §3.6 (a)): a tool that stays
/// where it is made, which some recipe works with, and every recipe that works with it makes
/// food. Read from the catalogue, not an id: in the core pack, the oven alone.
pub fn hearth_tool(recipes: &[RecipeDef], goods: &[GoodDef], g: usize) -> bool {
    if !goods
        .get(g)
        .and_then(|d| d.tool.as_ref())
        .is_some_and(|t| t.fixed)
    {
        return false;
    }
    let mut uses = recipes.iter().filter(|r| r.tools.contains(&g)).peekable();
    uses.peek().is_some()
        && uses.all(|r| {
            r.outputs
                .first()
                .and_then(|&(o, _)| goods.get(o))
                .is_some_and(|d| d.purpose == GoodUse::Food)
        })
}

/// How much of a tool a household still wants, 0–1, given what it wants and holds: a whole tool
/// when it is short of one, less as the spare it keeps is worn down.
pub fn tool_need(wanted: f64, held: f64) -> f64 {
    if wanted <= 0.0 {
        0.0
    } else {
        (wanted + SPARE_TOOL - held.max(0.0)).clamp(0.0, 1.0)
    }
}

/// Tool `t` and the tools that serve for it (a copper axe for an axe), by good index, `t` first.
pub fn serving(goods: &[GoodDef], t: usize) -> impl Iterator<Item = usize> + '_ {
    std::iter::once(t).chain(
        goods
            .iter()
            .enumerate()
            .filter(move |(g, d)| *g != t && d.tool.as_ref().is_some_and(|x| x.serves == Some(t)))
            .map(|(g, _)| g),
    )
}

/// What a question asks of the catalogue again and again, each part read from it in one pass at
/// its first ask: the tools that serve for each tool ([`serving`]) and the first recipe that makes
/// each good. Made for one decision and dropped with it, never kept: the catalogue it reads does
/// not change while one question is asked (an exact cut, ADR-0028 §1: each tool's servers were a
/// walk over every good, each good's recipe one over every recipe).
#[derive(Debug)]
pub struct Lookup<'a> {
    catalog: &'a crate::params::Catalog,
    /// The goods that serve for another, by the tool they serve for and then their own index
    /// (each tool's in the catalogue's order), as the tools and the goods.
    servers: std::cell::OnceCell<(Vec<usize>, Vec<usize>)>,
    /// By good, the first recipe that makes it.
    first_maker: std::cell::OnceCell<Vec<Option<usize>>>,
    /// The recipes worked to make each good, by the good and then their own index, as the goods
    /// and the recipes.
    makers: std::cell::OnceCell<(Vec<usize>, Vec<usize>)>,
}

impl<'a> Lookup<'a> {
    /// The lookup of `catalog` as it stands, nothing read yet.
    pub fn of(catalog: &'a crate::params::Catalog) -> Self {
        Lookup {
            catalog,
            servers: std::cell::OnceCell::new(),
            first_maker: std::cell::OnceCell::new(),
            makers: std::cell::OnceCell::new(),
        }
    }

    /// Every recipe, by index and in the catalogue's order, worked to make good `g`: those whose
    /// first output it is. One that only leaves it over (coke from gas making) is never offered
    /// for it, so it is no way to come by it.
    pub fn makers(&self, g: usize) -> &[usize] {
        let (goods, by) = self.makers.get_or_init(|| {
            let mut pairs: Vec<(usize, usize)> = self
                .catalog
                .recipes
                .iter()
                .enumerate()
                .filter_map(|(r, def)| {
                    let &(o, a) = def.outputs.first()?;
                    (a > 0.0).then_some((o, r))
                })
                .collect();
            pairs.sort_unstable();
            pairs.into_iter().unzip()
        });
        &by[goods.partition_point(|&x| x < g)..goods.partition_point(|&x| x <= g)]
    }

    /// [`serving`]: tool `t` and the tools that serve for it, `t` first.
    pub fn serving(&self, t: usize) -> impl Iterator<Item = usize> + '_ {
        std::iter::once(t).chain(self.others(t).iter().copied())
    }

    /// The tools that serve for tool `t`, in the catalogue's order: [`serving`] but `t`.
    pub fn others(&self, t: usize) -> &[usize] {
        let (tools, by) = self.servers.get_or_init(|| {
            let mut pairs: Vec<(usize, usize)> = self
                .catalog
                .goods
                .iter()
                .enumerate()
                .filter_map(|(g, d)| {
                    d.tool
                        .as_ref()
                        .and_then(|x| x.serves)
                        .filter(|&t| t != g)
                        .map(|t| (t, g))
                })
                .collect();
            pairs.sort_unstable();
            pairs.into_iter().unzip()
        });
        let others = &by[tools.partition_point(|&x| x < t)..tools.partition_point(|&x| x <= t)];
        debug_assert!(
            others
                .iter()
                .copied()
                .eq(serving(&self.catalog.goods, t).skip(1))
        );
        others
    }

    /// The first recipe, by index, that makes good `g`.
    pub fn first_maker(&self, g: usize) -> Option<usize> {
        let recipes = &self.catalog.recipes;
        let slow = || {
            recipes
                .iter()
                .position(|r| r.outputs.iter().any(|&(o, _)| o == g))
        };
        let firsts = self.first_maker.get_or_init(|| {
            let mut firsts = vec![None; self.catalog.goods.len()];
            for (r, def) in recipes.iter().enumerate() {
                for &(o, _) in &def.outputs {
                    if let Some(slot) = firsts.get_mut(o)
                        && slot.is_none()
                    {
                        *slot = Some(r);
                    }
                }
            }
            firsts
        });
        // A good past the catalogue's (none in content) is looked for as before.
        let r = match firsts.get(g) {
            Some(&r) => r,
            None => slow(),
        };
        debug_assert_eq!(r, slow());
        r
    }
}

/// The tool good `g` serves for, if it serves for one; else `g` itself.
pub fn served(goods: &[GoodDef], g: usize) -> usize {
    goods
        .get(g)
        .and_then(|d| d.tool.as_ref())
        .and_then(|t| t.serves)
        .unwrap_or(g)
}

/// What a household weighs its ways of making by, each a recipe by index (slice B03).
pub trait Weigh {
    /// Whether it knows recipe `r` and can come by what it takes.
    fn can_work(&self, r: usize) -> bool;
    /// Whether the tools, power and hands recipe `r` is worked with are at hand now.
    fn at_hand(&self, r: usize) -> bool;
    /// Hours of its own work a unit of good `g` costs it by recipe `r`, making `amount` of it
    /// ([`crate::value::way_h`]); `None` where it can put no figure on it.
    fn hours(&self, r: usize, g: usize, amount: f64) -> Option<f64>;
}

/// Of `ways`, the one of the fewest `hours`: among those `at_hand` if any is, else among them all.
/// The first on a tie, and a way it can put no figure on only where that is the first of them and
/// none of the others has one. The hours are asked only where there is a choice.
pub fn cheapest<W: Copy>(
    ways: &[W],
    at_hand: &dyn Fn(W) -> bool,
    hours: &dyn Fn(W) -> Option<f64>,
) -> Option<W> {
    if ways.len() < 2 {
        return ways.first().copied();
    }
    let ready: Vec<W> = ways.iter().copied().filter(|&w| at_hand(w)).collect();
    let among = if ready.is_empty() { ways } else { &ready };
    let (&first, rest) = among.split_first()?;
    if rest.is_empty() {
        return Some(first);
    }
    let mut best = (first, hours(first));
    for &w in rest {
        if let Some(h) = hours(w)
            && best.1.is_none_or(|b| h < b * (1.0 - 1e-9))
        {
            best = (w, Some(h));
        }
    }
    Some(best.0)
}

/// The recipe, by index, a household makes tool `t` by (M7d slice CE): of the recipes that make
/// `t` or a tool that serves for it which it can work, the one that costs it least of its own
/// hours for each hour of use ([`cheapest`]); `t`'s first recipe where it can work none.
pub fn way_to_tool(
    catalog: &crate::params::Catalog,
    lookup: &Lookup<'_>,
    t: usize,
    weigh: &dyn Weigh,
) -> Option<usize> {
    let own = lookup.first_maker(t);
    let of = |g: usize| lookup.makers(g).iter().map(move |&r| (r, g));
    let mut ways: Vec<(usize, usize)> = lookup
        .serving(t)
        .flat_map(of)
        .filter(|&(r, _)| Some(r) != own && weigh.can_work(r))
        .collect();
    if ways.is_empty() {
        return own;
    }
    if let Some(r) = own.filter(|&r| weigh.can_work(r)) {
        ways.insert(0, (r, t));
    }
    let hours = |(r, g): (usize, usize)| {
        let life = life_of(&catalog.goods, g);
        weigh
            .hours(r, g, 1.0)
            .filter(|_| life > 0.0)
            .map(|h| h / life)
    };
    cheapest(&ways, &|(r, _)| weigh.at_hand(r), &hours).map(|(r, _)| r)
}

/// The kilowatts of current the whole dynamos in `stores` give from `shaft_kw` of a wheel's or an
/// engine's work (M11a, second part; ADR-0036 §2): each kind, in the catalogue's order, takes as
/// much of the shaft as its whole machines' ratings allow and turns its `efficiency` of it into
/// current. Nothing without a whole dynamo or a turning shaft.
pub fn dynamo_kw(goods: &[GoodDef], stores: &[f64], shaft_kw: f64) -> f64 {
    let mut left = shaft_kw.max(0.0);
    let mut out = 0.0;
    for (g, d) in goods.iter().enumerate() {
        let Some(p) = d
            .power
            .filter(|p| p.source == crate::params::PowerSource::Shaft)
        else {
            continue;
        };
        let whole = (stores.get(g).copied().unwrap_or(0.0) + 1e-9)
            .floor()
            .max(0.0);
        if whole <= 0.0 || p.efficiency <= 0.0 || left <= 0.0 {
            continue;
        }
        let take = left.min(whole * p.rated_kw / p.efficiency);
        out += take * p.efficiency;
        left -= take;
    }
    out
}

/// The kilowatts of shaft work the whole dynamos in `stores` take to give `current_kw` of current
/// (M11b, first part): [`dynamo_kw`] turned about, each kind in the catalogue's order giving as
/// much as its whole machines' ratings allow at its `efficiency`. What they cannot give takes no
/// shaft.
pub fn dynamo_shaft_kw(goods: &[GoodDef], stores: &[f64], current_kw: f64) -> f64 {
    let mut left = current_kw.max(0.0);
    let mut shaft = 0.0;
    for (g, d) in goods.iter().enumerate() {
        let Some(p) = d
            .power
            .filter(|p| p.source == crate::params::PowerSource::Shaft)
        else {
            continue;
        };
        let whole = (stores.get(g).copied().unwrap_or(0.0) + 1e-9)
            .floor()
            .max(0.0);
        if whole <= 0.0 || p.efficiency <= 0.0 || left <= 0.0 {
            continue;
        }
        let give = left.min(whole * p.rated_kw);
        shaft += give / p.efficiency;
        left -= give;
    }
    shaft
}

/// The machine recipe `recipe` is worked at that wants a crew (M10a slice DT; ADR-0033 §8): of its
/// tools, the one that wants the most hands at it together, and how many. `None` for a recipe of
/// tools one hand works.
pub fn machine_of(goods: &[GoodDef], recipe: &RecipeDef) -> Option<(usize, u8)> {
    recipe
        .tools
        .iter()
        .filter_map(|&t| Some((t, goods.get(t)?.tool.as_ref()?.crew)))
        .filter(|&(_, crew)| crew > 1)
        .max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0)))
}

/// The hands recipe `recipe` takes at it together: its machine's crew ([`machine_of`]), or one.
pub fn crew_of(goods: &[GoodDef], recipe: &RecipeDef) -> u8 {
    machine_of(goods, recipe).map_or(1, |(_, crew)| crew)
}

/// Hours of hands' work a unit of recipe `recipe` takes at a middling pace (slice B11a): its
/// `unit_h` is the hours it is worked, a machine's by the clock, and every hand of the crew gives
/// them. A works' wage, its work to be done and what a unit costs are all reckoned from this.
pub fn hands_h(goods: &[GoodDef], recipe: &RecipeDef) -> f64 {
    recipe.unit_h * f64::from(crew_of(goods, recipe))
}

/// Minutes that `machines` machines, each wanting `crew` hands, have run by minute `end`, of the
/// hands still at them then, who began at `begun`: each runs from the minute the last hand of its
/// crew came, and hands beyond the crews of them all run nothing.
fn run_min(mut begun: Vec<i64>, end: i64, crew: usize, machines: usize) -> i64 {
    begun.sort_unstable();
    (1..=machines)
        .map_while(|k| begun.get(k * crew - 1))
        .map(|&from| (end - from).max(0))
        .sum()
}

/// Minutes of `machines` machines' running that a hand's stint answers for as it ends at minute
/// `end` (slice B11a): what they have run of all the hands at them now, less what they have run of
/// the others, who answer for that as they end. This hand began at `begun`, the others still there
/// at `others`.
///
/// So however many come and whenever each goes, their stints together answer once for every minute
/// a machine had its crew, and never for more than it stood there. Of eight who work one shift at
/// a machine of four, the fifth to leave answers for the shift, and the rest for nothing.
pub fn machine_minutes(begun: i64, others: &[i64], end: i64, crew: u8, machines: usize) -> u32 {
    let (crew, machines) = (usize::from(crew.max(1)), machines.max(1));
    let mut all = others.to_vec();
    all.push(begun);
    let ran = run_min(all, end, crew, machines) - run_min(others.to_vec(), end, crew, machines);
    u32::try_from(ran.max(0)).unwrap_or(u32::MAX)
}

/// Hours of use a standard tool of `g` lasts (0 for no tool).
pub fn life_of(goods: &[GoodDef], g: usize) -> f64 {
    goods
        .get(g)
        .and_then(|d| d.tool.as_ref())
        .map_or(0.0, |t| t.life_h)
}

/// Standard tools at hand for work that needs tool `t`: in use of its own and of every tool that
/// serves for it, from what is held of each (`held`).
pub fn tools_for(goods: &[GoodDef], t: usize, held: &dyn Fn(usize) -> f64) -> f64 {
    serving(goods, t).map(|g| in_use(goods, g, held(g))).sum()
}

/// [`tools_for`] read through `lookup`, the catalogue's as it stands.
pub fn tools_for_by(
    goods: &[GoodDef],
    lookup: &Lookup<'_>,
    t: usize,
    held: &dyn Fn(usize) -> f64,
) -> f64 {
    lookup.serving(t).map(|g| in_use(goods, g, held(g))).sum()
}

/// How much of tool `good`, of which `held` standard tools are at hand, does its work: all of it,
/// but none of a tool that stays where it is made (an oven) unless a whole one stands. One partly
/// built does nothing, and one worn below whole is out of use until it is mended.
pub fn in_use(goods: &[GoodDef], good: usize, held: f64) -> f64 {
    let fixed = goods
        .get(good)
        .and_then(|g| g.tool.as_ref())
        .is_some_and(|t| t.fixed);
    if fixed && held < 1.0 - 1e-9 {
        0.0
    } else {
        held.max(0.0)
    }
}

/// Kilograms of good `g` that `protected` keeps from the hungry (0 of one it does not name).
fn kept_of(protected: &[(usize, f64)], g: usize) -> f64 {
    protected
        .iter()
        .find(|(p, _)| *p == g)
        .map_or(0.0, |&(_, kg)| kg)
}

/// What a household can put into a recipe of each good: what it holds, and in hunger the goods
/// kept back for it beyond `protected` (`(good, kilograms)` each: the seed for the ground already
/// cropped).
pub fn available(
    stores: &[f64],
    goods: &[GoodDef],
    good: usize,
    reserve_ok: bool,
    protected: &[(usize, f64)],
) -> f64 {
    let mut have = stores.get(good).copied().unwrap_or(0.0).max(0.0);
    if reserve_ok {
        for (g, def) in goods.iter().enumerate() {
            if def.reserve_for == Some(good) {
                let keep = kept_of(protected, g);
                have += (stores.get(g).copied().unwrap_or(0.0) - keep).max(0.0);
            }
        }
    }
    have
}

/// Units of `recipe` the inputs at hand allow: 0 if its session inputs are not all there, and
/// without limit if it takes nothing per unit (time and its most per session limit it then).
pub fn units_from_inputs(recipe: &RecipeDef, have: &dyn Fn(usize) -> f64) -> f64 {
    for &(g, amount) in &recipe.session_inputs {
        if have(g) + 1e-9 < amount {
            return 0.0;
        }
    }
    let mut units = f64::INFINITY;
    for &(g, amount) in &recipe.inputs {
        if amount > 0.0 {
            // What is left once the session's own share of the good is taken.
            let session: f64 = recipe
                .session_inputs
                .iter()
                .filter(|(s, _)| *s == g)
                .map(|(_, a)| a)
                .sum();
            units = units.min(((have(g) - session) / amount).max(0.0));
        }
    }
    units
}

/// Units a session of `minutes` makes at `speed` (work done per hour against the recipe's
/// rates): the work left after the session's own labour, at the recipe's labour per unit.
pub fn units_in(recipe: &RecipeDef, minutes: f64, speed: f64) -> f64 {
    let hours = minutes / 60.0 * speed.max(0.0);
    let units = if recipe.unit_h > 0.0 {
        ((hours - recipe.session_h) / recipe.unit_h).max(0.0)
    } else if hours >= recipe.session_h {
        f64::INFINITY
    } else {
        0.0
    };
    if recipe.max_units > 0.0 {
        units.min(recipe.max_units)
    } else {
        units
    }
}

/// Minutes a session making `units` takes at `speed`.
pub fn minutes_for(recipe: &RecipeDef, units: f64, speed: f64) -> f64 {
    (recipe.session_h + units.max(0.0) * recipe.unit_h) * 60.0 / speed.max(1e-6)
}

/// Whole minutes of hands' work put into the `units` a session of `recipe` really made at
/// `speed`, every hand of a machine's crew giving its own: the practice there was in it (slice
/// B14a). None where nothing was made, so an empty session is practice of nothing, and what was
/// lacked is not made up by the hours sat there.
pub fn practice_min(goods: &[GoodDef], recipe: &RecipeDef, units: f64, speed: f64) -> u32 {
    if units.is_nan() || units <= 0.0 {
        return 0;
    }
    (minutes_for(recipe, units, speed) * f64::from(crew_of(goods, recipe))).round() as u32
}

/// Works `units` of `recipe` on `stores`: takes its inputs (goods kept back for an input only
/// when `reserve_ok`, beyond `protected`) and gives its outputs, tools made worth `quality`
/// standard tools each. Returns the units actually made, no more than the inputs allowed.
pub fn apply(
    recipe: &RecipeDef,
    stores: &mut [f64],
    goods: &[GoodDef],
    units: f64,
    quality: f64,
    reserve_ok: bool,
    protected: &[(usize, f64)],
) -> f64 {
    let units = start(recipe, stores, goods, units, reserve_ok, protected);
    give(recipe, stores, goods, units, quality);
    units
}

/// Starts `units` of `recipe` on `stores`: takes its inputs as [`apply`] does, but gives nothing
/// yet (a batch that runs for its `elapsed_days`, M10a slice DP). Returns the units started, no
/// more than the inputs allowed.
pub fn start(
    recipe: &RecipeDef,
    stores: &mut [f64],
    goods: &[GoodDef],
    units: f64,
    reserve_ok: bool,
    protected: &[(usize, f64)],
) -> f64 {
    let can = {
        let snapshot: &[f64] = stores;
        units_from_inputs(recipe, &|g| {
            available(snapshot, goods, g, reserve_ok, protected)
        })
    };
    let most = if recipe.max_units > 0.0 {
        recipe.max_units
    } else {
        f64::INFINITY
    };
    let units = units.min(can).min(most).max(0.0);
    if !(units > 0.0 && units.is_finite()) {
        return 0.0;
    }
    let mut take = |g: usize, mut amount: f64| {
        let own = stores.get(g).copied().unwrap_or(0.0).max(0.0).min(amount);
        if let Some(s) = stores.get_mut(g) {
            *s -= own;
        }
        amount -= own;
        if !reserve_ok || amount <= 0.0 {
            return;
        }
        // The rest from goods kept back for it.
        for (k, def) in goods.iter().enumerate() {
            if def.reserve_for == Some(g) && amount > 0.0 {
                let keep = kept_of(protected, k);
                let free = (stores.get(k).copied().unwrap_or(0.0) - keep).max(0.0);
                let used = free.min(amount);
                if let Some(s) = stores.get_mut(k) {
                    *s -= used;
                }
                amount -= used;
            }
        }
    };
    for &(g, amount) in &recipe.session_inputs {
        take(g, amount);
    }
    for &(g, amount) in &recipe.inputs {
        take(g, amount * units);
    }
    units
}

/// The content id of the good a works' fuel leaves its ash as (ADR-0038 §2). A catalogue
/// without it keeps no ash from making.
pub const ASH: &str = "core:good/ash";

/// Whether good `g` is what a heap or a tip holds whole and a member may pick out of it (ADR-0044
/// §2): the ash good, or the scrap a tool names.
pub fn is_salvage(goods: &[GoodDef], g: usize) -> bool {
    goods.get(g).is_some_and(|d| d.id == ASH)
        || goods.iter().any(|d| {
            d.tool
                .as_ref()
                .and_then(|t| t.scrap)
                .is_some_and(|(s, _)| s == g)
        })
}

/// [`is_salvage`] of every good of `goods`, by index, from one pass over them: for a caller that
/// asks of many goods (ADR-0028 §1: an exact cut, the same answer as asking of each).
pub fn salvage_goods(goods: &[GoodDef]) -> Vec<bool> {
    let mut out: Vec<bool> = goods.iter().map(|d| d.id == ASH).collect();
    for d in goods {
        if let Some((s, _)) = d.tool.as_ref().and_then(|t| t.scrap)
            && let Some(x) = out.get_mut(s)
        {
            *x = true;
        }
    }
    out
}

/// Kilograms of ash a session making `units` of `recipe` leaves (ADR-0038 §2): each fuel it takes,
/// by unit and by session, times its `ash_share`, less the ash the fuels it gives keep (coke keeps
/// its coal's ash, charcoal its wood's), never below none.
pub fn ash_left(recipe: &RecipeDef, goods: &[GoodDef], units: f64) -> f64 {
    let share = |g: usize| {
        goods
            .get(g)
            .and_then(|d| d.fuel)
            .map_or(0.0, |f| f.ash_share.max(0.0))
    };
    let burned: f64 = recipe
        .session_inputs
        .iter()
        .map(|&(g, a)| a * share(g))
        .chain(recipe.inputs.iter().map(|&(g, a)| a * units * share(g)))
        .sum();
    let kept: f64 = recipe
        .outputs
        .iter()
        .map(|&(g, a)| a * units * share(g))
        .sum();
    (burned - kept).max(0.0)
}

/// Leaves in `stores`, as `ash`, the ash of `kg` of fuel good `fuel` burned in an engine
/// (ADR-0038 §5): `kg` times its `ash_share`. Returns the ash good's index and the kilograms left;
/// `None` where it leaves none or the catalogue has no ash.
pub fn leave_ash(
    goods: &[GoodDef],
    stores: &mut [f64],
    fuel: usize,
    kg: f64,
) -> Option<(usize, f64)> {
    let share = goods
        .get(fuel)
        .and_then(|d| d.fuel)
        .map_or(0.0, |f| f.ash_share.max(0.0));
    let ash = kg.max(0.0) * share;
    if !(ash > 0.0 && ash.is_finite()) {
        return None;
    }
    let a = goods.iter().position(|d| d.id == ASH)?;
    *stores.get_mut(a)? += ash;
    Some((a, ash))
}

/// Gives the outputs of `units` of `recipe` to `stores`, tools made worth `quality` standard
/// tools each, and the ash its fuel leaves ([`ash_left`], ADR-0038 §2): the end of a session, or
/// the opening of a batch (M10a slice DP).
pub fn give(recipe: &RecipeDef, stores: &mut [f64], goods: &[GoodDef], units: f64, quality: f64) {
    if !(units > 0.0 && units.is_finite()) {
        return;
    }
    let ash = ash_left(recipe, goods, units);
    if ash > 0.0
        && let Some(s) = goods
            .iter()
            .position(|d| d.id == ASH)
            .and_then(|a| stores.get_mut(a))
    {
        *s += ash;
    }
    for &(g, amount) in &recipe.outputs {
        let q = if goods.get(g).is_some_and(|d| d.tool.is_some()) {
            quality
        } else {
            1.0
        };
        if let Some(s) = stores.get_mut(g) {
            *s += amount * units * q;
        }
    }
}

/// Wears the tools `tools` by `hours` of use: each loses `hours / life_h` of a standard tool,
/// and a tool worn out is gone.
/// The room for good `good` in the whole holders `stores` holds, kilograms (M10b slice DY;
/// ADR-0034 §8), or `None` for a good no holder keeps.
pub fn holder_room(goods: &[GoodDef], stores: &[f64], good: usize) -> Option<f64> {
    let mut room = None;
    for (h, d) in goods.iter().enumerate() {
        let Some(x) = d.holder.filter(|x| x.good == Some(good)) else {
            continue;
        };
        let whole = (stores.get(h).copied().unwrap_or(0.0) + 1e-9)
            .floor()
            .max(0.0);
        *room.get_or_insert(0.0) += whole * x.kg;
    }
    room
}

/// Keeps each good that only a holder keeps within the room of the whole holders held for it
/// (M10b slice DY; ADR-0034 §8: gas is stored, not made on demand): what lies beyond, or all of
/// it with no holder, is lost to the air. Returns what was lost, by good; nothing in a world
/// without holders.
pub fn keep_to_holders(goods: &[GoodDef], stores: &mut [f64]) -> Vec<(usize, f64)> {
    let mut lost = Vec::new();
    for d in goods {
        let Some(g) = d.holder.and_then(|x| x.good) else {
            continue;
        };
        if lost.iter().any(|&(l, _)| l == g) {
            continue;
        }
        let held = stores.get(g).copied().unwrap_or(0.0);
        if held <= 0.0 {
            continue;
        }
        let room = holder_room(goods, stores, g).unwrap_or(0.0);
        if held > room + 1e-12 {
            stores[g] = room;
            lost.push((g, held - room));
        }
    }
    lost
}

/// Wears `tools` by `hours` of work in `stores`: each by the longest-lived of the tools at hand
/// that do its work, `hours / life_h` of a unit, and a tool worn out is gone. Returns what the
/// share worn leaves, by good and kilograms (ADR-0044 §1): its holder throws it on the heap.
pub fn wear(
    stores: &mut [f64],
    goods: &[GoodDef],
    tools: &[usize],
    hours: f64,
) -> Vec<(usize, f64)> {
    let mut scrap: Vec<(usize, f64)> = Vec::new();
    for &t in tools {
        // The work is done with the longest-lived of the tools at hand that do it (M7d slice CE).
        let t = serving(goods, t)
            .filter(|&g| in_use(goods, g, stores.get(g).copied().unwrap_or(0.0)) > 1e-9)
            .max_by(|&a, &b| {
                life_of(goods, a)
                    .total_cmp(&life_of(goods, b))
                    .then(b.cmp(&a))
            })
            .unwrap_or(t);
        if let (Some(def), Some(s)) = (
            goods.get(t).and_then(|g| g.tool.as_ref()),
            stores.get_mut(t),
        ) && def.life_h > 0.0
        {
            let before = *s;
            *s = (*s - hours.max(0.0) / def.life_h).max(0.0);
            // What a worn share leaves (ADR-0044 §1).
            if let Some((g, kg)) = def.scrap {
                let left = (before - *s) * kg;
                if left > 0.0 {
                    scrap.push((g, left));
                }
            }
        }
    }
    scrap
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::params::{Eaten, GoodUse, ToolDef};

    /// Minutes in which `machines` machines had crews of `crew` among `stints` (each from its
    /// first minute to before its last), counted minute by minute.
    fn crewed_minutes(stints: &[(i64, i64)], crew: usize, machines: usize) -> i64 {
        let last = stints.iter().map(|s| s.1).max().unwrap_or(0);
        (0..last)
            .map(|m| {
                let there = stints.iter().filter(|s| s.0 <= m && m < s.1).count();
                (there / crew).min(machines) as i64
            })
            .sum()
    }

    #[test]
    fn stints_at_a_machine_answer_once_for_every_minute_it_had_its_crew() {
        // Hands who come and go as they like (breadth-first slice B11a), against a count of every
        // minute. A plain congruential sequence gives the comings and goings.
        let mut x: u64 = 7;
        let mut next = |below: u64| {
            x = x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            (x >> 33) % below
        };
        let (mut ran, mut idle) = (0, 0);
        for _ in 0..2_000 {
            let hands = 1 + next(12) as usize;
            let crew = 1 + next(4) as usize;
            let machines = 1 + next(3) as usize;
            let mut stints: Vec<(i64, i64)> = (0..hands)
                .map(|_| {
                    let from = next(60) as i64;
                    (from, from + 1 + next(90) as i64)
                })
                .collect();
            stints.sort_by_key(|s| s.1);
            let mut sum = 0;
            for (i, &(begun, end)) in stints.iter().enumerate() {
                let still: Vec<i64> = stints[i + 1..].iter().map(|s| s.0).collect();
                let ran = machine_minutes(begun, &still, end, crew as u8, machines);
                assert!(
                    i64::from(ran) <= end - begun,
                    "more than the hand's own stint"
                );
                sum += i64::from(ran);
            }
            let counted = crewed_minutes(&stints, crew, machines);
            assert_eq!(sum, counted, "{stints:?} at {machines} machines of {crew}");
            if counted > 0 {
                ran += 1;
            } else {
                idle += 1;
            }
        }
        assert!(ran > 500 && idle > 100, "{ran} ran and {idle} idle");
    }

    #[test]
    fn a_crowd_at_one_machine_of_four_runs_it_for_one_shift() {
        for hands in 1..=8 {
            let runs: Vec<u32> = (0..hands)
                .map(|i| machine_minutes(0, &vec![0; hands - 1 - i], 600, 4, 1))
                .collect();
            let whole = if hands < 4 { 0 } else { 600 };
            assert_eq!(runs.iter().sum::<u32>(), whole, "{hands} hands: {runs:?}");
        }
        // Two shifts of four, one after the other, are the hours of both.
        let first: u32 = (0..4)
            .map(|i| machine_minutes(0, &[vec![0; 3 - i], vec![600; 4]].concat(), 600, 4, 1))
            .sum();
        let second: u32 = (0..4)
            .map(|i| machine_minutes(600, &vec![600; 3 - i], 1_200, 4, 1))
            .sum();
        assert_eq!((first, second), (600, 600));
    }

    #[test]
    fn a_dynamo_turns_its_share_of_the_shaft_into_current_up_to_its_rating() {
        let mut dynamo = good("dynamo", GoodUse::Tool, 0.0, Eaten::Never);
        dynamo.power = Some(crate::params::GoodPower {
            source: crate::params::PowerSource::Shaft,
            rated_kw: 10.0,
            share: 1.0,
            efficiency: 0.8,
            fuel: None,
        });
        let mut wheel = good("wheel", GoodUse::Tool, 0.0, Eaten::Never);
        wheel.power = Some(crate::params::GoodPower {
            source: crate::params::PowerSource::Water,
            rated_kw: 3.0,
            share: 1.0,
            efficiency: 0.3,
            fuel: None,
        });
        let goods = vec![wheel, dynamo];
        // 3 kW of shaft through one dynamo: 2.4 kW of current.
        assert!((dynamo_kw(&goods, &[1.0, 1.0], 3.0) - 2.4).abs() < 1e-9);
        // 20 kW of shaft: one dynamo is full at 10 kW, two give 16.
        assert!((dynamo_kw(&goods, &[0.0, 1.0], 20.0) - 10.0).abs() < 1e-9);
        assert!((dynamo_kw(&goods, &[0.0, 2.0], 20.0) - 16.0).abs() < 1e-9);
        // A worn one is no whole machine, and a still shaft gives nothing; a wheel is no dynamo.
        assert_eq!(dynamo_kw(&goods, &[0.0, 0.9], 3.0), 0.0);
        assert_eq!(dynamo_kw(&goods, &[0.0, 1.0], 0.0), 0.0);
        assert_eq!(dynamo_kw(&goods, &[5.0, 0.0], 3.0), 0.0);
        // Turned about (M11b, first part): 2.4 kW of current took 3 kW of shaft; what the dynamos
        // cannot give takes none.
        assert!((dynamo_shaft_kw(&goods, &[1.0, 1.0], 2.4) - 3.0).abs() < 1e-9);
        assert!((dynamo_shaft_kw(&goods, &[0.0, 1.0], 25.0) - 12.5).abs() < 1e-9);
        assert_eq!(dynamo_shaft_kw(&goods, &[0.0, 0.0], 1.0), 0.0);
        for kw in [0.5, 3.0, 9.0, 20.0] {
            let c = dynamo_kw(&goods, &[0.0, 2.0], kw);
            assert!((dynamo_shaft_kw(&goods, &[0.0, 2.0], c) - kw).abs() < 1e-9);
        }
    }

    fn good(id: &str, purpose: GoodUse, kcal: f64, eaten: Eaten) -> GoodDef {
        GoodDef {
            cook_wood_kg: 0.0,
            fuel: None,
            power: None,
            light: None,
            holder: None,
            telegraph: None,
            lift: None,
            beast: None,
            money: None,
            id: id.into(),
            name: id.into(),
            purpose,
            kcal_per_kg: kcal,
            half_life_days: 0.0,
            sheltered_half_life_days: 0.0,
            eaten,
            shared: false,
            reserve_for: None,
            tool: None,
            timber: None,
            store: None,
            fire: None,
        }
    }

    /// grain, seed, flour, bread, firewood, quern, oven.
    fn goods() -> Vec<GoodDef> {
        let mut seed = good("seed", GoodUse::Food, 3340.0, Eaten::Never);
        seed.reserve_for = Some(0);
        let mut quern = good("quern", GoodUse::Tool, 0.0, Eaten::Never);
        quern.tool = Some(ToolDef {
            life_h: 100.0,
            per_worker: 0.5,
            fixed: false,
            serves: None,
            crew: 1,
            scrap: None,
        });
        let mut oven = good("oven", GoodUse::Tool, 0.0, Eaten::Never);
        oven.tool = Some(ToolDef {
            life_h: 1000.0,
            per_worker: 0.0,
            fixed: true,
            serves: None,
            crew: 1,
            scrap: None,
        });
        vec![
            good("grain", GoodUse::Food, 3340.0, Eaten::Never),
            seed,
            good("flour", GoodUse::Food, 3340.0, Eaten::Never),
            good("bread", GoodUse::Food, 2570.0, Eaten::Raw),
            good("wood", GoodUse::Fuel, 0.0, Eaten::Never),
            quern,
            oven,
        ]
    }

    #[test]
    fn gas_keeps_to_the_room_of_its_whole_holders_and_the_rest_goes_to_the_air() {
        let mut holder = good("holder", GoodUse::Tool, 0.0, Eaten::Never);
        holder.tool = Some(ToolDef {
            life_h: 50_000.0,
            per_worker: 0.0,
            fixed: true,
            serves: None,
            crew: 1,
            scrap: None,
        });
        holder.holder = Some(crate::params::GoodHolder {
            good: Some(0),
            kg: 150.0,
        });
        let goods = vec![
            good("gas", GoodUse::Material, 0.0, Eaten::Never),
            holder,
            good("grain", GoodUse::Food, 3340.0, Eaten::Never),
        ];
        // Two whole holders hold 300 kg; grain no holder keeps.
        let mut stores = vec![400.0, 2.0, 50.0];
        assert_eq!(holder_room(&goods, &stores, 0), Some(300.0));
        assert_eq!(holder_room(&goods, &stores, 2), None);
        assert_eq!(keep_to_holders(&goods, &mut stores), vec![(0, 100.0)]);
        assert_eq!(stores, vec![300.0, 2.0, 50.0]);
        // Within the room nothing is lost; a holder short of whole holds nothing.
        assert!(keep_to_holders(&goods, &mut stores).is_empty());
        stores[1] = 0.9;
        assert_eq!(keep_to_holders(&goods, &mut stores), vec![(0, 300.0)]);
        assert_eq!(stores, vec![0.0, 0.9, 50.0]);
    }

    #[test]
    fn a_tool_that_stays_where_it_is_made_works_only_whole() {
        let goods = goods();
        let (quern, oven) = (5, 6);
        assert_eq!(
            in_use(&goods, oven, 0.5),
            0.0,
            "a half-built oven bakes nothing"
        );
        assert_eq!(in_use(&goods, oven, 0.999), 0.0, "nor one worn below whole");
        assert_eq!(in_use(&goods, oven, 1.2), 1.2);
        assert_eq!(
            in_use(&goods, quern, 0.05),
            0.05,
            "the last of a worn quern grinds"
        );
        assert_eq!(in_use(&goods, 0, 3.0), 3.0, "nor are other goods held back");
    }

    fn grind() -> RecipeDef {
        RecipeDef {
            elapsed_days: 0.0,
            kwh_per_unit: 0.0,
            id: "grind".into(),
            name: "Grind".into(),
            inputs: vec![(0, 1.0)],
            outputs: vec![(2, 0.95)],
            session_inputs: Vec::new(),
            unit_h: 0.5,
            session_h: 0.0,
            max_units: 0.0,
            tools: vec![5],
            skill: None,
            technique: None,
        }
    }

    fn oven_bake() -> RecipeDef {
        RecipeDef {
            elapsed_days: 0.0,
            kwh_per_unit: 0.0,
            id: "bake".into(),
            name: "Bake".into(),
            inputs: vec![(2, 1.0), (4, 0.1)],
            outputs: vec![(3, 1.3)],
            session_inputs: vec![(4, 20.0)],
            unit_h: 0.1,
            session_h: 2.0,
            max_units: 40.0,
            tools: vec![6],
            skill: None,
            technique: None,
        }
    }

    #[test]
    fn grain_ground_and_baked_waits_on_a_fire_as_cooked_food_does() {
        let mut goods = goods();
        let meat = goods.len();
        goods.push(good("meat", GoodUse::Food, 1500.0, Eaten::Cooked));
        let recipes = vec![grind(), oven_bake()];
        let all = |_: &RecipeDef| true;
        // Grain (0) and flour (2) become bread only in the oven's fire; seed (1) is kept back;
        // bread (3) is eaten as it is; meat is eaten cooked.
        let stores = [10.0, 5.0, 2.0, 1.0, 0.0, 1.0, 1.0, 0.5];
        let kcal = fire_waiting_kcal(&goods, &recipes, &stores, &all);
        assert!(
            (kcal - (12.0 * 3340.0 + 0.5 * 1500.0)).abs() < 1e-6,
            "{kcal}"
        );
        // With no way it can use to bake, grain and flour wait on no fire; cooked food still does.
        let no_bake = |r: &RecipeDef| r.id != "bake";
        let kcal = fire_waiting_kcal(&goods, &recipes, &stores, &no_bake);
        assert!((kcal - 0.5 * 1500.0).abs() < 1e-6, "{kcal}");
        // A way to a meal without a fire (flour eaten as it is) means the grain does not wait on
        // one.
        goods[2].eaten = Eaten::Raw;
        let kcal = fire_waiting_kcal(&goods, &recipes, &stores[..meat], &all);
        assert_eq!(kcal, 0.0);
    }

    #[test]
    fn drying_preserves_food_and_grinding_does_not() {
        let mut goods = goods();
        let meat = goods.len();
        goods.push(GoodDef {
            fuel: None,
            power: None,
            light: None,
            holder: None,
            telegraph: None,
            lift: None,
            beast: None,
            half_life_days: 3.0,
            ..good("meat", GoodUse::Food, 1500.0, Eaten::Cooked)
        });
        let dried = goods.len();
        goods.push(GoodDef {
            fuel: None,
            power: None,
            light: None,
            holder: None,
            telegraph: None,
            lift: None,
            beast: None,
            half_life_days: 180.0,
            ..good("dried", GoodUse::Food, 3750.0, Eaten::Raw)
        });
        let dry = RecipeDef {
            elapsed_days: 0.0,
            kwh_per_unit: 0.0,
            inputs: vec![(meat, 1.0)],
            outputs: vec![(dried, 0.4)],
            ..grind()
        };
        assert_eq!(preserves(&dry, &goods), Some(meat));
        assert_eq!(
            preserves(&grind(), &goods),
            None,
            "grinding keeps nothing from spoiling"
        );
        let barely = RecipeDef {
            elapsed_days: 0.0,
            kwh_per_unit: 0.0,
            outputs: vec![(meat, 1.0)],
            ..dry.clone()
        };
        assert_eq!(preserves(&barely, &goods), None);
    }

    #[test]
    fn a_household_wants_tools_by_its_adults_and_keeps_a_spare_in_hand() {
        let goods = goods();
        let wants = tool_wants(&goods, &|_| Some(3));
        assert_eq!(wants[5], 2.0, "half a quern a worker, rounded up");
        assert_eq!(wants[6], 0.0, "nobody wants an oven of their own");
        assert_eq!(wants[0], 0.0);
        // A tool only work the household does not know needs is not wanted.
        assert_eq!(tool_wants(&goods, &|_| None)[5], 0.0);
        assert_eq!(tool_need(2.0, 0.6), 1.0);
        assert!((tool_need(2.0, 2.0) - SPARE_TOOL).abs() < 1e-12);
        assert_eq!(tool_need(2.0, 2.5), 0.0);
        assert_eq!(tool_need(0.0, 0.0), 0.0);
    }

    #[test]
    fn seed_goes_into_the_quern_only_in_hunger_and_never_the_seed_for_the_fields() {
        let goods = goods();
        let r = grind();
        let mut stores = vec![2.0, 30.0, 0.0, 0.0, 0.0, 1.0, 0.0];
        let have = |s: &[f64], ok| available(s, &goods, 0, ok, &[(1, 20.0)]);
        assert_eq!(have(&stores, false), 2.0);
        assert_eq!(
            have(&stores, true),
            12.0,
            "10 kg of seed beyond the 20 kept"
        );
        let mut fed = stores.clone();
        assert_eq!(apply(&r, &mut fed, &goods, 50.0, 1.0, false, &[]), 2.0);
        assert_eq!(fed[1], 30.0, "no seed without hunger");
        let made = apply(&r, &mut stores, &goods, 50.0, 1.0, true, &[(1, 20.0)]);
        assert!((made - 12.0).abs() < 1e-12);
        assert!(stores[0].abs() < 1e-12 && (stores[1] - 20.0).abs() < 1e-12);
        assert!((stores[2] - 12.0 * 0.95).abs() < 1e-12);
    }

    #[test]
    fn an_oven_needs_its_firing_whatever_the_batch_and_bakes_no_more_than_it_holds() {
        let goods = goods();
        let r = oven_bake();
        let have = |s: &[f64]| {
            let s = s.to_vec();
            units_from_inputs(&r, &move |g| s[g])
        };
        assert_eq!(
            have(&[0.0, 0.0, 50.0, 0.0, 10.0, 0.0, 1.0]),
            0.0,
            "no fuel to heat it"
        );
        // 25 kg of fuel: 20 to heat the oven, 5 left for 50 units' 0.1 each.
        assert!((have(&[0.0, 0.0, 60.0, 0.0, 25.0, 0.0, 1.0]) - 50.0).abs() < 1e-9);
        // Time: two hours of firing, then 0.1 h a unit, at most 40 units.
        assert_eq!(units_in(&r, 60.0, 1.0), 0.0);
        assert!((units_in(&r, 180.0, 1.0) - 10.0).abs() < 1e-9);
        assert_eq!(units_in(&r, 6000.0, 1.0), 40.0);
        assert!((minutes_for(&r, 10.0, 1.0) - 180.0).abs() < 1e-9);
        let mut stores = vec![0.0, 0.0, 60.0, 0.0, 25.0, 0.0, 1.0];
        let made = apply(&r, &mut stores, &goods, 40.0, 1.0, false, &[]);
        assert_eq!(made, 40.0);
        assert!((stores[3] - 52.0).abs() < 1e-9 && (stores[4] - 1.0).abs() < 1e-9);
    }

    #[test]
    fn use_wears_a_tool_down_to_nothing_and_skill_makes_tools_that_last() {
        let goods = goods();
        let mut stores = vec![0.0, 0.0, 0.0, 0.0, 0.0, 1.5, 0.0];
        wear(&mut stores, &goods, &[5], 30.0);
        assert!((stores[5] - 1.2).abs() < 1e-12);
        wear(&mut stores, &goods, &[5], 500.0);
        assert_eq!(stores[5], 0.0);
        let make_quern = RecipeDef {
            elapsed_days: 0.0,
            kwh_per_unit: 0.0,
            id: "q".into(),
            name: "q".into(),
            inputs: Vec::new(),
            outputs: vec![(5, 1.0)],
            session_inputs: Vec::new(),
            unit_h: 20.0,
            session_h: 0.0,
            max_units: 1.0,
            tools: Vec::new(),
            skill: None,
            technique: None,
        };
        apply(&make_quern, &mut stores, &goods, 1.0, 1.4, false, &[]);
        assert!(
            (stores[5] - 1.4).abs() < 1e-12,
            "a master's quern lasts longer"
        );
    }

    fn recipe(id: &str, out: usize, inputs: Vec<(usize, f64)>, unit_h: f64) -> RecipeDef {
        RecipeDef {
            elapsed_days: 0.0,
            kwh_per_unit: 0.0,
            id: id.to_owned(),
            name: id.to_owned(),
            inputs,
            outputs: vec![(out, 1.0)],
            session_inputs: Vec::new(),
            unit_h,
            session_h: 0.0,
            max_units: 1.0,
            tools: Vec::new(),
            skill: None,
            technique: None,
        }
    }

    #[test]
    fn practice_is_the_hours_of_every_hand_in_what_was_made() {
        let mut goods = goods();
        let mut r = recipe("bake", 3, vec![(2, 1.0)], 0.5);
        r.session_h = 1.0;
        r.tools = vec![6];
        // An hour to begin and four units of half an hour each: three hours at a middling pace,
        // half of that at twice it.
        assert_eq!(practice_min(&goods, &r, 4.0, 1.0), 180);
        assert_eq!(practice_min(&goods, &r, 4.0, 2.0), 90);
        // Nothing made is no practice, the hour to begin included.
        assert_eq!(practice_min(&goods, &r, 0.0, 1.0), 0);
        assert_eq!(practice_min(&goods, &r, f64::NAN, 1.0), 0);
        // Four at one machine each give its hours.
        if let Some(tool) = &mut goods[6].tool {
            tool.crew = 4;
        }
        assert_eq!(practice_min(&goods, &r, 4.0, 1.0), 720);
    }

    /// Stone (0), an axe (1, 200 hours) and a copper axe (2, 600 hours) serving for it.
    fn axes() -> crate::params::Catalog {
        let mut stone = good("stone", GoodUse::Material, 0.0, Eaten::Never);
        stone.tool = None;
        let mut axe = good("axe", GoodUse::Tool, 0.0, Eaten::Never);
        axe.tool = Some(ToolDef {
            life_h: 200.0,
            per_worker: 0.5,
            fixed: false,
            serves: None,
            crew: 1,
            scrap: None,
        });
        let mut copper = good("copper_axe", GoodUse::Tool, 0.0, Eaten::Never);
        copper.tool = Some(ToolDef {
            life_h: 600.0,
            per_worker: 0.5,
            fixed: false,
            serves: Some(1),
            crew: 1,
            scrap: None,
        });
        crate::params::Catalog {
            goods: vec![stone, axe, copper],
            recipes: vec![
                recipe("make_axe", 1, vec![(0, 1.5)], 15.0),
                recipe("cast_axe", 2, Vec::new(), 20.0),
            ],
            ..crate::params::Catalog::default()
        }
    }

    #[test]
    fn a_tool_serving_for_another_does_its_work_and_is_worn_first() {
        let c = axes();
        assert_eq!(serving(&c.goods, 1).collect::<Vec<_>>(), vec![1, 2]);
        assert_eq!(served(&c.goods, 2), 1);
        let held = [0.0, 0.5, 1.0];
        assert!((tools_for(&c.goods, 1, &|g| held[g]) - 1.5).abs() < 1e-12);
        // Work needing an axe wears the copper axe, the longer-lived, while one is at hand.
        let mut stores = held.to_vec();
        wear(&mut stores, &c.goods, &[1], 60.0);
        assert!((stores[1] - 0.5).abs() < 1e-12, "the stone axe is not used");
        assert!(
            (stores[2] - 0.9).abs() < 1e-12,
            "the copper axe wears by 60/600"
        );
        // And the stone axe once no copper axe is left.
        let mut stores = vec![0.0, 0.5, 0.0];
        wear(&mut stores, &c.goods, &[1], 20.0);
        assert!((stores[1] - 0.4).abs() < 1e-12);
        // A tool serving for another is not wanted for itself.
        let wants = tool_wants_for(&c, &[30.0, 30.0], 16.0, &|_| true);
        assert_eq!(wants[2], 0.0);
    }

    #[test]
    fn a_household_makes_a_tool_the_way_that_costs_it_least_for_each_hour_of_use() {
        let c = axes();
        let lookup = Lookup::of(&c);
        let way = |w: Told| way_to_tool(&c, &lookup, 1, &w);
        // A stone axe at 16 hours for 200 hours' use; a copper axe at 30 hours for 600.
        let told = |copper: Option<f64>| Told {
            can: vec![true, true],
            ready: vec![true, true],
            hours: Some(vec![Some(16.0), copper]),
        };
        assert_eq!(way(told(Some(30.0))), Some(1), "the copper axe");
        // Dearer for each hour of use, or of a cost it cannot tell: its own way.
        assert_eq!(way(told(Some(60.0))), Some(0));
        assert_eq!(way(told(None)), Some(0));
        // A way it cannot work is never weighed, and its costs never asked.
        assert_eq!(
            way(Told {
                can: vec![true, false],
                ready: vec![true, true],
                hours: None,
            }),
            Some(0)
        );
    }

    /// Ways told by recipe: whether each can be worked, whether what it is worked with is at hand,
    /// and its hours a unit (none: a question that must not be asked).
    struct Told {
        can: Vec<bool>,
        ready: Vec<bool>,
        hours: Option<Vec<Option<f64>>>,
    }

    impl Weigh for Told {
        fn can_work(&self, r: usize) -> bool {
            self.can[r]
        }
        fn at_hand(&self, r: usize) -> bool {
            self.ready[r]
        }
        fn hours(&self, r: usize, _: usize, _: f64) -> Option<f64> {
            self.hours.as_ref().expect("hours asked with no choice")[r]
        }
    }

    #[test]
    fn of_two_recipes_for_one_tool_the_cheaper_is_taken_and_the_first_on_a_tie() {
        let mut c = axes();
        c.recipes.push(recipe("grind_axe", 1, vec![(0, 2.0)], 9.0));
        let lookup = Lookup::of(&c);
        assert_eq!(lookup.makers(1), [0, 2]);
        assert_eq!(lookup.makers(0), [0usize; 0]);
        let way = |hours: [Option<f64>; 3], ready: [bool; 3]| {
            let told = Told {
                can: vec![true, false, true],
                ready: ready.to_vec(),
                hours: Some(hours.to_vec()),
            };
            way_to_tool(&c, &lookup, 1, &told)
        };
        let all = [true; 3];
        assert_eq!(way([Some(16.0), None, Some(10.0)], all), Some(2));
        assert_eq!(way([Some(10.0), None, Some(16.0)], all), Some(0));
        assert_eq!(way([Some(16.0), None, Some(16.0)], all), Some(0), "a tie");
        assert_eq!(way([None, None, Some(16.0)], all), Some(2));
        // The cheaper wants a tool that is not at hand: the one it can work now is taken; with
        // neither at hand, the cheaper again.
        let without = [true, true, false];
        assert_eq!(way([Some(16.0), None, Some(10.0)], without), Some(0));
        assert_eq!(way([Some(16.0), None, Some(10.0)], [false; 3]), Some(2));
    }
}
