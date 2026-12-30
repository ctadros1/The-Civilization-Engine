//! What rows nobody knows cost a world, and whether they change it (B15 and B16's sleeping-rows
//! probe): a technique, a recipe, an activity and a good, added N times over to the loaded
//! catalogue, in memory and never in `content/`. The same small world is lived without them and with
//! them: a season by the minute, and a season by household, each after a purchase at a door in
//! another settlement. Every section a save would hold is compared, and a person's day is timed. It
//! only reads.
//!
//! ```sh
//! cargo run --release -p civ-sim --example sleeping_rows -- --arms 0,60,200,60d,60i --rounds 3
//! ```
//!
//! An arm is a number of rows and a letter for their kind:
//! - none, whole rows: each makes a good of its own by a technique of its own, and a tool among
//!   them has work, as unknown as its making. These are held to: the world must be the same.
//! - `d`, designs: each is a second way of making a good people have, by a technique of its own.
//! - `i`, idle tools: whole rows, but no work takes the tools among them.
//! - `g`, `t`, `r`, `a`: goods, techniques, recipes or activities alone, to see which kind costs.
//!
//! Every row copies one the content has, the sickle's first and then the rest in turn, so that it is
//! weighed as a real one is. Rows go last. Content is sorted by id and referred to by place, so rows
//! put anywhere else would move every index after them: the founders' techniques, the crop's goods,
//! what the land yields, and all a world holds.
//!
//! A save's bytes cannot be equal as they stand: the sections begin with the list of every good,
//! activity, recipe and technique, and hold a number for every good. So a world is written with the
//! catalogue it would have had without the rows, and what that leaves out, anything held, wanted,
//! known or done of a sleeping row, is looked for by itself.
//!
//! It fails if a world with whole rows is not the world without them, or if a check of its own does.
//! Designs and idle tools that change the world are its reading, not its failure.
//!
//! What it does not see: coins and notes are not copied, nor what trouble a technique says it
//! eases, which people try toward before anyone knows it and which so changes what they try at; a
//! world this small and this early holds, knows and makes little, so what a rich household's rows
//! cost is not in it; and a loaded save with rows is not tried.

use std::collections::{BTreeMap, BTreeSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::process::ExitCode;
use std::time::Instant;

use civ_agents::reports::{PriceReport, ReportHow};
use civ_agents::{Behavior, Catalog};
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_core::time::{DAYS_PER_YEAR, MINUTES_PER_DAY};
use civ_sim::{NewWorld, Sim, persist};

/// The good bought at the other settlement's door: one technique makes it, which its buyer hears of.
const BOUGHT: &str = "core:good/sickle";
/// The technique that makes it, which the buyers' settlement is made to forget.
const MADE_BY: &str = "core:technique/knapping";
/// Days the seller is given to offer it, and then the buyer to fetch it.
const OFFER_DAYS: u32 = 8;
const FETCH_DAYS: u32 = 10;

struct Args {
    arms: Vec<Arm>,
    days: u32,
    rounds: usize,
    every: u32,
    minutes: f64,
    seed: u64,
    band: u32,
    from: usize,
    detail: bool,
    household: bool,
}

/// What the rows of an arm are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Whole,
    Design,
    Idle,
    Goods,
    Techniques,
    Recipes,
    Activities,
}

impl Kind {
    fn of(letter: &str) -> Option<Kind> {
        Some(match letter {
            "" => Kind::Whole,
            "d" => Kind::Design,
            "i" => Kind::Idle,
            "g" => Kind::Goods,
            "t" => Kind::Techniques,
            "r" => Kind::Recipes,
            "a" => Kind::Activities,
            _ => return None,
        })
    }

    fn words(self) -> &'static str {
        match self {
            Kind::Whole => "whole rows, each with a good of its own",
            Kind::Design => "designs, each a second way to a good people have",
            Kind::Idle => "whole rows whose tools no work takes",
            Kind::Goods => "goods alone",
            Kind::Techniques => "techniques alone",
            Kind::Recipes => "recipes alone, of one technique and to one good",
            Kind::Activities => "activities alone, of one recipe",
        }
    }
}

#[derive(Clone, Debug)]
struct Arm {
    /// As it was asked for.
    name: String,
    rows: usize,
    kind: Kind,
}

impl Arm {
    fn parse(s: &str) -> Arm {
        let at = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
        let (n, letter) = s.split_at(at);
        Arm {
            name: s.to_owned(),
            rows: n.parse().expect("--arms N, or N and one of d i g t r a"),
            kind: Kind::of(letter).expect("--arms N, or N and one of d i g t r a"),
        }
    }

    /// Whether the world must be the one without rows.
    fn held_to(&self) -> bool {
        self.rows == 0 || self.kind == Kind::Whole
    }
}

fn args() -> Args {
    let mut a = Args {
        arms: Vec::new(),
        days: (DAYS_PER_YEAR / 4) as u32,
        rounds: 3,
        every: 7,
        minutes: 100.0,
        seed: 10,
        band: 30,
        from: 0,
        detail: true,
        household: true,
    };
    let mut arms = "0,60,200,60d,60i".to_owned();
    let mut it = std::env::args().skip(1);
    while let Some(flag) = it.next() {
        let value = it.next().unwrap_or_default();
        match flag.as_str() {
            "--arms" => arms = value,
            "--days" => a.days = value.parse().expect("--days N"),
            "--rounds" => a.rounds = value.parse().expect("--rounds N"),
            // The save is compared every N days of the season, and at its end.
            "--every" => a.every = value.parse().expect("--every DAYS"),
            // No life is begun that would run past these.
            "--minutes" => a.minutes = value.parse().expect("--minutes N"),
            "--seed" => a.seed = value.parse().expect("--seed N"),
            "--band" => a.band = value.parse().expect("--band PEOPLE"),
            // The first row copies the Nth template: to find by halves which row changes a world.
            "--from" => a.from = value.parse().expect("--from N"),
            "--by" => match value.as_str() {
                "minute" => a.household = false,
                "household" => a.detail = false,
                "both" => {}
                other => panic!("--by minute, household or both, not {other}"),
            },
            other => panic!("unknown flag {other}"),
        }
    }
    a.arms = arms.split(',').map(|s| Arm::parse(s.trim())).collect();
    // Everything is read against the world without rows, so it is always there and first.
    a.arms.retain(|x| x.rows > 0);
    a.arms.insert(0, Arm::parse("0"));
    a.every = a.every.max(1);
    a.rounds = a.rounds.max(1);
    a
}

/// The activities whose rows are copied, the bought good's first and then in the catalogue's
/// order: every `make` activity whose recipe gives something, but coins and notes.
fn templates(c: &Catalog) -> Vec<usize> {
    let made = |a: usize| {
        let r = c.recipes.get(c.activities[a].recipe?)?;
        let &(g, amount) = r.outputs.first()?;
        (amount > 0.0).then_some(g)
    };
    let mut out: Vec<usize> = (0..c.activities.len())
        .filter(|&a| c.activities[a].behavior == Behavior::Make)
        .filter(|&a| made(a).is_some_and(|g| c.goods[g].money.is_none()))
        .collect();
    out.sort_by_key(|&a| made(a).is_none_or(|g| c.goods[g].id != BOUGHT));
    out
}

/// `plain` with `arm`'s rows after its own.
fn with_rows(plain: &ContentRegistry, arm: &Arm, from: usize) -> Result<ContentRegistry, String> {
    let mut content = plain.clone();
    let old = &plain.catalog;
    let list = templates(old);
    if list.is_empty() {
        return Err("the content has no recipe to copy".to_owned());
    }
    let c = &mut content.catalog;
    let first_technique = old.techniques.len();
    let every_part = matches!(arm.kind, Kind::Whole | Kind::Design | Kind::Idle);
    for i in 0..arm.rows {
        let a = &old.activities[list[(from + i) % list.len()]];
        let Some(r) = a.recipe.and_then(|r| old.recipes.get(r)) else {
            return Err(format!("{} has no recipe", a.id));
        };
        // Recipes alone share the first row's technique and good, activities its recipe too.
        let first = i == 0;
        let has = |kinds: &[Kind], shared: &[Kind]| {
            every_part || kinds.contains(&arm.kind) || (first && shared.contains(&arm.kind))
        };
        if has(&[Kind::Techniques], &[Kind::Recipes, Kind::Activities]) {
            let like = r.technique.or(a.technique).unwrap_or(0);
            let Some(mut t) = old.techniques.get(like).cloned() else {
                return Err("the content has no technique to copy".to_owned());
            };
            t.id = format!("sleeping:technique/row_{i:04}");
            t.name = format!("Sleeping technique {i}");
            // Nobody grows up in it, and nobody can find the first, which all the others ask: the
            // rest are practised as the ones they copy are, and never found. None says it eases a
            // trouble: some sessions of trying are at what cannot come off yet, one drawn from all
            // that might ease the trouble (slice B06), so one more is another draw, and rightly.
            t.upbringing = false;
            t.answers_spoilage = Vec::new();
            t.answers = Default::default();
            if c.techniques.len() == first_technique {
                t.requires = Vec::new();
                t.tried_in = Vec::new();
            } else {
                t.requires = vec![vec![first_technique]];
            }
            c.techniques.push(t);
        }
        let (out, _) = r.outputs[0];
        let has_good =
            arm.kind != Kind::Design && has(&[Kind::Goods], &[Kind::Recipes, Kind::Activities]);
        if has_good {
            let mut g = old.goods[out].clone();
            g.id = format!("sleeping:good/row_{i:04}");
            g.name = format!("Sleeping good {i}");
            if !every_part {
                // A tool with no work would be wanted: what is asked here is the cost alone.
                g.tool = None;
            }
            c.goods.push(g);
        }
        // What was just added, or the first row's where the arm shares it.
        let technique = c.techniques.len().saturating_sub(1);
        let good = c.goods.len().saturating_sub(1);
        if has(&[Kind::Recipes], &[Kind::Activities]) {
            let mut way = r.clone();
            way.id = format!("sleeping:recipe/row_{i:04}");
            way.name = format!("Sleeping recipe {i}");
            way.technique = Some(technique);
            if arm.kind != Kind::Design {
                way.outputs[0].0 = good;
            }
            c.recipes.push(way);
        }
        if has(&[Kind::Activities], &[]) {
            let mut work = a.clone();
            work.id = format!("sleeping:activity/row_{i:04}");
            work.name = format!("Sleeping work {i}");
            work.recipe = Some(c.recipes.len().saturating_sub(1));
            work.technique = a.technique.map(|_| technique);
            // A tool people could make has work that takes it, as every tool in content does.
            if arm.kind == Kind::Whole && c.goods[good].tool.is_some() {
                work.tools.push(good);
            }
            c.activities.push(work);
        }
    }
    let kept = c.goods[..old.goods.len()] == old.goods[..]
        && c.techniques[..old.techniques.len()] == old.techniques[..]
        && c.recipes[..old.recipes.len()] == old.recipes[..]
        && c.activities[..old.activities.len()] == old.activities[..];
    if !kept {
        return Err("the rows moved the content's own".to_owned());
    }
    Ok(content)
}

/// By section, the digest of its bytes and how many there are.
type Sections = BTreeMap<String, (u64, usize)>;

fn sections_of(sim: &Sim) -> Sections {
    let mut out: BTreeMap<String, (DefaultHasher, usize)> = BTreeMap::new();
    for s in persist::encode_sections(sim) {
        let (hasher, bytes) = out.entry(s.tag.to_string()).or_default();
        s.index.hash(hasher);
        s.bytes.hash(hasher);
        *bytes += s.bytes.len();
    }
    out.into_iter()
        .map(|(tag, (hasher, bytes))| (tag, (hasher.finish(), bytes)))
        .collect()
}

/// The sections of `sim` written with the catalogue `plain` in its rules' place, which is put back.
fn plainly(sim: &mut Sim, plain: &Catalog) -> Result<Sections, String> {
    let shared = || "the world's rules are shared, and cannot be written plainly".to_owned();
    let rules = sim.rules_mut_for_tests().ok_or_else(shared)?;
    let rows = std::mem::replace(&mut rules.catalog, plain.clone());
    let out = sections_of(sim);
    sim.rules_mut_for_tests().ok_or_else(shared)?.catalog = rows;
    Ok(out)
}

/// What each person knows or has heard of, of the content's own techniques, and how it came to them.
type Heard = BTreeMap<(PermanentId, usize), String>;

fn heard(sim: &Sim, techniques: usize) -> Heard {
    let mut out = Heard::new();
    for (_, p) in sim.people().people.iter() {
        for k in &p.knows {
            let t = usize::from(k.technique);
            if t < techniques {
                let how = if k.known { "knows" } else { "has heard of" };
                out.insert((p.id, t), format!("{how} it ({:?})", k.source));
            }
        }
    }
    out
}

/// Everything found of a sleeping row in a world, where nothing should be: how many of each, and
/// the first.
fn awake(sim: &mut Sim, plain: &Catalog) -> BTreeMap<&'static str, (usize, String)> {
    let mut out: BTreeMap<&'static str, (usize, String)> = BTreeMap::new();
    let catalog = sim.rules().catalog.clone();
    let mut note = |what: &'static str, id: Option<&String>| {
        let first = out
            .entry(what)
            .or_insert_with(|| (0, id.cloned().unwrap_or_default()));
        first.0 += 1;
    };
    let (goods, techniques) = (plain.goods.len(), plain.techniques.len());
    let (recipes, activities) = (plain.recipes.len(), plain.activities.len());
    let good = |g: usize| catalog.goods.get(g).map(|d| &d.id);
    let tail =
        |v: &[f64]| -> Vec<usize> { (goods..v.len()).filter(|&g| v[g].abs() > 0.0).collect() };
    let pop = sim.people();
    for (_, p) in pop.people.iter() {
        for k in &p.knows {
            let t = usize::from(k.technique);
            if t >= techniques {
                note(
                    "known or heard of",
                    catalog.techniques.get(t).map(|d| &d.id),
                );
            }
        }
        let def = usize::from(p.act.def);
        if def >= activities && def < catalog.activities.len() {
            note("being done", Some(&catalog.activities[def].id));
        }
        if let Some(g) = p.carrying.good.map(usize::from).filter(|&g| g >= goods) {
            note("carried", good(g));
        }
        for r in &p.receipts {
            for &(def, why) in &r.excluded {
                let def = usize::from(def);
                if let Some(a) = catalog.activities.get(def).filter(|_| def >= activities) {
                    note(
                        "named in a choice's four reasons left out",
                        Some(&format!("{} ({why:?})", a.id)),
                    );
                }
            }
        }
    }
    for (_, x) in pop.households.iter() {
        for g in tail(&x.stores) {
            note("held by a household", good(g));
        }
        for o in x.offers.iter().filter(|o| usize::from(o.good) >= goods) {
            note("offered by a household", good(usize::from(o.good)));
        }
        for o in x.offers.iter().filter(|o| usize::from(o.payment) >= goods) {
            note(
                "taken in payment by a household",
                good(usize::from(o.payment)),
            );
        }
        for season in [&x.tallies.now, &x.tallies.last] {
            for g in season.lacked.iter().map(|l| usize::from(l.0)) {
                if g >= goods {
                    note("gone without by a household", good(g));
                }
            }
        }
        for b in x.batches.iter().filter(|b| b.recipe >= recipes) {
            note(
                "under way at a hearth",
                catalog.recipes.get(b.recipe).map(|r| &r.id),
            );
        }
    }
    for f in &pop.firms {
        for g in tail(&f.stores) {
            note("held by a workshop", good(g));
        }
        for o in f.offers.iter().filter(|o| usize::from(o.payment) >= goods) {
            note(
                "taken in payment by a workshop",
                good(usize::from(o.payment)),
            );
        }
        for &l in f.lines.iter().filter(|&&l| usize::from(l) >= goods) {
            note("a workshop's line", good(usize::from(l)));
        }
    }
    let polities = pop.polities.iter().map(|p| &p.stores);
    let stores = polities
        .chain(pop.factions.list.iter().map(|f| &f.stores))
        .chain(pop.consignments.iter().map(|c| &c.stores));
    for g in stores.flat_map(|v| tail(v)) {
        note("held by a polity, a faction or a boat", good(g));
    }
    for m in &pop.markets {
        for g in tail(&m.unmet) {
            note("asked for in a market in vain", good(g));
        }
        for g in tail(&m.sold) {
            note("sold in a market", good(g));
        }
    }
    let homes: Vec<PermanentId> = pop.households.iter().map(|(_, x)| x.id).collect();
    let wanted: Vec<Vec<f64>> = sim.with_ctx_for_tests(|pop, ctx| {
        homes
            .iter()
            .map(|&h| pop.tools_wanted_for_tests(ctx, h))
            .collect()
    });
    for g in wanted.iter().flat_map(|v| tail(v)) {
        note("a tool a household wants", good(g));
    }
    out
}

/// A purchase at a door in another settlement: when, who bought, and what.
type Fetched = BTreeSet<(i64, PermanentId, u16)>;

/// The purchases between places the markets still remember.
fn fetched(sim: &Sim, into: &mut Fetched) {
    for m in &sim.people().markets {
        for t in m.recent.iter().filter(|t| t.from.is_some()) {
            into.insert((t.at.minutes(), t.buyer, t.good));
        }
    }
}

/// Purchases between places in all, by the count each pair of settlements keeps.
fn bought(sim: &Sim) -> u32 {
    sim.people().contacts.years.values().map(|c| c.bought).sum()
}

/// Nanoseconds of processor this thread has had; nothing where the system does not say.
fn thread_ns() -> Option<f64> {
    let line = std::fs::read_to_string("/proc/thread-self/schedstat").ok()?;
    line.split_whitespace().next()?.parse().ok()
}

/// One world lived.
struct Life {
    /// By day, the sections written plainly.
    days: BTreeMap<i64, Sections>,
    /// At the end, the sections as they would be saved.
    raw: Sections,
    heap: usize,
    heard: Heard,
    awake: BTreeMap<&'static str, (usize, String)>,
    fetched: Fetched,
    /// Purchases between places before the season and by its end.
    bought: (u32, u32),
    people: (usize, usize),
    person_days: f64,
    thread_ns: Option<f64>,
    wall_s: f64,
}

impl Life {
    /// Milliseconds of processor a person's day took.
    fn ms(&self) -> Option<f64> {
        self.thread_ns
            .filter(|&ns| ns > 0.0 && self.person_days > 0.0)
            .map(|ns| ns / 1e6 / self.person_days)
    }
}

fn found(content: &ContentRegistry, a: &Args) -> Result<Sim, String> {
    Sim::create_for_tests(
        &NewWorld {
            name: "Sleeping rows".to_owned(),
            seed: a.seed,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 768,
            band_size: a.band,
            neighbours: vec![a.band],
            neighbours_known: true,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content,
        [7; 16],
    )
    .map_err(|e| format!("the world was not made: {e}"))
}

fn homes_of(sim: &Sim, settlement: PermanentId) -> Vec<PermanentId> {
    let mut found: Vec<_> = sim
        .people()
        .households
        .iter()
        .filter(|(_, x)| x.settlement == Some(settlement) && !x.members.is_empty())
        .map(|(_, x)| (std::cmp::Reverse(x.members.len()), x.id))
        .collect();
    found.sort();
    found.into_iter().map(|x| x.1).collect()
}

fn give(sim: &mut Sim, household: PermanentId, kg: &[(usize, f64)]) {
    for (_, h) in sim.people_mut_for_tests().households.iter_mut() {
        if h.id == household {
            for &(g, v) in kg {
                h.stores[g] = v;
            }
        }
    }
}

fn a_day(sim: &mut Sim) -> Result<(), String> {
    sim.advance_minutes(MINUTES_PER_DAY)
        .map(|_| ())
        .map_err(|e| format!("the world stopped: {e}"))
}

/// Sets up a purchase between places as `tests/fetch.rs` does, an hour and three quarters' walk
/// apart: the largest household of the second settlement offers sickles, nobody of the first has
/// one or can make one, and its largest household has grain to pay with and has been told of the
/// offer. Then lives the days the trip is given, to the midnight after them.
fn stage(sim: &mut Sim, seen: &mut Fetched) -> Result<(), String> {
    let index = |sim: &Sim, id: &str| {
        let found = sim.rules().catalog.good_index(id);
        found.ok_or_else(|| format!("the content has no {id}"))
    };
    let (sickle, grain, provisions) = (
        index(sim, BOUGHT)?,
        index(sim, "core:good/grain")?,
        index(sim, "core:good/provisions")?,
    );
    let (toolstone, timber, firewood) = (
        index(sim, "core:good/toolstone")?,
        index(sim, "core:good/timber")?,
        index(sim, "core:good/firewood")?,
    );
    let Some(made_by) = sim.rules().catalog.technique_index(MADE_BY) else {
        return Err(format!("the content has no {MADE_BY}"));
    };
    let shared = || "the world's rules are shared, and cannot be set".to_owned();
    // Nobody borrows, so nobody is fed by a loan and makes sickles again.
    let rules = sim.rules_mut_for_tests().ok_or_else(shared)?;
    rules.people.credit.least_days = 1e9;
    a_day(sim)?;
    let places: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
    let &[a, b, ..] = places.as_slice() else {
        return Err("fewer than two settlements were founded".to_owned());
    };
    let first_home = |sim: &Sim, s: PermanentId| {
        let first = homes_of(sim, s).first().copied();
        first.ok_or_else(|| "a settlement has no household".to_owned())
    };
    let seller = first_home(sim, b)?;
    give(sim, seller, &[(sickle, 14.0), (grain, 0.0)]);
    // Its food is what it keeps to its harvest and no more: it wants grain, and is not hungry.
    let (_, keep) = sim.with_ctx_for_tests(|pop, ctx| pop.food_short_for_tests(ctx, seller));
    let kcal = sim.rules().catalog.goods[provisions].kcal_per_kg;
    give(sim, seller, &[(provisions, keep / kcal.max(1e-9))]);
    let offers = |sim: &Sim| {
        sim.people()
            .household(seller)
            .is_some_and(|h| h.offers.iter().any(|o| usize::from(o.good) == sickle))
    };
    for _ in 0..OFFER_DAYS {
        if offers(sim) {
            break;
        }
        a_day(sim)?;
    }
    if !offers(sim) {
        return Err(format!("the seller offered no sickle in {OFFER_DAYS} days"));
    }
    for h in homes_of(sim, a) {
        give(sim, h, &[(sickle, 0.0), (toolstone, 0.0), (timber, 0.0)]);
    }
    let buyer = first_home(sim, a)?;
    give(
        sim,
        buyer,
        &[(grain, 3000.0), (provisions, 60.0), (firewood, 400.0)],
    );
    let in_a: BTreeSet<PermanentId> = sim
        .people()
        .households
        .iter()
        .filter(|(_, h)| h.settlement == Some(a))
        .flat_map(|(_, h)| h.members.clone())
        .collect();
    for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
        if in_a.contains(&p.id) {
            p.knows.retain(|k| usize::from(k.technique) != made_by);
        }
    }
    // The purchase is the matter, not the walk.
    let rules = sim.rules_mut_for_tests().ok_or_else(shared)?;
    rules.people.decision.w_walk_hour = 1.0;
    let day = sim.now().day_index();
    let pop = sim.people_mut_for_tests();
    let Some((teller, terms)) = pop.household(seller).and_then(|h| {
        let of_sickles = h.offers.iter().filter(|o| usize::from(o.good) == sickle);
        Some((*h.members.first()?, of_sickles.copied().collect::<Vec<_>>()))
    }) else {
        return Err("the seller is gone".to_owned());
    };
    for o in terms {
        pop.reports.note(
            buyer,
            PriceReport {
                market: b,
                seller,
                firm: false,
                good: o.good,
                payment: o.payment,
                price: o.price,
                ask_h: o.ask_h,
                units: o.units,
                day,
                how: ReportHow::Told,
                from: Some(teller),
            },
        );
    }
    for _ in 0..FETCH_DAYS {
        a_day(sim)?;
        fetched(sim, seen);
    }
    sim.advance_to_midnight()
        .map_err(|e| format!("the world stopped: {e}"))?;
    fetched(sim, seen);
    Ok(())
}

/// Lives the world of `content`, `plain` being the catalogue without its rows. Only the season's
/// days are timed: not the making of the world, the purchase before it, nor the reading.
fn live(
    content: &ContentRegistry,
    plain: &Catalog,
    a: &Args,
    by_household: bool,
) -> Result<Life, String> {
    let mut sim = found(content, a)?;
    if let Some(problem) = sim.founding_problem() {
        return Err(format!("the band could not settle: {problem}"));
    }
    let mut seen = Fetched::new();
    stage(&mut sim, &mut seen)?;
    if by_household {
        let all: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
        sim.set_household_resolved(all);
    }
    let before = bought(&sim);
    let began = sim.people().living();
    let mut days = BTreeMap::new();
    let (mut person_days, mut wall_s) = (0.0, 0.0);
    let mut spent = Some(0.0);
    for day in 0..a.days {
        if day.is_multiple_of(a.every) {
            days.insert(sim.now().day_index(), plainly(&mut sim, plain)?);
        }
        person_days += sim.people().living() as f64;
        let (from, clock) = (thread_ns(), Instant::now());
        sim.advance_to_midnight()
            .map_err(|e| format!("the world stopped: {e}"))?;
        wall_s += clock.elapsed().as_secs_f64();
        spent = match (spent, from, thread_ns()) {
            (Some(s), Some(from), Some(to)) => Some(s + to - from),
            _ => None,
        };
        fetched(&sim, &mut seen);
    }
    days.insert(sim.now().day_index(), plainly(&mut sim, plain)?);
    Ok(Life {
        days,
        raw: sections_of(&sim),
        heap: sim.heap_bytes().iter().map(|&(_, n)| n).sum(),
        heard: heard(&sim, plain.techniques.len()),
        fetched: seen,
        bought: (before, bought(&sim)),
        people: (began, sim.people().living()),
        person_days,
        thread_ns: spent,
        wall_s,
        // Last, as it asks the world questions no day of its own would.
        awake: awake(&mut sim, plain),
    })
}

/// Sections that say when a save was made and with what content, never the same in two of them.
fn apart(tag: &str) -> bool {
    tag == "meta" || tag == "content"
}

/// The sections in which `b` is not `a`, each with the first day read on which it was not.
fn unlike(a: &Life, b: &Life) -> BTreeMap<String, i64> {
    let mut out = BTreeMap::new();
    let empty = Sections::new();
    let days: BTreeSet<i64> = a.days.keys().chain(b.days.keys()).copied().collect();
    for day in days {
        let (x, y) = (
            a.days.get(&day).unwrap_or(&empty),
            b.days.get(&day).unwrap_or(&empty),
        );
        let tags: BTreeSet<&String> = x.keys().chain(y.keys()).collect();
        for tag in tags {
            if !apart(tag) && x.get(tag) != y.get(tag) {
                out.entry(tag.clone()).or_insert(day);
            }
        }
    }
    out
}

/// The reader most likely to have let sleeping rows into section `tag`, from reading the code
/// (`civ-agents/src`, as this branch stands).
fn reader(tag: &str) -> &'static str {
    match tag {
        "people" => {
            "population/knowledge.rs:1022 see_made_with: a good made by two techniques shows its \
             buyer neither; else population.rs:6800 best_make by way of decide.rs:2872, where a \
             recipe nobody knows can name a tool as one work waits on"
        }
        "know" => "population/knowledge.rs:419 discover, or see_made_with before it (1022)",
        "receipts" => {
            "population.rs:7522: a choice keeps the first four reasons things were left out, and a \
             sleeping activity is left out like any other (decide.rs:2874)"
        }
        "houses" => {
            "population/market.rs post_terms: a household takes in payment what it wants and has a \
             price of, so a food nobody ever made must have none (population/known_rows.rs \
             price_food_by_energy); else make.rs tool_ages, for a tool no work takes"
        }
        "market" => {
            "population/market.rs:1178: a tool wanted and offered by nobody is written down as \
             asked for, by make.rs:129 tool_ages"
        }
        "firms" => "population/market.rs:3618 for_sale, by what the market says was asked for",
        "drives" | "gas" | "wires" => "population/drive.rs:1203 cap_power_wants",
        _ => "none was found of its own: most likely it follows those that differ first",
    }
}

fn median(of: &[f64]) -> Option<f64> {
    let mut v = of.to_vec();
    v.sort_by(f64::total_cmp);
    let n = v.len();
    match n {
        0 => None,
        _ if n % 2 == 1 => Some(v[n / 2]),
        _ => Some((v[n / 2 - 1] + v[n / 2]) / 2.0),
    }
}

/// What each round of an arm gave.
type Rounds = Vec<Result<Life, String>>;

fn first_lived(rounds: &[Result<Life, String>]) -> Option<&Life> {
    rounds.iter().find_map(|r| r.as_ref().ok())
}

/// Prints what the rows changed, and says which of the reading's requirements failed.
fn print_changes(lived: &[Rounds], arms: &[Arm], plain: &Catalog, faults: &mut Vec<String>) {
    let Some(base) = first_lived(&lived[0]) else {
        println!("  NOT MEASURED: the world without rows was not lived");
        faults.push("the world without rows was not lived".to_owned());
        return;
    };
    let of = |g: u16| plain.goods.get(usize::from(g));
    println!(
        "  without rows: {} people, {} at the end; {} bought in the other settlement before the \
         season, {} in it",
        base.people.0,
        base.people.1,
        base.bought.0,
        base.bought.1.saturating_sub(base.bought.0),
    );
    for &(at, who, g) in base.fetched.iter().take(5) {
        let name = of(g).map_or("?", |d| d.name.as_str());
        println!(
            "    day {}: {who} bought {name} there",
            at.div_euclid(MINUTES_PER_DAY)
        );
    }
    if base.fetched.is_empty() {
        println!("  NO PURCHASE BETWEEN PLACES: what a buyer sees there is NOT MEASURED");
        faults.push("nobody bought in another settlement".to_owned());
    } else if !base
        .fetched
        .iter()
        .any(|&(_, _, g)| of(g).is_some_and(|d| d.id == BOUGHT))
    {
        println!("  no sickle was bought there: what its buyer hears of is NOT MEASURED");
        faults.push("no sickle was bought in another settlement".to_owned());
    }
    for (arm, rounds) in arms.iter().zip(lived) {
        println!("  {} ({}):", arm.name, arm.kind.words());
        for (n, r) in rounds.iter().enumerate() {
            if let Err(why) = r {
                println!("    round {}: NOT FINISHED, {why}", n + 1);
                faults.push(format!("{} was not finished: {why}", arm.name));
            }
        }
        let Some(life) = first_lived(rounds) else {
            println!("    NOT MEASURED");
            continue;
        };
        // Lived again, a world must be itself, or nothing here says anything.
        let again: BTreeSet<String> = rounds
            .iter()
            .flatten()
            .flat_map(|other| unlike(life, other).into_keys())
            .collect();
        if !again.is_empty() {
            println!("    A FAULT OF THE READING: lived twice, it differs in {again:?}");
            faults.push(format!("{} lived twice is two worlds", arm.name));
        }
        for (what, (n, first)) in &life.awake {
            println!("    {n} {what}, the first {first}");
        }
        if arm.rows == 0 {
            println!("    the world the others are held against");
            continue;
        }
        if life.awake.is_empty() {
            println!("    no row of it is known, held, wanted, offered, asked for or done");
        } else if arm.held_to() {
            faults.push(format!("{}: a sleeping row is not asleep", arm.name));
        }
        let changed = unlike(base, life);
        if changed.is_empty() {
            println!(
                "    the same world: every section but meta and content, on {} days read",
                life.days.len()
            );
        } else {
            let first = changed.values().min().copied().unwrap_or(0);
            println!(
                "    ANOTHER WORLD: {} sections differ, the first by day {first}",
                changed.len()
            );
            let mut order: Vec<(&i64, &String)> = changed.iter().map(|(t, d)| (d, t)).collect();
            order.sort();
            for (day, tag) in order {
                println!("      {tag} by day {day}: {}", reader(tag));
            }
            if arm.held_to() {
                faults.push(format!("{}: the world is not the same", arm.name));
            }
        }
        print_heard(base, life, plain);
        let raw = base
            .raw
            .iter()
            .filter(|(tag, had)| !apart(tag) && life.raw.get(*tag) != Some(*had))
            .count();
        let bytes = |l: &Life| l.raw.values().map(|&(_, n)| n).sum::<usize>() as f64 / 1024.0;
        println!(
            "    as it would be saved {raw} sections differ, for the lists they carry; {:+.1} KiB \
             before it is packed, {:+.1} KiB in memory",
            bytes(life) - bytes(base),
            (life.heap as f64 - base.heap as f64) / 1024.0
        );
    }
}

/// Who knows or has heard of other techniques than they had without the rows.
fn print_heard(base: &Life, life: &Life, plain: &Catalog) {
    let all: BTreeSet<_> = base.heard.keys().chain(life.heard.keys()).collect();
    let unlike: Vec<_> = all
        .into_iter()
        .filter(|&k| base.heard.get(k) != life.heard.get(k))
        .collect();
    if unlike.is_empty() {
        return;
    }
    println!(
        "    {} things known or heard of are not as they were:",
        unlike.len()
    );
    for &&(who, t) in unlike.iter().take(5) {
        let name = plain.techniques.get(t).map_or("?", |d| d.name.as_str());
        let say = |l: &Life| {
            let how = l.heard.get(&(who, t)).cloned();
            how.unwrap_or_else(|| "has not heard of it".to_owned())
        };
        println!(
            "      {name}: {who} {} without the rows, and {} with them",
            say(base),
            say(life)
        );
    }
}

fn print_times(lived: &[Rounds], arms: &[Arm]) {
    println!("  processor a person's day, milliseconds, each round in turn:");
    let of = |rounds: &[Result<Life, String>]| -> Vec<f64> {
        rounds.iter().flatten().filter_map(Life::ms).collect()
    };
    let base = of(&lived[0]);
    let spread = |v: &[f64]| {
        v.iter().copied().fold(f64::NEG_INFINITY, f64::max)
            - v.iter().copied().fold(f64::INFINITY, f64::min)
    };
    let first = first_lived(&lived[0]);
    for (arm, rounds) in arms.iter().zip(lived) {
        let ms = of(rounds);
        let Some(middle) = median(&ms) else {
            println!("    {:>6}  NOT MEASURED", arm.name);
            continue;
        };
        let each: Vec<String> = ms.iter().map(|x| format!("{x:.3}")).collect();
        let (days, wall): (f64, f64) = rounds
            .iter()
            .flatten()
            .fold((0.0, 0.0), |s, l| (s.0 + l.person_days, s.1 + l.wall_s));
        let mut line = format!(
            "    {:>6}  {middle:.3} (rounds {}; {:.3} by the clock)",
            arm.name,
            each.join(", "),
            wall * 1000.0 / days.max(1.0)
        );
        if arm.rows > 0
            && let Some(without) = median(&base)
        {
            let more = middle - without;
            line.push_str(&format!(
                "; {:+.1} %, {:+.2} microseconds a row",
                100.0 * more / without.max(1e-12),
                more * 1000.0 / arm.rows as f64
            ));
            if more.abs() <= spread(&base).max(spread(&ms)) {
                line.push_str("; no more than rounds of one world differ by");
            }
            let same = first
                .zip(first_lived(rounds))
                .is_some_and(|(a, b)| unlike(a, b).is_empty());
            if !same {
                line.push_str("; another life, so not like for like");
            }
        }
        if ms.len() < 2 {
            line.push_str("; one round only, so its spread is NOT MEASURED");
        }
        println!("{line}");
    }
}

/// The loops of a decision that walk every good, recipe, activity or technique, in the order they
/// are believed to cost, from reading: none of it was timed. In `civ-agents/src`, as this branch
/// stands, with what each could walk instead.
const LOOPS: &[(&str, &str)] = &[
    (
        "decide.rs candidates; population.rs best_make",
        "every activity at every decision; a make activity nobody knows is weighed whole and only \
         then left out. The four reasons a choice shows, and the tool work not known names as \
         waited on, both come of that, so it is not exact to pass such work over",
    ),
    (
        "population.rs decide",
        "a cell for every good, every good some five times, every recipe once for the stores it \
         could make, and a cell and a kind of place for every activity",
    ),
    (
        "population/market.rs holding_with",
        "every good three times and two lists, once a decision and at every review; for a household \
         with a workshop every recipe a line",
    ),
    (
        "make.rs tool_ages",
        "every activity, and three lists by good or technique, at every decision, and twice at the \
         week's look (population/trying.rs look_at)",
    ),
    (
        "value.rs own_costs_turned; population/market.rs own_costs_with",
        "every recipe once at the first ask of each decision and review, and then those it knows; \
         around it six lists by good or technique, copied at every ask",
    ),
    (
        "make.rs Lookup",
        "every good and every recipe, once a question: made once with the catalogue, it would cost \
         nothing",
    ),
    (
        "population/market.rs best_deal_among, for_sale and the review",
        "two lists by good a search for a seller, and every tool against what the market asks",
    ),
    (
        "population/shortfall.rs shortfall",
        "every good for its way, and four lists by good, at every decision",
    ),
    (
        "person.rs stores_and_ash_at_time (stores_now)",
        "a number for every good, read some six times: a good itself only where it is held, but for \
         the holders of gas (make.rs keep_to_holders)",
    ),
    (
        "population/ways.rs cap_unpaid_wants",
        "every recipe and every activity, once a question where a tool is wanted",
    ),
    (
        "make.rs available",
        "every good for each input of each recipe weighed, but only for someone in real hunger",
    ),
    (
        "population/trying.rs try_option; population/knowledge.rs discover",
        "every technique: the first at a decision by one who has not tried lately, the second after \
         every piece of work",
    ),
];

fn print_loops() {
    println!(
        "\nWhat walks the whole catalogue in a decision, believed dearest first. This is from \
         reading: NOT MEASURED here."
    );
    for (n, (place, what)) in LOOPS.iter().enumerate() {
        println!("  {:>2}. {place}\n      {what}", n + 1);
    }
}

fn main() -> ExitCode {
    let a = args();
    let begun = Instant::now();
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .expect("content/ is above the crate");
    let plain = civ_content::load(&root)
        .registry
        .expect("the content loads");
    let c = &plain.catalog;
    println!(
        "sleeping rows: the content has {} goods, {} recipes, {} activities and {} techniques; {} \
         of its ways of making are copied in turn",
        c.goods.len(),
        c.recipes.len(),
        c.activities.len(),
        c.techniques.len(),
        templates(c).len()
    );
    println!(
        "two bands of {}, seed {}, a season of {} days, {} rounds, no more than {} minutes",
        a.band, a.seed, a.days, a.rounds, a.minutes
    );
    let mut faults: Vec<String> = Vec::new();
    let mut contents: Vec<ContentRegistry> = Vec::new();
    for arm in &a.arms {
        match with_rows(&plain, arm, a.from) {
            Ok(content) => {
                let x = &content.catalog;
                println!(
                    "  {:>6}: {} more goods, {} recipes, {} activities, {} techniques, after the \
                     content's own",
                    arm.name,
                    x.goods.len() - c.goods.len(),
                    x.recipes.len() - c.recipes.len(),
                    x.activities.len() - c.activities.len(),
                    x.techniques.len() - c.techniques.len(),
                );
                contents.push(content);
            }
            Err(why) => {
                println!("  {}: the rows could not be added: {why}", arm.name);
                return ExitCode::FAILURE;
            }
        }
    }
    let ways: Vec<bool> = [(a.detail, false), (a.household, true)]
        .into_iter()
        .filter(|w| w.0)
        .map(|w| w.1)
        .collect();
    // The longest life yet: another is begun only if as long a one would end in time.
    let mut longest = 0.0f64;
    for by_household in ways {
        let words = if by_household {
            "by household"
        } else {
            "by the minute"
        };
        println!("\nA season {words}");
        let mut lived: Vec<Rounds> = a.arms.iter().map(|_| Vec::new()).collect();
        for round in 0..a.rounds {
            for k in 0..a.arms.len() {
                // Each round begins with another arm, so none is always the first or the last.
                let i = (k + round) % a.arms.len();
                let left = a.minutes * 60.0 - begun.elapsed().as_secs_f64();
                if left < longest {
                    println!(
                        "  {} round {}: NOT FINISHED, no time",
                        a.arms[i].name,
                        round + 1
                    );
                    // Fewer rounds are a poorer timing; an arm never lived is a fault below.
                    if lived[i].is_empty() {
                        lived[i].push(Err("no time was left for it".to_owned()));
                    }
                    continue;
                }
                let clock = Instant::now();
                let life = catch_unwind(AssertUnwindSafe(|| {
                    live(&contents[i], &plain.catalog, &a, by_household)
                }))
                .unwrap_or_else(|_| Err("it panicked, see above".to_owned()));
                let took = clock.elapsed().as_secs_f64();
                longest = longest.max(took);
                println!("  {} round {}: {took:.0} s", a.arms[i].name, round + 1);
                lived[i].push(life);
            }
        }
        print_changes(&lived, &a.arms, &plain.catalog, &mut faults);
        print_times(&lived, &a.arms);
    }
    print_loops();
    println!(
        "\nleft out of every time: making the world, the {FETCH_DAYS} days and more before the \
         season in which the purchase is made, and writing the sections; other threads' work"
    );
    println!("took {:.0} s", begun.elapsed().as_secs_f64());
    if faults.is_empty() {
        println!("sound: whole rows change nothing, and every world lived twice was one world");
        ExitCode::SUCCESS
    } else {
        for f in &faults {
            println!("FAILED: {f}");
        }
        ExitCode::FAILURE
    }
}
