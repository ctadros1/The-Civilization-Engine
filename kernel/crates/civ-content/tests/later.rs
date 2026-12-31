//! What machines cost, and what they save (slice K01): for every tool, engine, machine and vehicle
//! of the core and of what is added to it, the whole hours of work to make one from the ground up,
//! what it is made of, and the years it takes to pay that back for one family and for ten.
//!
//! The table is printed by `cargo test -p civ-content --test later -- --nocapture`; what it shows
//! is in `docs/briefs/what-machines-cost.md`. It is reckoned from the loaded content and, for every
//! recipe, by [`civ_agents::value::way_h`], the sum by which households choose among ways: hands,
//! crews, session work, fuel, wear and the wait for power. Nothing here is tuned to make a machine
//! pay. A slice that adds a tool, an engine or a vehicle adds its line to [`use_of`] and to
//! [`HELD`], and to [`NEVER`] or [`NOT_BY_HOURS`] if the test says so.

use std::fmt::Write as _;
use std::path::Path;
use std::sync::OnceLock;

use civ_agents::make::{crew_of, hands_h};
use civ_agents::params::{
    Catalog, GoodDef, GoodUse, PowerSource, RecipeDef, VehicleMode, interpolate,
};
use civ_agents::value::{Power, WayAt, grown_costs, way_h};
use civ_content::{ContentRegistry, load};
use civ_land::carting::{G, Wheels};
use civ_land::power::fuel_kg;
use civ_land::{Growth, ResourceParams};

// ---- What the content does not say: one figure each ------------------------------------------

/// The skill of whoever works: middling, at which every craft works at its authored hours.
const SKILL: f64 = 0.5;
/// How far wood, ore, stone, clay, coal and fields lie from the hearth, metres one way.
const DISTANCE_M: f64 = 1_000.0;
/// The share of a home's heap that is the ash of its hearth: a kilogram of wood a person a day
/// leaves 5 g (`core:good/firewood`), beside the half kilogram they throw away.
const ASH_IN_HEAP: f64 = 0.01;
/// How rich the places worked are, against the habitat that holds most of each thing at richness 1:
/// what stands there is what the land rule leaves standing when nobody has worked it.
const RICHNESS: f64 = 1.0;
/// People in a family (slice K01's figure).
const FAMILY: f64 = 4.4;
/// Timber a family cuts a year for its house, its fences and its tools' handles, kilograms.
const TIMBER_KG: f64 = 300.0;
/// Meat a family hunts a year, kilograms: a deer.
const MEAT_KG: f64 = 30.0;
/// Hours a home is lit each evening (the kernel's `gas::GAS_EVENING_H`).
const EVENING_H: f64 = 4.0;
/// Kilowatts a home on the wire asks for its light (the kernel's `wires::HOME_LIGHT_KW`).
const HOME_LIGHT_KW: f64 = 0.2;
/// Metres of wire or main laid for each home a station serves.
const LINE_M: f64 = 50.0;
/// Wagons a locomotive pulls.
const WAGONS: f64 = 2.0;
/// The most hours a day anything is worked (the kernel's `engines::ENGINE_HOURS_A_DAY`).
const HOURS_A_DAY: f64 = 12.0;
/// The most years a machine's saving is counted over (the kernel's `engines::MAX_ENGINE_YEARS`).
const MOST_YEARS: f64 = 20.0;
/// The neighbours of a mill.
const TEN: f64 = 10.0;

const DAYS: f64 = 365.0;

// ---- What the table must say ------------------------------------------------------------------

/// Machines whose making ten families never win back, and why.
const NEVER: &[(&str, &str)] = &[
    (
        "core:good/blast_furnace",
        "ten families take some 4 kg of new bar a year; it wants a works that sells bar",
    ),
    (
        "core:good/destructor",
        "all it does is light homes, and the lamp that spares costs a home 48 hours a year",
    ),
    (
        "core:good/dynamo",
        "ten homes' lamps cost them 480 hours a year, just short of its cost; it pays twelve",
    ),
    (
        "core:good/gas_burner",
        "gas saves a home some 42 hours a year, and its main takes 1,250 kg of iron",
    ),
    (
        "core:good/gas_engine",
        "it spares the same lamps as a dynamo turned by a wheel, and wants a gasworks",
    ),
    ("core:good/gas_holder", "as the gas burner"),
    ("core:good/gas_retort", "as the gas burner"),
    (
        "core:good/iron_hoe",
        "it lasts five wooden hoes and costs more hours than five, its scrap counted",
    ),
    (
        "core:good/tilt_hammer",
        "ten families take some 4 kg of new bar a year; it wants a smithy that sells bar",
    ),
    (
        "core:vehicle/locomotive",
        "wagons pushed by hand carry nearly as cheaply: loading them is most of the work",
    ),
    (
        "core:vehicle/road_engine",
        "a handcart has saved most of the walking already, and loading is the rest",
    ),
    (
        "core:vehicle/wagon",
        "a handcart has saved most of the walking already, and rails cost 5,800 hours",
    ),
];

/// Machines whose worth no hours of a family's say, and why.
const NOT_BY_HOURS: &[(&str, &str)] = &[
    (
        "core:good/atmospheric_engine",
        "it bails flooded pits, by the pit's own water; it turns nothing else yet",
    ),
    (
        "core:good/converter",
        "steel, which no hand way makes and no family uses",
    ),
    ("core:good/fat_lamp", "light, where there was none"),
    ("core:good/hoe", "no field is made ready without one"),
    (
        "core:good/kiln",
        "brick, tile, lime and cement, which no hand way makes",
    ),
    ("core:good/lift", "it saves climbing in tall buildings"),
    (
        "core:good/rolling_mill",
        "sections and bars of steel, which no family uses",
    ),
    (
        "core:good/settling_tank",
        "it cleans a sewer's water: health, not hours",
    ),
    (
        "core:good/telegraph_instrument",
        "word sent, which no family's year of farming needs",
    ),
    (
        "later:good/blanket",
        "warmth and dress, which people want and no work needs",
    ),
    ("later:good/garment", "as the blanket"),
    ("later:good/soap", "cleanliness, as the blanket"),
];

/// Goods nobody can come by from the ground up by making, digging, gathering or growing them, and
/// where they do come from.
const NO_WAY: &[(&str, &str)] = &[
    (
        "core:good/ammoniacal_liquor",
        "comes with coal gas; no household reckons a second output",
    ),
    (
        "core:good/cattle",
        "driven in by founders and bred; none is sold or made",
    ),
    (
        "core:good/coal_tar",
        "comes with coal gas; no household reckons a second output",
    ),
    ("core:good/hide", "left by a beast killed"),
    ("core:good/milk", "given by beasts"),
    ("core:good/note", "written by whoever issues it"),
    ("core:good/provisions", "carried in by the founders"),
    ("core:good/refuse", "thrown away by homes"),
    ("core:good/scrap_iron", "left by worn iron tools"),
    (
        "core:good/sheep_and_goats",
        "driven in by founders and bred; none is sold or made",
    ),
    ("core:good/slag", "comes with metal from its ore"),
    ("core:good/sludge", "left in a settling tank"),
    ("core:good/wool", "given by beasts"),
];

// ---- Hours ------------------------------------------------------------------------------------

fn registry() -> &'static ContentRegistry {
    static REG: OnceLock<ContentRegistry> = OnceLock::new();
    REG.get_or_init(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../content");
        let report = load(&root);
        assert!(report.diagnostics.is_empty(), "{:#?}", report.diagnostics);
        report.registry.expect("the content loads")
    })
}

fn good(id: &str) -> usize {
    registry()
        .catalog
        .good_index(id)
        .unwrap_or_else(|| panic!("no good {id}"))
}

fn core(name: &str) -> usize {
    good(&format!("core:good/{name}"))
}

/// A way to a unit of a good: hours of its own work, and what it uses up of other goods, tools by
/// the share worn. `got` for what is gathered, dug or grown, not made.
#[derive(Clone, Debug)]
struct Way {
    got: bool,
    own_h: f64,
    takes: Vec<(usize, f64)>,
    name: String,
}

/// The cheapest hours a unit of every good costs with some set of tools, and the way that gives
/// them.
struct Costs {
    h: Vec<Option<f64>>,
    way: Vec<Option<Way>>,
}

/// The tools a world has: which recipes and works are open to it, and which wear for nothing (one
/// whose own hours are set against what it saves).
struct Kit {
    has: Vec<bool>,
    free: Vec<bool>,
    /// Kilowatts of what turns a powered recipe.
    kw: f64,
}

impl Kit {
    /// Every tool the content holds.
    fn all(c: &Catalog) -> Self {
        Self {
            has: vec![true; c.goods.len()],
            free: vec![false; c.goods.len()],
            kw: c.goods[core("water_wheel")]
                .power
                .expect("a wheel gives power")
                .rated_kw,
        }
    }

    /// Hand tools, hearths and kilns: nothing turned by power or wanting a crew.
    fn hand(c: &Catalog) -> Self {
        let mut kit = Self::all(c);
        for (g, d) in c.goods.iter().enumerate() {
            let works = |r: &RecipeDef| r.kwh_per_unit > 0.0 && r.tools.contains(&g);
            if d.power.is_some()
                || d.tool.as_ref().is_some_and(|t| t.crew > 1)
                || c.recipes.iter().any(works)
            {
                kit.has[g] = false;
            }
        }
        kit
    }

    fn without(mut self, tools: &[usize]) -> Self {
        for &t in tools {
            self.has[t] = false;
        }
        self
    }

    fn with_free(mut self, tools: &[usize]) -> Self {
        for &t in tools {
            self.has[t] = true;
            self.free[t] = true;
        }
        self
    }
}

/// Hours to carry a kilogram home on foot, `carry_kg` a load, from [`DISTANCE_M`].
fn walk_h_kg() -> f64 {
    let p = &registry().people.params;
    2.0 * DISTANCE_M / p.nav.tobler_ms(0.0) / 3_600.0 / p.household.carry_kg
}

fn life_h(d: &GoodDef) -> f64 {
    d.tool.as_ref().map_or(0.0, |t| t.life_h)
}

/// Kilograms, or pieces: a tool, a vessel and a coin are counted, everything else is weighed.
fn weighed(d: &GoodDef) -> bool {
    d.tool.is_none() && d.store.is_none() && !d.money.as_ref().is_some_and(|m| m.coin || m.note)
}

impl Costs {
    /// The tool of `kit` that does tool `t`'s work for the fewest hours an hour of use: itself or
    /// one that serves for it, with the units of it an hour wears.
    fn hand_to(&self, c: &Catalog, kit: &Kit, t: usize) -> Option<(usize, f64)> {
        c.goods
            .iter()
            .enumerate()
            .filter(|&(g, d)| {
                kit.has[g] && (g == t || d.tool.as_ref().is_some_and(|x| x.serves == Some(t)))
            })
            .filter(|&(_, d)| life_h(d) > 0.0)
            .filter_map(|(g, d)| {
                let h = if kit.free[g] { 0.0 } else { self.h[g]? };
                Some((g, 1.0 / life_h(d), h / life_h(d)))
            })
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .map(|(g, wear, _)| (g, wear))
    }

    /// The hours of a way at today's costs, if everything it takes has one.
    fn of(&self, way: &Way) -> Option<f64> {
        way.takes
            .iter()
            .try_fold(way.own_h, |h, &(g, a)| Some(h + a * self.h[g]?))
    }

    /// Takes `way` to good `g` if it is the cheapest yet.
    fn offer(&mut self, g: usize, way: Way) -> bool {
        let Some(h) = self.of(&way) else {
            return false;
        };
        let better = self.h[g].is_none_or(|old| h < old - 1e-9);
        if better {
            self.h[g] = Some(h);
            self.way[g] = Some(way);
        }
        better
    }

    /// `tools` worn `hours`, as goods taken; `None` where `kit` lacks one.
    fn wear(
        &self,
        c: &Catalog,
        kit: &Kit,
        tools: &[usize],
        hours: f64,
    ) -> Option<Vec<(usize, f64)>> {
        let mut out = Vec::new();
        for &t in tools {
            let (g, wear) = self.hand_to(c, kit, t)?;
            if !kit.free[g] {
                out.push((g, wear * hours));
            }
        }
        Some(out)
    }

    /// Recipe `r` as a way to its first output, a full batch at a time. Its hours are
    /// [`way_h`]'s; what it takes is written out beside them, and the two must agree.
    fn recipe(&self, c: &Catalog, kit: &Kit, r: &RecipeDef) -> Option<(usize, Way)> {
        let &(out, per) = r.outputs.first()?;
        let craft = r.skill.map(|s| &c.skills[s]);
        let speed = craft.map_or(1.0, |s| interpolate(&s.speed, SKILL));
        let quality = match craft {
            Some(s) if c.goods[out].tool.is_some() => interpolate(&s.quality, SKILL),
            _ => 1.0,
        };
        let units = if r.max_units > 0.0 {
            r.max_units
        } else {
            100.0
        };
        let crew = r
            .tools
            .iter()
            .filter_map(|&t| c.goods[t].tool.as_ref().map(|x| f64::from(x.crew)))
            .fold(1.0, f64::max);
        let at = WayAt {
            units,
            per: per * quality,
            speed,
            crew,
            power: Power {
                kw: kit.kw,
                ..Power::default()
            },
        };
        let own_h = way_h(&c.goods, r, at, &|_| Some(0.0))?;
        let mut takes = self.wear(c, kit, &r.tools, own_h / crew)?;
        let made = per * quality;
        takes.extend(r.inputs.iter().map(|&(g, a)| (g, a / made)));
        let sessions = r.session_inputs.iter();
        takes.extend(sessions.map(|&(g, a)| (g, a / (units * made))));
        let way = Way {
            got: false,
            own_h,
            takes,
            name: r.id.clone(),
        };
        let h = self.of(&way)?;
        let kernel = way_h(&c.goods, r, at, &|g| {
            if c.goods[g].tool.is_some() {
                let (s, wear) = self.hand_to(c, kit, g)?;
                let h = if kit.free[s] { 0.0 } else { self.h[s]? };
                Some(h * wear * life_h(&c.goods[g]))
            } else {
                self.h[g]
            }
        })?;
        assert!(
            (h - kernel).abs() < 1e-6 * kernel.max(1.0),
            "{}: {h} here, {kernel} as households reckon it",
            r.id
        );
        Some((out, way))
    }

    /// The least hours of every good with `kit`: gathered and dug where its land rule puts it,
    /// [`DISTANCE_M`] off, grown, or made, round after round until nothing gets cheaper.
    fn with(c: &Catalog, kit: &Kit) -> Self {
        let land = &registry().land.params;
        let sort_kg_h = registry().people.params.midden.sort_kg_h;
        let n = c.goods.len();
        let mut costs = Self {
            h: vec![None; n],
            way: vec![None; n],
        };
        let got = |own_h: f64, takes: Vec<(usize, f64)>, name: &str| Way {
            got: true,
            own_h,
            takes,
            name: name.to_owned(),
        };
        for (g, h) in grown_costs(&c.crops, n, 1.0, 0, &|_| 0.0)
            .iter()
            .enumerate()
        {
            if let Some(h) = h {
                costs.offer(g, got(*h, Vec::new(), "grown"));
            }
        }
        for round in 0.. {
            assert!(round < 1_000, "the hours never settle");
            let mut changed = false;
            for a in &c.activities {
                // Gleanings are what a reaper left: no way to a year's grain.
                if let Some(r) = a.resource.map(|r| &land.resources[r])
                    && r.id != "gleanings"
                {
                    let h = 1.0 / (typical_kg_h(r) * a.rate);
                    if let Some(worn) = costs.wear(c, kit, &a.tools, h) {
                        changed |= costs.offer(r.good, got(h + walk_h_kg(), worn, &a.id));
                    }
                }
                if let Some(g) = a.digs {
                    let h = dug_h_kg(g).unwrap_or_else(|| panic!("nowhere to {}", a.id)) / a.rate;
                    if let Some(worn) = costs.wear(c, kit, &a.tools, h) {
                        changed |= costs.offer(g, got(h + walk_h_kg(), worn, &a.id));
                    }
                }
                // Sorted out of the heap beside the home: no walk. What else is picked over is what
                // is left of a worn tool.
                if a.picks == Some(core("ash")) {
                    let h = 1.0 / (sort_kg_h * ASH_IN_HEAP);
                    changed |= costs.offer(core("ash"), got(h, Vec::new(), &a.id));
                }
            }
            for r in &c.recipes {
                if let Some((g, way)) = costs.recipe(c, kit, r) {
                    changed |= costs.offer(g, way);
                }
            }
            if !changed {
                break;
            }
        }
        costs
    }

    fn h(&self, g: usize) -> f64 {
        self.h[g].unwrap_or_else(|| panic!("no way to {}", registry().catalog.goods[g].id))
    }

    /// Everything `amount` of good `g` takes out of the ground, the woods and the fields, and the
    /// hours of work in making alone.
    fn ground_up(&self, g: usize, amount: f64) -> Ground {
        let mut sum = Ground {
            kg: vec![0.0; self.h.len()],
            make_h: 0.0,
            get_h: 0.0,
        };
        self.add(g, amount, &mut sum, 0);
        sum
    }

    fn add(&self, g: usize, amount: f64, sum: &mut Ground, depth: u32) {
        // Worn tools make tools to make them: past this the shares left are nothing.
        if amount < 1e-9 || depth > 60 {
            return;
        }
        let way = self.way[g].as_ref().expect("a way to it");
        if way.got {
            sum.kg[g] += amount;
            sum.get_h += amount * way.own_h;
        } else {
            sum.make_h += amount * way.own_h;
        }
        for &(x, a) in &way.takes {
            self.add(x, amount * a, sum, depth + 1);
        }
    }
}

/// What a thing takes from the ground up.
struct Ground {
    /// Kilograms gathered, dug or grown of each good.
    kg: Vec<f64>,
    make_h: f64,
    get_h: f64,
}

/// Hours of digging a kilogram of good `g` fit for use, at a body in the middle of its rule's
/// ranges, the best of its rules. The water a pit takes in is not counted.
fn dug_h_kg(g: usize) -> Option<f64> {
    let reg = registry();
    let earth = reg.people.params.digging.h_per_m3;
    let mid = |(a, b): (f64, f64)| (a + b) / 2.0;
    let rules = reg.land.params.deposits.iter().filter(|r| r.good == g);
    rules
        .map(|r| {
            let body = if r.dig_h_per_m3 > 0.0 {
                r.dig_h_per_m3
            } else {
                earth
            };
            let thick = mid(r.thickness_m);
            (mid(r.top_m) * earth + thick * body) / (r.density_kg_m3 * mid(r.quality) * thick)
        })
        .reduce(f64::min)
}

// ---- A family's year --------------------------------------------------------------------------

/// What one family needs in a year, by the content's own rates.
struct Year {
    kcal: f64,
    flour_kg: f64,
    /// Hours of hoeing its fields ready and of reaping them with a sickle.
    hoe_h: f64,
    reap_h: f64,
    axe_h: f64,
    /// New bar its iron hoes, sickles and axes take, if it uses them, their scrap welded up again.
    iron_kg: f64,
    /// Kilograms carried home: firewood, timber, grain and straw.
    haul_kg: f64,
    /// Hours it burns a lamp: what the fat of its game gives, and no more than its evenings.
    light_h: f64,
}

impl Year {
    /// A family that eats bread and nothing else: the most milling it could have.
    fn new() -> Self {
        let reg = registry();
        let (c, p) = (&reg.catalog, &reg.people.params);
        let kcal = FAMILY * p.household.daily_kcal_per_person * DAYS;
        let bake = recipe("bake_bread");
        let flour_kg = kcal / c.goods[core("bread")].kcal_per_kg / bake.outputs[0].1;
        let grain_kg = flour_kg / recipe("grind_grain").outputs[0].1;
        let crop = &c.crops[0];
        let ha = grain_kg / (crop.yield_kg_per_ha - crop.seed_kg_per_ha);
        let (hoe_h, reap_h) = (ha * crop.prepare_h_per_ha, ha * crop.reap_h_per_ha);
        let poles = land_rate("poles");
        let axe_h = TIMBER_KG / poles;
        let bar = |of: &str, hours: f64| {
            let iron = core(&format!("iron_{of}"));
            let made = recipe(&format!("forge_iron_{of}"));
            let kg = made.inputs.iter().find(|i| i.0 == core("iron"));
            let tool = c.goods[iron].tool.as_ref().expect("a tool");
            let weld = recipe("forge_scrap");
            let again = tool.scrap.map_or(0.0, |s| s.1) * weld.outputs[0].1 / weld.inputs[0].1;
            (kg.expect("an iron tool takes iron").1 - again) * hours / tool.life_h
        };
        let months = p.household.fuel_kg_per_person_day;
        let lamp = c.goods[core("fat_lamp")].light.as_ref().expect("a light");
        let lamp_h = MEAT_KG / recipe("render_tallow").inputs[0].1 / lamp.kg_per_hour;
        let wood = FAMILY * DAYS * months.iter().sum::<f64>() / 12.0;
        Self {
            kcal,
            flour_kg,
            hoe_h,
            reap_h,
            axe_h,
            iron_kg: bar("hoe", hoe_h) + bar("sickle", reap_h) + bar("axe", axe_h),
            haul_kg: wood + TIMBER_KG + grain_kg * 2.0,
            light_h: lamp_h.min(EVENING_H * DAYS),
        }
    }
}

fn recipe(name: &str) -> &'static RecipeDef {
    let id = format!("core:recipe/{name}");
    let all = &registry().catalog.recipes;
    all.iter()
        .find(|r| r.id == id)
        .unwrap_or_else(|| panic!("no recipe {id}"))
}

/// What an hour gives at a land resource nobody has worked, kilograms.
fn land_rate(resource: &str) -> f64 {
    let all = &registry().land.params.resources;
    typical_kg_h(all.iter().find(|r| r.id == resource).expect("a resource"))
}

/// Kilograms an hour of `r` where most of it stands, over an even year: the kernel's
/// `Land::typical_rate_at`, by the habitat richest in it.
fn typical_kg_h(r: &ResourceParams) -> f64 {
    let (by_habitat, a_year) = match &r.growth {
        Growth::Plant {
            production_per_ha_yr,
            loss_per_day,
            ..
        } => (production_per_ha_yr, loss_per_day * DAYS),
        Growth::Deposit { stock_per_ha } => (stock_per_ha, 1.0),
        Growth::Animal {
            capacity_per_ha, ..
        } => (capacity_per_ha, 1.0),
    };
    let stands = by_habitat.iter().copied().fold(0.0, f64::max) / a_year * RICHNESS;
    r.max_rate_per_hour * r.unit_kg * stands / (stands + r.half_rate_stock_per_ha)
}

/// Hours a food calorie made ready to eat costs: bread, or groats boiled.
fn ready_h_kcal(costs: &Costs) -> f64 {
    let c = &registry().catalog;
    let (bread, groats) = (core("bread"), core("groats"));
    let boiled = |g: usize| {
        let wood = c.goods[g].cook_wood_kg * costs.h(core("firewood"));
        costs.h[g].map(|h| (h + wood) / c.goods[g].kcal_per_kg)
    };
    let ways = [bread, groats].into_iter().filter_map(boiled);
    ways.reduce(f64::min).expect("some way to eat")
}

// ---- What each machine is for ------------------------------------------------------------------

/// What a machine does in a family's year, against the way it is done by hand without it.
enum Use {
    /// It makes grain ready to eat: `takes` turns or carries it, `before` are the tools the hand
    /// way does without.
    Food {
        takes: &'static [&'static str],
        before: &'static [&'static str],
        /// The recipe whose work wears it.
        by: &'static str,
    },
    /// It works the bar a family's iron tools wear away.
    Iron {
        takes: &'static [&'static str],
        by: &'static str,
    },
    /// It does another tool's work and lasts longer: hours of that work a year.
    Lasts { hours: fn(&Year) -> f64 },
    /// It reaps faster than hands.
    Reap,
    /// It fells poles faster than hands cut rods.
    Fell,
    /// It hunts better.
    Hunt,
    /// It lights a home for the hours a lamp of tallow did, better fed. Light the home never had is
    /// no saving of hours.
    Light {
        /// What stands with it, one of each.
        takes: &'static [&'static str],
        fed: Fed,
    },
    /// It carries a family's loads home, in place of the cheapest of `before` or of walking.
    Haul { before: &'static [&'static str] },
    /// No hours of a family's year say its worth.
    Untold,
}

/// What a home's light is fed by.
#[derive(Clone, Copy)]
enum Fed {
    /// Current from a dynamo a wheel turns.
    Wheel,
    /// Current from a dynamo turned by an engine of this good.
    Engine(&'static str),
    /// Gas by a main.
    Gas,
}

/// What good or vehicle `id` is for. A machine with no line here fails the table.
fn use_of(id: &str) -> Option<Use> {
    const GASWORKS: &[&str] = &["gas_retort", "gas_holder"];
    Some(match id {
        "core:good/quern" => Use::Food {
            takes: &[],
            before: &["quern", "rotary_quern"],
            by: "grind_grain",
        },
        "core:good/rotary_quern" => Use::Food {
            takes: &[],
            before: &["rotary_quern"],
            by: "grind_grain_rotary",
        },
        "core:good/oven" => Use::Food {
            takes: &[],
            before: &["oven"],
            by: "bake_bread_oven",
        },
        "core:good/water_wheel" => Use::Food {
            takes: &[],
            before: &[],
            by: "grind_grain_water",
        },
        "core:good/tilt_hammer" => Use::Iron {
            takes: &["water_wheel"],
            by: "forge_bar_by_hammer",
        },
        "core:good/blast_furnace" => Use::Iron {
            takes: &["water_wheel", "tilt_hammer"],
            by: "smelt_pig_iron",
        },
        "core:good/axe" => Use::Fell,
        "core:good/copper_axe" | "core:good/iron_axe" => Use::Lasts { hours: |y| y.axe_h },
        "core:good/iron_hoe" => Use::Lasts { hours: |y| y.hoe_h },
        "core:good/iron_sickle" => Use::Lasts {
            hours: |y| y.reap_h,
        },
        "core:good/sickle" => Use::Reap,
        "core:good/spear" => Use::Hunt,
        "core:good/dynamo" => Use::Light {
            takes: &["water_wheel"],
            fed: Fed::Wheel,
        },
        "core:good/gas_engine" => Use::Light {
            takes: &["dynamo", "gas_retort", "gas_holder"],
            fed: Fed::Engine("gas_engine"),
        },
        "core:good/destructor" => Use::Light {
            takes: &["dynamo"],
            fed: Fed::Engine("destructor"),
        },
        "core:good/gas_retort" => Use::Light {
            takes: &["gas_holder"],
            fed: Fed::Gas,
        },
        "core:good/gas_holder" => Use::Light {
            takes: &["gas_retort"],
            fed: Fed::Gas,
        },
        "core:good/gas_burner" => Use::Light {
            takes: GASWORKS,
            fed: Fed::Gas,
        },
        "core:vehicle/handcart" => Use::Haul { before: &[] },
        "core:vehicle/dugout" | "core:vehicle/wagon" => Use::Haul {
            before: &["core:vehicle/handcart"],
        },
        "core:vehicle/locomotive" | "core:vehicle/road_engine" => Use::Haul {
            before: &["core:vehicle/handcart", "core:vehicle/wagon"],
        },
        "core:good/hoe"
        | "core:good/kiln"
        | "core:good/fat_lamp"
        | "core:good/converter"
        | "core:good/rolling_mill"
        | "core:good/settling_tank"
        | "core:good/telegraph_instrument"
        | "core:good/lift"
        | "core:good/atmospheric_engine"
        | "later:good/blanket"
        | "later:good/garment"
        | "later:good/soap" => Use::Untold,
        _ => return None,
    })
}

/// What a machine costs a number of families, with all it needs to work, and what it saves them.
#[derive(Clone, Copy, Debug)]
struct Worth {
    cost_h: f64,
    saves_h: f64,
    /// Years it lasts them, at most [`MOST_YEARS`].
    lasts: f64,
}

impl Worth {
    fn years(self) -> Option<f64> {
        (self.saves_h > 0.0).then(|| self.cost_h / self.saves_h)
    }

    fn pays(self) -> bool {
        self.years().is_some_and(|y| y <= self.lasts)
    }
}

/// What a family's year costs by hand and what each machine costs at `costs`.
struct Table {
    /// Every way open, a works' share of its machines counted by their wear.
    best: Costs,
    /// Hand tools, hearths and kilns alone.
    hand: Costs,
    year: Year,
}

/// Something the table has a row for: a tool or a vehicle.
#[derive(Clone, Copy)]
enum Thing {
    Tool(usize),
    Vehicle(usize),
}

impl Thing {
    fn id(self) -> &'static str {
        let c = &registry().catalog;
        match self {
            Self::Tool(g) => &c.goods[g].id,
            Self::Vehicle(v) => &c.vehicles[v].id,
        }
    }
}

/// Every tool, engine, machine and vehicle of every pack.
fn things() -> Vec<Thing> {
    let c = &registry().catalog;
    let tools = c.goods.iter().enumerate().filter(|(_, d)| d.tool.is_some());
    tools
        .map(|(g, _)| Thing::Tool(g))
        .chain((0..c.vehicles.len()).map(Thing::Vehicle))
        .collect()
}

impl Table {
    fn new() -> Self {
        let c = &registry().catalog;
        Self {
            best: Costs::with(c, &Kit::all(c)),
            hand: Costs::with(c, &Kit::hand(c)),
            year: Year::new(),
        }
    }

    /// Hours to make one, at `costs`.
    fn made_h(c: &Catalog, costs: &Costs, x: Thing) -> f64 {
        match x {
            Thing::Tool(g) => costs.h(g),
            Thing::Vehicle(v) => {
                let (labour, takes) = vehicle_way(c, v);
                takes
                    .iter()
                    .fold(labour, |h, &(g, a)| h + a * costs.h_or_serving(c, g))
            }
        }
    }

    /// What `x` costs and saves `families` a year, each made at `costs`; `None` where no hours say
    /// what it is worth.
    fn worth(&self, costs: &Costs, x: Thing, families: f64) -> Option<Worth> {
        let c = &registry().catalog;
        let y = &self.year;
        let h = |name: &str| costs.h(core(name));
        let all = |names: &[&str]| names.iter().map(|n| core(n)).collect::<Vec<_>>();
        let own = Self::made_h(c, costs, x);
        let life = match x {
            Thing::Tool(g) => life_h(&c.goods[g]),
            Thing::Vehicle(_) => f64::INFINITY,
        };
        // As many as it takes to do `use_h` hours of work a year, and the years they last at it.
        let many = |use_h: f64| (use_h / (HOURS_A_DAY * DAYS)).ceil().max(1.0);
        let of_tools = |use_h: f64, beside: f64, saves_h: f64| {
            let n = many(use_h);
            Worth {
                cost_h: n * (own + beside),
                saves_h,
                lasts: (life * n / use_h.max(1e-9)).min(MOST_YEARS),
            }
        };
        let beside = |names: &[&str]| names.iter().map(|n| h(n)).sum::<f64>();
        // Hours one unit of a recipe keeps its tools at work, power waited for.
        let works_h = |by: &str| {
            let r = recipe(by);
            let kit = Kit::all(c);
            let turning = r.kwh_per_unit / kit.kw;
            let session = if r.max_units > 0.0 {
                r.session_h / r.max_units
            } else {
                0.0
            };
            r.unit_h.max(turning) + session
        };
        Some(match use_of(x.id())? {
            Use::Food { takes, before, by } => {
                let Thing::Tool(g) = x else { return None };
                let mut with = all(takes);
                with.push(g);
                let hand = || Kit::hand(c).without(&all(before));
                let old = ready_h_kcal(&Costs::with(c, &hand()));
                let new = ready_h_kcal(&Costs::with(c, &hand().with_free(&with)));
                let use_h = families * y.flour_kg * works_h(by);
                of_tools(use_h, beside(takes), families * y.kcal * (old - new))
            }
            Use::Iron { takes, by } => {
                let Thing::Tool(g) = x else { return None };
                let mut with = all(takes);
                with.push(g);
                let new = Costs::with(c, &Kit::hand(c).with_free(&with));
                let kg = families * y.iron_kg;
                let saves = kg * (self.hand.h(core("iron")) - new.h(core("iron")));
                of_tools(kg * works_h(by), beside(takes), saves)
            }
            Use::Lasts { hours } => {
                let Thing::Tool(g) = x else { return None };
                let old = c.goods[g].tool.as_ref()?.serves?;
                let use_h = families * hours(y);
                let saves = use_h * self.hand.h(old) / life_h(&c.goods[old]);
                let mut w = of_tools(use_h, 0.0, saves);
                // What wears away leaves scrap (the kernel's `make::wear`), worth what it saves of
                // new bar.
                if let Some((_, kg)) = c.goods[g].tool.as_ref()?.scrap {
                    w.cost_h -= w.lasts * use_h / life * kg * costs.scrap_h_kg(c);
                }
                w
            }
            Use::Reap => {
                let by_hand = c.activities.iter().find(|a| a.id.ends_with("reap_by_hand"));
                let use_h = families * y.reap_h;
                of_tools(use_h, 0.0, use_h * (1.0 / by_hand?.rate - 1.0))
            }
            Use::Fell => {
                let rods = c.activities.iter().find(|a| a.id.ends_with("cut_rods"));
                let use_h = families * y.axe_h;
                of_tools(use_h, 0.0, use_h * (1.0 / rods?.rate - 1.0))
            }
            Use::Hunt => {
                let spear = c.activities.iter().find(|a| a.id.ends_with("with_spear"));
                let bare_h = families * MEAT_KG / land_rate("game");
                let use_h = bare_h / spear?.rate;
                of_tools(use_h, 0.0, bare_h - use_h)
            }
            Use::Light { takes, fed } => {
                let lamp = c.goods[core("fat_lamp")].light.as_ref()?;
                let tallow = self.hand.h(lamp.fuel?) * lamp.kg_per_hour;
                let wear = self.hand.h(core("fat_lamp")) / life_h(&c.goods[core("fat_lamp")]);
                let lamp_h = y.light_h * (tallow + wear);
                let (home_h, fuel_h, fuel_for) = self.fed(costs, fed);
                // The homes lit: no more than the families' own refuse feeds, if refuse feeds them.
                let lit = families * fuel_for;
                let homes_on = lit.ceil();
                // A burner is one a home; every other machine is one for them all.
                let burner = matches!(x, Thing::Tool(g) if c.goods[g].light.is_some());
                let (one, homes) = if burner {
                    (0.0, own + line_h(costs, fed) + (homes_on - 1.0) * home_h)
                } else {
                    (own, homes_on * home_h)
                };
                // As many stations as their drives have the power for.
                let kw = |g: usize| c.goods[g].power.map_or(0.0, |p| p.rated_kw);
                let shaft = match fed {
                    Fed::Wheel => kw(core("water_wheel")),
                    Fed::Engine(name) => kw(core(name)),
                    Fed::Gas => f64::INFINITY,
                };
                let dynamo = c.goods[core("dynamo")].power.as_ref()?;
                let kw = shaft.min(dynamo.rated_kw) * dynamo.efficiency;
                let stations = match fed {
                    Fed::Gas => 1.0,
                    _ => (lit * HOME_LIGHT_KW / kw - 1e-9).ceil(),
                };
                Worth {
                    cost_h: stations * (one + beside(takes)) + homes,
                    saves_h: lit * (lamp_h - y.light_h * fuel_h),
                    lasts: (life / y.light_h).min(MOST_YEARS),
                }
            }
            Use::Haul { before } => {
                let Thing::Vehicle(v) = x else { return None };
                let kg = families * y.haul_kg;
                let (cost_h, each_h) = Self::carrying(costs, v, kg);
                // The cheapest way without it, what that way's own carts and rails cost spread
                // over the years they last.
                let old = before.iter().map(|id| {
                    let o = c.vehicle_index(id).expect("a vehicle");
                    let (cost_h, each_h) = Self::carrying(costs, o, kg);
                    kg * each_h + cost_h / c.vehicles[o].life_years.min(MOST_YEARS)
                });
                Worth {
                    cost_h,
                    saves_h: old.fold(kg * walk_h_kg(), f64::min) - kg * each_h,
                    lasts: c.vehicles[v].life_years.min(MOST_YEARS),
                }
            }
            Use::Untold => return None,
        })
    }

    /// What it costs to carry `kg` a year by vehicle `v`, with its rails and wagons, and the hours
    /// a kilogram then takes.
    fn carrying(costs: &Costs, v: usize, kg: f64) -> (f64, f64) {
        let reg = registry();
        let (c, d) = (&reg.catalog, &reg.catalog.vehicles[v]);
        let each_h = haul_h_kg(costs, v);
        let many = (kg * each_h / (HOURS_A_DAY * DAYS)).ceil().max(1.0);
        let mut cost_h = many * Self::made_h(c, costs, Thing::Vehicle(v));
        if d.gauge_m > 0.0 {
            let track = reg.land.params.track.as_ref().expect("a track's rule");
            cost_h += DISTANCE_M * (track.lay_h_m + track.good_kg_m * costs.h(track.good));
            if d.engine.is_some() {
                let wagon = c.vehicle_index("core:vehicle/wagon").expect("a wagon");
                cost_h += many * WAGONS * Self::made_h(c, costs, Thing::Vehicle(wagon));
            }
        }
        (cost_h, each_h)
    }

    /// What each home served costs to join, the hours an hour of its light takes in fuel, and how
    /// many homes the fuel of one family lights, where it is what that family throws away.
    fn fed(&self, costs: &Costs, fed: Fed) -> (f64, f64, f64) {
        let c = &registry().catalog;
        let gas_h = || {
            let retort = [core("gas_retort")];
            let kit = Kit::hand(c).with_free(&retort);
            Costs::with(c, &kit).h(core("coal_gas"))
        };
        let line = line_h(costs, fed);
        match fed {
            Fed::Wheel => (line, 0.0, 1.0),
            Fed::Engine(name) => {
                let dynamo = c.goods[core("dynamo")].power.expect("a dynamo's power");
                let p = c.goods[core(name)].power.expect("an engine's power");
                let fuel = p.fuel.expect("a named fuel");
                let mj = c.goods[fuel].fuel.expect("it burns").mj_per_kg;
                let kg = fuel_kg(HOME_LIGHT_KW / dynamo.efficiency, mj, p.efficiency);
                if fuel == core("refuse") {
                    // It costs nothing, but there is only so much of it.
                    (line, 0.0, (refuse_kg() / (kg * self.year.light_h)).min(1.0))
                } else if fuel == core("coal_gas") {
                    (line, kg * gas_h(), 1.0)
                } else {
                    (line, kg * costs.h(fuel), 1.0)
                }
            }
            Fed::Gas => {
                let burner = core("gas_burner");
                let light = c.goods[burner].light.as_ref().expect("a burner's light");
                (line + costs.h(burner), light.kg_per_hour * gas_h(), 1.0)
            }
        }
    }
}

/// What a family throws away a year, kilograms, all of it burnt fresh: a heap left lying loses half
/// of itself in a year.
fn refuse_kg() -> f64 {
    registry().people.params.midden.kg_per_person_day * FAMILY * DAYS
}

/// Hours of the wire or main to one home.
fn line_h(costs: &Costs, fed: Fed) -> f64 {
    let land = &registry().land.params;
    let (lay, kg, g) = match fed {
        Fed::Gas => {
            let m = land.gas_main.as_ref().expect("a gas main's rule");
            (m.lay_h_m, m.good_kg_m, m.good)
        }
        Fed::Wheel | Fed::Engine(_) => {
            let w = land.wire.as_ref().expect("a wire's rule");
            (w.lay_h_m, w.good_kg_m, w.good)
        }
    };
    LINE_M * (lay + kg * costs.h(g))
}

/// The work of making a vehicle, and what it takes, its tool's wear included.
fn vehicle_way(c: &Catalog, v: usize) -> (f64, Vec<(usize, f64)>) {
    let d = &c.vehicles[v];
    let mut takes = vec![(d.good, d.material_kg)];
    takes.extend(d.tool.map(|t| (t, d.labour_h / life_h(&c.goods[t]))));
    (d.labour_h, takes)
}

impl Costs {
    /// Hours a kilogram of scrap iron is worth: those of the bar it welds into, less the welding.
    fn scrap_h_kg(&self, c: &Catalog) -> f64 {
        let r = recipe("forge_scrap");
        let ((iron, gives), (scrap, takes)) = (r.outputs[0], r.inputs[0]);
        assert_eq!((iron, scrap), (core("iron"), core("scrap_iron")));
        let at = WayAt {
            units: r.max_units,
            per: gives,
            speed: interpolate(&c.skills[r.skill.expect("a smith's")].speed, SKILL),
            crew: 1.0,
            power: Power::default(),
        };
        let weld = way_h(&c.goods, r, at, &|g| {
            if g == scrap { Some(0.0) } else { self.h[g] }
        });
        let saved = self.h(iron) - weld.expect("a way to weld");
        (saved * gives / takes).max(0.0)
    }

    /// A good's hours; a tool's, those of the tool that does its work for least.
    fn h_or_serving(&self, c: &Catalog, g: usize) -> f64 {
        if c.goods[g].tool.is_none() {
            return self.h(g);
        }
        let mut kit = Kit::all(c);
        for (has, h) in kit.has.iter_mut().zip(&self.h) {
            *has = h.is_some();
        }
        let (s, wear) = self.hand_to(c, &kit, g).expect("a tool for it");
        self.h(s) * wear * life_h(&c.goods[g])
    }
}

/// Hours a kilogram takes home by vehicle `v` from [`DISTANCE_M`], one person going out empty and
/// back loaded over level way, rails or water, loading and unloading, with its engine's fuel.
fn haul_h_kg(costs: &Costs, v: usize) -> f64 {
    let reg = registry();
    let (c, nav) = (&reg.catalog, &reg.people.params.nav);
    let d = &c.vehicles[v];
    let walk = nav.tobler_ms(0.0);
    let boat = d.paddle_m_s > 0.0;
    let rail = d.gauge_m > 0.0;
    // An engine on rails carries only its own coal: its wagons carry the load.
    let wagon = c.vehicles.iter().find(|x| x.id == "core:vehicle/wagon");
    let (payload, tare) = match wagon.filter(|_| rail && d.engine.is_some()) {
        Some(w) => (
            WAGONS * w.payload_kg,
            WAGONS * w.tare_kg + d.tare_kg + d.payload_kg,
        ),
        None => (d.payload_kg, d.tare_kg),
    };
    let resistance = if rail {
        d.rail_resistance
    } else {
        d.way_resistance
    };
    let top = d.engine.as_ref().map_or(walk, |e| e.top_speed_m_s);
    let speed = |mass_kg: f64| {
        if boat {
            return d.paddle_m_s;
        }
        let wheels = Wheels {
            mass_kg,
            width_m: d.width_m,
            way_c: resistance,
            trail_c: resistance,
            pull_n: d.pull_n,
            power_w: d.power_w,
            walk_m_s: top,
            brake_grade: d.brake_grade,
        };
        wheels
            .speed(resistance, 0.0)
            .expect("it moves on the level")
    };
    let moving = DISTANCE_M / speed(tare + payload) + DISTANCE_M / speed(tare);
    let waiting = 2.0 * payload / d.handling_kg_min + 2.0 * d.board_min;
    let fuel_h = d.engine.as_ref().map_or(0.0, |e| {
        let mj = c.goods[e.fuel].fuel.expect("it burns").mj_per_kg;
        let kwh = (2.0 * tare + payload) * G * resistance * DISTANCE_M / 3.6e6;
        fuel_kg(kwh, mj, e.efficiency) * costs.h(e.fuel)
    });
    (moving / 3_600.0 + waiting / 60.0 + fuel_h) / payload
}

// ---- Physics and mass ------------------------------------------------------------------------

/// Kilograms of iron, steel and copper an engine takes for each kilowatt: the core's own engines
/// lie between the atmospheric engine's 113 and the locomotive's 693. One far outside is a slip
/// of the pen, or a later age's engine, for which this range is widened openly with its source.
const ENGINE_METAL_KG_KW: (f64, f64) = (100.0, 700.0);
/// The same for a machine that only turns work into current: the core's dynamo is 32.
const DYNAMO_METAL_KG_KW: (f64, f64) = (15.0, 60.0);
/// The most of a solid fuel's heat an engine of steam turns into work (research 07-06 §2.3: 2-5 %
/// for improved condensing steam).
const STEAM_MOST: f64 = 0.05;
/// The most any engine here turns into work: twice the core gas engine's 12 %.
const ENGINE_MOST: f64 = 0.25;
/// The most metal a kilogram of ore can hold: haematite's 70 % iron, cuprite's 89 % copper.
const ORE_HOLDS: [(&str, &str, f64); 2] =
    [("iron", "iron_ore", 0.70), ("copper", "copper_ore", 0.89)];

/// Recipes that give out more than they weigh in, and where the rest comes from.
const TAKES_UP: &[(&str, &str)] = &[
    ("core:recipe/bake_bread", "the water in the dough"),
    ("core:recipe/bake_bread_oven", "the water in the dough"),
    (
        "core:recipe/make_vaccine_matter",
        "kept going from arm to arm",
    ),
];
/// The least and the most of what goes into a vehicle that is still in it when it is made, by what
/// it is made of: the rest is hewn, sawn and bored away, or goes as scale, borings and trimmings.
/// Authoring priors, as no report read gives either; each vehicle's file states its own waste, and
/// one made of anything else states its share here.
const STAYS_IN: &[(&str, (f64, f64))] = &[
    ("core:good/timber", (0.60, 0.90)),
    ("core:good/iron", (0.90, 0.98)),
];
/// The most an engine's wheels hold before they slip, as a share of its weight (the priors of
/// `docs/briefs/m10-rail-gas.md` §1.2).
const WHEELS_HOLD: f64 = 0.2;

/// Every recipe that gives out more than it takes in: in all, of what is not fuel, or of heat.
fn mass_problems(c: &Catalog) -> Vec<String> {
    let mut out = Vec::new();
    for r in &c.recipes {
        let batch = if r.max_units > 0.0 { r.max_units } else { 1.0 };
        let session = r.session_inputs.iter().map(|&(g, a)| (g, a / batch));
        let taken: Vec<_> = r.inputs.iter().copied().chain(session).collect();
        let sum = |of: &[(usize, f64)], per: &dyn Fn(&GoodDef) -> f64| -> f64 {
            of.iter().map(|&(g, a)| a * per(&c.goods[g])).sum()
        };
        let kg = |d: &GoodDef| f64::from(u8::from(weighed(d)));
        let mj = |d: &GoodDef| d.fuel.as_ref().map_or(0.0, |f| f.mj_per_kg);
        // Fuel goes up the chimney, unless fuel is what is made of it.
        let of_fuel = sum(&r.outputs, &mj) > 0.0;
        let body = |d: &GoodDef| {
            if d.fuel.is_some() && !of_fuel {
                0.0
            } else {
                kg(d)
            }
        };
        let (gives, takes) = (sum(&r.outputs, &kg), sum(&taken, &body));
        if gives > takes + 1e-9 {
            out.push(format!("{} gives {gives} kg of {takes} kg", r.id));
        }
        let (gives, takes) = (sum(&r.outputs, &mj), sum(&taken, &mj));
        if gives > takes + 1e-9 {
            out.push(format!("{} gives {gives} MJ of {takes} MJ", r.id));
        }
        // A tool leaves no more scrap than the metal that went into it.
        for &(g, a) in &r.outputs {
            if let Some((_, kg)) = c.goods[g].tool.as_ref().and_then(|t| t.scrap)
                && kg * a > metal(c, &r.inputs) + 1e-9
            {
                out.push(format!("{} leaves more scrap than it took", c.goods[g].id));
            }
        }
    }
    out
}

/// Every vehicle whose weight does not agree with what goes into it, and every engine that pulls
/// more than its own weight lets its wheels hold. A boat names no weight: the loader refuses it one.
fn weight_problems(c: &Catalog) -> Vec<String> {
    let mut out = Vec::new();
    for v in c.vehicles.iter().filter(|v| v.mode != VehicleMode::Boat) {
        let of = &c.goods[v.good].id;
        let stays = v.tare_kg / v.material_kg;
        match STAYS_IN.iter().find(|x| x.0 == of.as_str()) {
            Some((_, (least, most))) if (*least..=*most).contains(&stays) => {}
            Some(_) => out.push(format!(
                "{} weighs {} kg of {} kg of {of}",
                v.id, v.tare_kg, v.material_kg
            )),
            None => out.push(format!("{}: no share is held for {of}", v.id)),
        }
        let holds = WHEELS_HOLD * v.tare_kg * G;
        if v.engine.is_some() && v.pull_n > holds + 1e-6 {
            out.push(format!(
                "{} pulls {} N where its wheels hold {holds:.0}",
                v.id, v.pull_n
            ));
        }
    }
    out
}

/// Kilograms of iron, steel and copper in a list of goods.
fn metal(c: &Catalog, takes: &[(usize, f64)]) -> f64 {
    const METALS: [&str; 6] = [
        "core:good/iron",
        "core:good/copper",
        "core:good/steel",
        "core:good/steel_section",
        "core:good/reinforcing_bar",
        "core:good/pig_iron",
    ];
    let of = takes
        .iter()
        .filter(|t| METALS.contains(&c.goods[t.0].id.as_str()));
    of.map(|t| t.1).sum::<f64>() + 0.0
}

/// Something that gives power: a wheel, an engine, a dynamo, or a vehicle's engine.
struct Drive {
    id: String,
    kw: f64,
    efficiency: f64,
    metal_kg: f64,
    /// Whether it burns something, and the one fuel it burns if it names one.
    burns: bool,
    fuel: Option<usize>,
    /// Whether another drive turns it.
    turned: bool,
}

fn drives(c: &Catalog) -> Vec<Drive> {
    let made = |g: usize| c.recipes.iter().find(|r| r.outputs[0].0 == g);
    let still = c.goods.iter().enumerate().filter_map(|(g, d)| {
        let p = d.power?;
        Some(Drive {
            id: d.id.clone(),
            kw: p.rated_kw,
            efficiency: p.efficiency,
            metal_kg: made(g).map_or(0.0, |r| metal(c, &r.inputs)),
            burns: p.source == PowerSource::Fuel,
            fuel: p.fuel,
            turned: !matches!(p.source, PowerSource::Fuel | PowerSource::Water),
        })
    });
    let moving = c.vehicles.iter().filter_map(|v| {
        let e = v.engine.as_ref()?;
        Some(Drive {
            id: v.id.clone(),
            kw: v.power_w / 1_000.0,
            efficiency: e.efficiency,
            metal_kg: metal(c, &[(v.good, v.material_kg)]),
            burns: true,
            fuel: Some(e.fuel),
            turned: false,
        })
    });
    still.chain(moving).collect()
}

/// Every drive that gives more work than its fuel holds, or more than its kind does, or takes
/// metal out of line with the engines the core has.
fn drive_problems(c: &Catalog) -> Vec<String> {
    let mut out = Vec::new();
    for d in drives(c) {
        if !(d.efficiency > 0.0 && d.efficiency <= 1.0) {
            out.push(format!("{} gives {} of what drives it", d.id, d.efficiency));
        }
        if d.burns {
            // The kernel's own sum: a kilowatt-hour is 3.6 MJ, and takes at least as much heat.
            let any = c.goods.iter().filter_map(|g| g.fuel.as_ref());
            let mj = match d.fuel {
                Some(f) => c.goods[f].fuel.as_ref().map_or(0.0, |f| f.mj_per_kg),
                None => any.map(|f| f.mj_per_kg).fold(0.0, f64::max),
            };
            let heat = fuel_kg(1.0, mj, d.efficiency) * mj;
            if heat < 3.6 {
                out.push(format!("{} makes 3.6 MJ of work of {heat} MJ", d.id));
            }
            let solid = d.fuel.is_none_or(|f| c.goods[f].id != "core:good/coal_gas");
            let most = if solid { STEAM_MOST } else { ENGINE_MOST };
            if d.efficiency > most {
                out.push(format!("{}: {} is above {most}", d.id, d.efficiency));
            }
        }
        let range = if d.burns {
            ENGINE_METAL_KG_KW
        } else if d.turned {
            DYNAMO_METAL_KG_KW
        } else {
            continue;
        };
        let kg_kw = d.metal_kg / d.kw;
        if !(range.0..=range.1).contains(&kg_kw) {
            out.push(format!("{}: {kg_kw:.0} kg of metal a kW", d.id));
        }
    }
    out
}

/// The id a problem is about: its first word, without a colon.
fn about(problem: &str) -> &str {
    let word = problem.split(' ').next().unwrap_or_default();
    word.trim_end_matches(':')
}

#[test]
fn no_recipe_gives_out_more_than_goes_in() {
    let c = &registry().catalog;
    let found = mass_problems(c);
    let ids: Vec<&str> = found.iter().map(|p| about(p)).collect();
    let named: Vec<&str> = TAKES_UP.iter().map(|x| x.0).collect();
    assert_eq!(ids, named, "{found:#?}");
    // No metal is made of ore that could not hold it, down the whole chain.
    for table in [Costs::with(c, &Kit::all(c)), Costs::with(c, &Kit::hand(c))] {
        for (metal, ore, holds) in ORE_HOLDS {
            let kg = table.ground_up(core(metal), 1.0).kg[core(ore)];
            assert!(kg * holds >= 1.0, "a kilogram of {metal} of {kg} kg of ore");
        }
    }
}

#[test]
fn a_vehicle_weighs_what_it_is_made_of_less_its_waste() {
    let c = &registry().catalog;
    let found = weight_problems(c);
    assert!(found.is_empty(), "{found:#?}");
    // As the three were once written, kilograms of material and of vehicle, each is caught; and so
    // is the handcart with nothing cut away, or with most of it.
    for (id, material_kg, tare_kg) in [
        ("core:vehicle/wagon", 300.0, 500.0),
        ("core:vehicle/locomotive", 3_000.0, 5_000.0),
        ("core:vehicle/road_engine", 4_000.0, 6_000.0),
        ("core:vehicle/handcart", 60.0, 60.0),
        ("core:vehicle/handcart", 60.0, 20.0),
    ] {
        let mut c = c.clone();
        let v = c.vehicle_index(id).expect("a vehicle");
        c.vehicles[v].material_kg = material_kg;
        c.vehicles[v].tare_kg = tare_kg;
        let found = weight_problems(&c);
        assert_eq!(found.len(), 1, "{id}: {found:#?}");
        assert_eq!(about(&found[0]), id, "{found:#?}");
    }
    // The road engine's old pull is more than it now weighs enough for.
    let mut c = c.clone();
    let v = c.vehicle_index("core:vehicle/road_engine");
    c.vehicles[v.expect("a road engine")].pull_n = 9_000.0;
    let found = weight_problems(&c);
    assert_eq!(found.len(), 1, "{found:#?}");
}

#[test]
fn no_drive_gives_more_work_than_its_fuel_holds() {
    let found = drive_problems(&registry().catalog);
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn a_slip_of_the_pen_is_caught() {
    let fresh = || registry().catalog.clone();
    let at = |c: &Catalog, id: &str| c.good_index(id).expect("a good");
    let only = |found: Vec<String>, id: &str| {
        assert!(found.iter().any(|p| about(p) == id), "{id}: {found:#?}");
    };
    // More work than heat, and steam better than steam is.
    for efficiency in [1.2, 0.3] {
        let mut c = fresh();
        let g = at(&c, "core:good/atmospheric_engine");
        c.goods[g].power.as_mut().expect("power").efficiency = efficiency;
        only(drive_problems(&c), "core:good/atmospheric_engine");
    }
    // The rotary engine once proposed (8 kW of 400 kg of iron and 60 of copper, `wave-d-prep.md`)
    // is far lighter for its power than any the core has.
    let mut c = fresh();
    let g = at(&c, "core:good/gas_engine");
    let (iron, copper) = (at(&c, "core:good/iron"), at(&c, "core:good/copper"));
    c.goods[g].power.as_mut().expect("power").rated_kw = 8.0;
    let r = c.recipes.iter_mut().find(|r| r.outputs[0].0 == g);
    r.expect("a recipe").inputs = vec![(iron, 400.0), (copper, 60.0)];
    only(drive_problems(&c), "core:good/gas_engine");
    // Bar out of thin air, and charcoal hotter than its wood.
    let named: Vec<String> = mass_problems(&fresh());
    for (id, gives) in [
        ("core:recipe/forge_bar", 3.0),
        ("core:recipe/burn_charcoal", 6.0),
    ] {
        let mut c = fresh();
        let r = c.recipes.iter_mut().find(|r| r.id == id).expect("a recipe");
        r.outputs[0].1 = gives;
        let found = mass_problems(&c);
        only(
            found.into_iter().filter(|p| !named.contains(p)).collect(),
            id,
        );
    }
}

// ---- Every machine's own figures ---------------------------------------------------------------

/// What each tool and vehicle was when it was last looked at, in the order of [`FIGURES`]. One that
/// is now more than [`SLIP`] times off is a slip of the pen, or a change to write here openly; a
/// new machine states its own.
#[rustfmt::skip]
const HELD: &[(&str, [f64; 6])] = &[
    ("core:good/atmospheric_engine",   [2_000.0,  4_950.0,  8_570.0,  12_400.0, 40_000.0,     4.0]),
    ("core:good/axe",                  [   15.0,      2.5,     15.1,      15.1,    200.0,     0.0]),
    ("core:good/blast_furnace",        [3_000.0, 27_200.0,  5_720.0,  10_800.0, 40_000.0,     0.0]),
    ("core:good/converter",            [1_500.0,  5_000.0, 20_300.0,  70_900.0, 20_000.0,     0.0]),
    ("core:good/copper_axe",           [    5.0,     12.0,     23.6,      23.6,    600.0,     0.0]),
    ("core:good/destructor",           [3_000.0,  9_400.0, 14_800.0,  45_200.0, 40_000.0,     6.0]),
    ("core:good/dynamo",               [  600.0,    420.0,  4_460.0,   9_520.0, 40_000.0,    10.0]),
    ("core:good/fat_lamp",             [  0.625,      0.8,    0.734,     0.734,  3_000.0,     0.0]),
    ("core:good/gas_burner",           [    2.0,      1.5,     7.74,      20.4, 20_000.0,     0.0]),
    ("core:good/gas_engine",           [  800.0,    690.0,  6_910.0,  22_100.0, 40_000.0,     3.0]),
    ("core:good/gas_holder",           [1_200.0, 11_000.0, 24_800.0,  88_100.0, 50_000.0,     0.0]),
    ("core:good/gas_retort",           [  800.0,  7_100.0,  6_850.0,  22_000.0, 20_000.0,     0.0]),
    ("core:good/hoe",                  [    2.0,      1.5,     2.13,      2.13,    150.0,     0.0]),
    ("core:good/iron_axe",             [    5.0,      6.2,     20.6,      50.9,  1_200.0,     0.0]),
    ("core:good/iron_hoe",             [    3.5,      4.8,     14.3,      34.5,    750.0,     0.0]),
    ("core:good/iron_sickle",          [    2.0,      2.4,     7.38,      17.5,    500.0,     0.0]),
    ("core:good/kiln",                 [   40.0,    750.0,     70.3,      70.3,  5_000.0,     0.0]),
    ("core:good/lift",                 [1_200.0,  2_110.0, 12_200.0,       0.0, 60_000.0,     0.0]),
    ("core:good/oven",                 [   25.0,    330.0,     40.5,      40.5,  2_000.0,     0.0]),
    ("core:good/quern",                [   20.0,     30.0,     20.8,      20.8,  6_000.0,     0.0]),
    ("core:good/rolling_mill",         [3_000.0, 11_000.0, 50_000.0, 176_000.0, 40_000.0,     0.0]),
    ("core:good/rotary_quern",         [   40.0,     42.0,     41.3,      41.3,  6_000.0,     0.0]),
    ("core:good/settling_tank",        [1_500.0,  6_300.0,  2_010.0,   2_010.0, 40_000.0,     0.0]),
    ("core:good/sickle",               [    3.0,      0.8,     3.11,      3.11,    100.0,     0.0]),
    ("core:good/spear",                [    3.0,      1.5,     3.13,      3.13,    100.0,     0.0]),
    ("core:good/telegraph_instrument", [   60.0,     22.0,    300.0,     503.0, 30_000.0,     0.0]),
    ("core:good/tilt_hammer",          [  400.0,    960.0,  1_020.0,   2_540.0, 20_000.0,     0.0]),
    ("core:good/water_wheel",          [  300.0,  1_400.0,    373.0,     374.0, 40_000.0,     3.0]),
    ("later:good/blanket",             [    4.0,      1.2,     99.1,      99.1,  1_000.0,     0.0]),
    ("later:good/garment",             [    3.0,     0.71,     56.3,      56.3,  1_000.0,     0.0]),
    ("later:good/soap",                [    1.0,     1.45,     6.32,      6.32,  1_000.0,     0.0]),
    ("core:vehicle/dugout",            [  200.0,  1_300.0,    315.0,     322.0,     12.0,   400.0]),
    ("core:vehicle/handcart",          [   40.0,     60.0,     45.9,      46.8,      8.0,   150.0]),
    ("core:vehicle/locomotive",        [3_000.0,  5_200.0, 51_600.0, 183_000.0,     20.0,   500.0]),
    ("core:vehicle/road_engine",       [2_500.0,  4_000.0, 39_900.0, 141_000.0,     20.0, 4_000.0]),
    ("core:vehicle/wagon",             [  120.0,    600.0,    174.0,     177.0,     15.0, 2_000.0]),
];
const FIGURES: [&str; 6] = [
    "hours of its own work",
    "kilograms and pieces that go into it",
    "hours from the ground up, with works",
    "hours from the ground up, by hand (0: no such way)",
    "hours it is worked before it is worn out, or years for a vehicle",
    "kilowatts it gives, or kilograms it carries",
];
/// The same for each recipe worked by power: hours of work and kilowatt-hours a unit.
#[rustfmt::skip]
const HELD_POWERED: &[(&str, [f64; 2])] = &[
    ("core:recipe/fine_pig_iron",            [ 1.0,  1.0]),
    ("core:recipe/forge_bar_by_hammer",      [ 1.5,  1.0]),
    ("core:recipe/grind_cement",             [0.01, 0.04]),
    ("core:recipe/grind_grain_water",        [0.02, 0.06]),
    ("core:recipe/make_steel",               [0.05,  0.1]),
    ("core:recipe/roll_bar",                 [0.05, 0.15]),
    ("core:recipe/roll_sections",            [0.05, 0.15]),
    ("core:recipe/smelt_pig_iron",           [ 0.6,  0.5]),
    ("core:recipe/smelt_pig_iron_with_coke", [ 0.6,  0.7]),
];
const SLIP: f64 = 1.5;

/// Each thing's [`FIGURES`] in catalog `c`.
fn figures(c: &Catalog) -> Vec<(&'static str, [f64; 6])> {
    let best = Costs::with(c, &Kit::all(c));
    let hand = Costs::with(c, &Kit::hand(c));
    let of = |x: Thing| match x {
        Thing::Tool(g) => {
            let d = &c.goods[g];
            let named = |r: &&RecipeDef| best.way[g].as_ref().is_some_and(|w| w.name == r.id);
            let r = c.recipes.iter().find(named).expect("a recipe makes it");
            let batch = if r.max_units > 0.0 { r.max_units } else { 1.0 };
            let session: f64 = r.session_inputs.iter().map(|i| i.1 / batch).sum();
            let per = r.outputs[0].1;
            [
                (r.unit_h + r.session_h / batch) / per,
                (r.inputs.iter().map(|i| i.1).sum::<f64>() + session) / per,
                best.h(g),
                hand.h[g].unwrap_or(0.0),
                life_h(d),
                d.power.map_or(0.0, |p| p.rated_kw),
            ]
        }
        Thing::Vehicle(v) => {
            let d = &c.vehicles[v];
            [
                d.labour_h,
                d.material_kg,
                Table::made_h(c, &best, x),
                Table::made_h(c, &hand, x),
                d.life_years,
                d.payload_kg,
            ]
        }
    };
    things().into_iter().map(|x| (x.id(), of(x))).collect()
}

fn powered(c: &Catalog) -> Vec<(&str, [f64; 2])> {
    let all = c.recipes.iter().filter(|r| r.kwh_per_unit > 0.0);
    all.map(|r| (r.id.as_str(), [r.unit_h, r.kwh_per_unit]))
        .collect()
}

/// Every figure of `c` more than [`SLIP`] times off what is held, and every name that does not
/// match.
fn slips(c: &Catalog) -> Vec<String> {
    fn against<const N: usize>(
        now: &[(&str, [f64; N])],
        held: &[(&str, [f64; N])],
        what: [&str; N],
        out: &mut Vec<String>,
    ) {
        for (id, _) in held {
            if !now.iter().any(|x| x.0 == *id) {
                out.push(format!("{id}: held, and not there"));
            }
        }
        for (id, is) in now {
            let Some((_, was)) = held.iter().find(|x| x.0 == *id) else {
                out.push(format!("{id}: not held; it is {is:.4?}"));
                continue;
            };
            for ((is, was), what) in is.iter().zip(was).zip(what) {
                let near = (was / SLIP..=was * SLIP).contains(is);
                if !near {
                    out.push(format!("{id}: {is:.2} {what}, where {was} is held"));
                }
            }
        }
    }
    let mut out = Vec::new();
    against(
        &powered(c),
        HELD_POWERED,
        ["hours a unit", "kilowatt-hours a unit"],
        &mut out,
    );
    against(&figures(c), HELD, FIGURES, &mut out);
    out
}

#[test]
fn every_machine_is_near_what_is_held() {
    let found = slips(&registry().catalog);
    assert!(found.is_empty(), "{found:#?}");
}

/// Ten times too much and ten times too little of the hours, life, power, load and chief material
/// of every machine, and of the power each powered recipe takes, and ten times too much of all else
/// that goes in, one at a time: each is caught, but for parts under a fifteenth of the weight.
#[test]
fn a_tenfold_slip_in_any_machine_is_caught() {
    type Slip = Box<dyn Fn(&mut Catalog, f64)>;
    let c = &registry().catalog;
    assert_eq!(slips(c), Vec::<String>::new(), "with nothing slipped");
    let best = Costs::with(c, &Kit::all(c));
    let mut tries: Vec<(String, Slip)> = Vec::new();
    let mut add = |id: &str, what: &str, f: Slip| tries.push((format!("{id}: {what}"), f));
    for x in things() {
        match x {
            Thing::Tool(g) => {
                let made = &best.way[g].as_ref().expect("a way").name;
                let i = c.recipes.iter().position(|r| r.id == *made);
                let i = i.expect("a recipe");
                let r = &c.recipes[i];
                add(
                    x.id(),
                    "work",
                    Box::new(move |c, by| {
                        c.recipes[i].unit_h *= by;
                        c.recipes[i].session_h *= by;
                    }),
                );
                let most = (0..r.inputs.len())
                    .max_by(|&a, &b| r.inputs[a].1.total_cmp(&r.inputs[b].1))
                    .expect("it takes something");
                add(
                    x.id(),
                    "material",
                    Box::new(move |c, by| c.recipes[i].inputs[most].1 *= by),
                );
                add(
                    x.id(),
                    "life",
                    Box::new(move |c, by| {
                        c.goods[g].tool.as_mut().expect("a tool").life_h *= by;
                    }),
                );
                if c.goods[g].power.is_some() {
                    add(
                        x.id(),
                        "kilowatts",
                        Box::new(move |c, by| {
                            c.goods[g].power.as_mut().expect("power").rated_kw *= by;
                        }),
                    );
                }
            }
            Thing::Vehicle(v) => {
                add(
                    x.id(),
                    "work",
                    Box::new(move |c, by| c.vehicles[v].labour_h *= by),
                );
                add(
                    x.id(),
                    "material",
                    Box::new(move |c, by| c.vehicles[v].material_kg *= by),
                );
                add(
                    x.id(),
                    "life",
                    Box::new(move |c, by| c.vehicles[v].life_years *= by),
                );
                add(
                    x.id(),
                    "load",
                    Box::new(move |c, by| c.vehicles[v].payload_kg *= by),
                );
            }
        }
    }
    for (i, r) in c.recipes.iter().enumerate() {
        if r.kwh_per_unit > 0.0 {
            add(
                &r.id,
                "power taken",
                Box::new(move |c, by| c.recipes[i].kwh_per_unit *= by),
            );
        }
    }
    let mut missed = Vec::new();
    for (what, slip) in &tries {
        for by in [10.0, 0.1] {
            let mut c = c.clone();
            slip(&mut c, by);
            let id = what.split(": ").next().expect("a name");
            if !slips(&c).iter().any(|p| about(p) == id) {
                missed.push(format!("{what}, by {by}"));
            }
        }
    }
    // Ten times too much of anything else that goes in.
    for x in things() {
        let Thing::Tool(g) = x else { continue };
        let made = &best.way[g].as_ref().expect("a way").name;
        let i = c.recipes.iter().position(|r| r.id == *made);
        let i = i.expect("a recipe");
        let all: f64 = c.recipes[i].inputs.iter().map(|x| x.1).sum();
        for k in 0..c.recipes[i].inputs.len() {
            if c.recipes[i].inputs[k].1 < all / 15.0 {
                continue;
            }
            let mut c = c.clone();
            c.recipes[i].inputs[k].1 *= 10.0;
            if !slips(&c).iter().any(|p| about(p) == x.id()) {
                missed.push(format!(
                    "{}: ten times the {}",
                    x.id(),
                    c.goods[c.recipes[i].inputs[k].0].id
                ));
            }
        }
    }
    assert!(missed.is_empty(), "{missed:#?}");
}

// ---- The table ---------------------------------------------------------------------------------

/// Hours a kilowatt-hour of `d` takes in fuel at `costs`: its own fuel, or the cheapest by heat
/// for one that burns any. Refuse is burnt for nothing.
fn kwh_h(costs: &Costs, d: &Drive) -> f64 {
    let c = &registry().catalog;
    let of = |g: usize| {
        let f = c.goods[g].fuel.as_ref()?;
        let kg = fuel_kg(1.0, f.mj_per_kg, d.efficiency);
        Some(kg * costs.h[g].unwrap_or(0.0))
    };
    if !d.burns {
        return 0.0;
    }
    match d.fuel {
        Some(f) => of(f).expect("it burns"),
        None => (0..c.goods.len())
            .filter(|&g| c.goods[g].purpose == GoodUse::Fuel)
            .filter_map(of)
            .fold(f64::INFINITY, f64::min),
    }
}

fn short(id: &str) -> String {
    let (pack, rest) = id.split_once(':').unwrap_or(("", id));
    let name = rest.rsplit('/').next().unwrap_or(rest).replace('_', " ");
    if pack == "core" {
        name
    } else {
        format!("{name} ({pack})")
    }
}

fn years(w: Worth) -> String {
    match w.years() {
        None => "never".to_owned(),
        Some(y) if y > 999.0 => ">999".to_owned(),
        Some(y) => format!("{y:.1}"),
    }
}

impl Table {
    /// The fewest families, up to 10,000, whom `x` pays within its life or [`MOST_YEARS`].
    fn fewest(&self, costs: &Costs, x: Thing) -> Option<f64> {
        let mut n = 1.0;
        while n <= 10_000.0 {
            if self.worth(costs, x, n)?.pays() {
                return Some(n);
            }
            n += (n / 100.0_f64).floor().max(1.0);
        }
        None
    }

    /// The table as text.
    fn print(&self) -> String {
        let c = &registry().catalog;
        let mut s = String::new();
        let mut line = |text: String| writeln!(s, "{}", text.trim_end()).expect("a string");
        line("WHAT EACH TAKES TO MAKE (kg; earth is stone, clay, brick and lime; wood, ore and coal are what its materials burn and smelt by hand ways)".into());
        line(format!(
            "{:<22}{:>9}{:>9}{:>8}{:>8}{:>8}{:>8}{:>9}{:>8}{:>8}",
            "", "hours", "no works", "iron", "copper", "timber", "earth", "wood", "ore", "coal"
        ));
        for x in things() {
            let takes = match x {
                Thing::Tool(g) => {
                    let of =
                        |r: &&RecipeDef| self.best.way[g].as_ref().is_some_and(|w| w.name == r.id);
                    let r = c.recipes.iter().find(of).expect("it is made by a recipe");
                    r.inputs
                        .iter()
                        .map(|&(i, a)| (i, a / r.outputs[0].1))
                        .collect()
                }
                Thing::Vehicle(v) => vehicle_way(c, v).1,
            };
            let sum = |names: &[&str]| -> f64 {
                let of = takes
                    .iter()
                    .filter(|t| names.iter().any(|n| core(n) == t.0));
                of.map(|t| t.1).sum::<f64>() + 0.0
            };
            // By hand, the way its first makers go.
            let mut kg = vec![0.0; c.goods.len()];
            for &(g, a) in &takes {
                if c.goods[g].tool.is_none() {
                    let of = if self.hand.h[g].is_some() {
                        &self.hand
                    } else {
                        &self.best
                    };
                    for (k, x) in kg.iter_mut().zip(of.ground_up(g, a).kg) {
                        *k += x;
                    }
                }
            }
            let hand = match x {
                Thing::Tool(g) => self.hand.h[g],
                Thing::Vehicle(_) => Some(Self::made_h(c, &self.hand, x)),
            };
            line(format!(
                "{:<22}{:>9.0}{:>9}{:>8.0}{:>8.0}{:>8.0}{:>8.0}{:>9.0}{:>8.0}{:>8.0}",
                short(x.id()),
                Self::made_h(c, &self.best, x),
                hand.map_or("-".to_owned(), |h| format!("{h:.0}")),
                sum(&["iron", "steel_section"]),
                sum(&["copper"]),
                sum(&["timber"]),
                sum(&["stone", "clay", "brick", "quicklime", "toolstone"]),
                kg[core("firewood")],
                kg[core("iron_ore")] + kg[core("copper_ore")],
                kg[core("coal")],
            ));
        }
        line(String::new());
        let y = &self.year;
        line(format!(
            "A FAMILY'S YEAR: {:.0} kg of flour, {:.0} h hoeing, {:.0} h reaping, {:.0} h felling, \
             {:.1} kg of new iron for its tools, {:.0} kg carried home, {:.0} h of light",
            y.flour_kg, y.hoe_h, y.reap_h, y.axe_h, y.iron_kg, y.haul_kg, y.light_h
        ));
        line(String::new());
        line("WHAT EACH SAVES A YEAR (cost with all it needs to work; hours)".into());
        line(format!(
            "{:<22}{:>9}{:>8}{:>8}{:>7}{:>10}{:>8}{:>8}{:>7}{:>10}{:>9}",
            "",
            "1: cost",
            "saves",
            "years",
            "lasts",
            "10: cost",
            "saves",
            "years",
            "lasts",
            "pays from",
            "no works"
        ));
        for x in things() {
            let of = |n: f64| self.worth(&self.best, x, n);
            let from = |costs: &Costs| {
                let n = self.fewest(costs, x);
                n.map_or("nobody".to_owned(), |n| format!("{n:.0}"))
            };
            let (Some(one), Some(ten)) = (of(1.0), of(TEN)) else {
                line(format!(
                    "{:<22}  not by hours: {}",
                    short(x.id()),
                    why(NOT_BY_HOURS, x.id())
                ));
                continue;
            };
            line(format!(
                "{:<22}{:>9.0}{:>8.0}{:>8}{:>7.1}{:>10.0}{:>8.0}{:>8}{:>7.1}{:>10}{:>9}",
                short(x.id()),
                one.cost_h,
                one.saves_h,
                years(one),
                one.lasts,
                ten.cost_h,
                ten.saves_h,
                years(ten),
                ten.lasts,
                from(&self.best),
                from(&self.hand),
            ));
        }
        line(String::new());
        line("DRIVES SIDE BY SIDE, were each to turn a family's millstones".into());
        line(format!(
            "{:<22}{:>7}{:>8}{:>9}{:>9}{:>9}{:>9}{:>9}{:>9}",
            "", "kW", "work %", "kg/kW", "hours", "h/kWh", "saves 1", "years 1", "years 10"
        ));
        for d in drives(c) {
            let x = things()
                .into_iter()
                .find(|x| x.id() == d.id)
                .expect("a row");
            let own = Self::made_h(c, &self.best, x);
            let fuel = kwh_h(&self.best, &d);
            let mill = |n: f64| {
                if d.turned || matches!(x, Thing::Vehicle(_)) {
                    return None;
                }
                let g = core("water_wheel");
                let mut kit = Kit::hand(c).with_free(&[g]);
                kit.kw = d.kw;
                let saved = ready_h_kcal(&self.hand) - ready_h_kcal(&Costs::with(c, &kit));
                let ground = recipe("grind_grain_water");
                let kwh = self.year.flour_kg / ground.outputs[0].1 * ground.kwh_per_unit;
                // No more than its families' refuse turns, if it burns refuse.
                let share = d.fuel.filter(|&f| f == core("refuse")).map_or(1.0, |f| {
                    let mj = c.goods[f].fuel.expect("it burns").mj_per_kg;
                    (refuse_kg() / fuel_kg(kwh, mj, d.efficiency)).min(1.0)
                });
                // A gas engine is nothing without its gasworks.
                let works = if d.fuel == Some(core("coal_gas")) {
                    self.best.h(core("gas_retort")) + self.best.h(core("gas_holder"))
                } else {
                    0.0
                };
                Some(Worth {
                    cost_h: own + works,
                    saves_h: n * share * (saved * self.year.kcal - kwh * fuel),
                    lasts: MOST_YEARS,
                })
            };
            let cell = |w: Option<Worth>| w.map_or("-".to_owned(), years);
            line(format!(
                "{:<22}{:>7.1}{:>8.1}{:>9.0}{:>9.0}{:>9.2}{:>9}{:>9}{:>9}",
                short(&d.id),
                d.kw,
                d.efficiency * 100.0,
                d.metal_kg / d.kw,
                own,
                fuel,
                mill(1.0).map_or("-".to_owned(), |w| format!("{:.0}", w.saves_h)),
                cell(mill(1.0)),
                cell(mill(TEN)),
            ));
        }
        line(String::new());
        line("NO WAY TO MAKE, DIG, GATHER OR GROW".into());
        for (g, _) in c
            .goods
            .iter()
            .enumerate()
            .filter(|x| self.best.h[x.0].is_none())
        {
            let id = &c.goods[g].id;
            line(format!("{:<22}  {}", short(id), why(NO_WAY, id)));
        }
        s
    }
}

fn why(list: &[(&'static str, &'static str)], id: &str) -> &'static str {
    let found = list.iter().find(|x| x.0 == id);
    found.map_or("NOT NAMED", |x| x.1)
}

#[test]
fn what_machines_cost() {
    let table = Table::new();
    println!("{}", table.print());

    // A new machine says what it is for, and one that never pays says why.
    let named = |list: &[(&'static str, &'static str)]| -> Vec<&'static str> {
        list.iter().map(|x| x.0).collect()
    };
    let (mut never, mut untold) = (Vec::new(), Vec::new());
    for x in things() {
        assert!(use_of(x.id()).is_some(), "{} has no line in use_of", x.id());
        match table.worth(&table.best, x, TEN) {
            None => untold.push(x.id()),
            Some(w) if !w.pays() => never.push(x.id()),
            Some(_) => {}
        }
    }
    assert_eq!(never, named(NEVER), "what ten families never win back");
    assert_eq!(untold, named(NOT_BY_HOURS), "what no hours say");
    let c = &registry().catalog;
    let lost = c.goods.iter().zip(&table.best.h).filter(|x| x.1.is_none());
    let lost: Vec<&str> = lost.map(|x| x.0.id.as_str()).collect();
    assert_eq!(lost, named(NO_WAY), "what nobody can come by");
}

#[test]
fn every_hour_gathered_and_burned_is_counted() {
    let c = &registry().catalog;
    let (best, hand) = (Costs::with(c, &Kit::all(c)), Costs::with(c, &Kit::hand(c)));
    // The parts of everything, down to the wood and the ore, come to the whole.
    for (g, d) in c.goods.iter().enumerate() {
        for costs in [&best, &hand] {
            if let Some(h) = costs.h[g] {
                let parts = costs.ground_up(g, 1.0);
                let sum = parts.make_h + parts.get_h;
                assert!((h - sum).abs() < 1e-4 * h, "{}: {h} is not {sum}", d.id);
            }
        }
    }
    let within = |h: f64, (from, to): (f64, f64), what: &str| {
        assert!((from..=to).contains(&h), "{what}: {h:.0} h");
    };
    // What was reckoned by hand (`docs/briefs/wave-d-prep.md`, B25), by the bloomery and by the
    // blast furnace: a dynamo some 9,000 h and 4,300 h, with 28 t of wood; the rotary engine once
    // proposed, 900 h of work on 400 kg of iron and 60 kg of copper, 14,700 to 17,000 h and 5,300.
    // Those took wood at the most an hour can give; at what stands on the ground it is some 4 % more.
    let dynamo = core("dynamo");
    within(hand.h(dynamo), (8_200.0, 10_000.0), "a dynamo by hand");
    within(
        best.h(dynamo),
        (3_900.0, 4_700.0),
        "a dynamo of furnace iron",
    );
    let burnt = hand.ground_up(dynamo, 1.0);
    within(
        burnt.kg[core("firewood")] / 1_000.0,
        (26.0, 30.0),
        "its wood, tonnes",
    );
    let rotary = |x: &Costs| 900.0 + 400.0 * x.h(core("iron")) + 60.0 * x.h(core("copper"));
    within(rotary(&hand), (14_700.0, 17_000.0), "the rotary engine");
    within(rotary(&best), (4_700.0, 5_900.0), "it of furnace iron");
    // The slip those figures corrected: leave out the gathering, and a dynamo is 3,600 h.
    within(burnt.make_h, (3_400.0, 3_800.0), "its making alone");
}

// ---- How many families keep a hand busy (breadth-first slice B11's reading) --------------------

/// What a family of the content's own figures uses up in a year and somebody must make: its bread,
/// the iron tools its fields and its woods wear away, and the tallow and the lamp of its evenings,
/// in each good's own unit. Its house, its pots and its clothes wear by no yearly figure of the
/// content's, and are not here.
fn used_a_year(y: &Year) -> Vec<(usize, f64)> {
    let c = &registry().catalog;
    let worn = |name: &str, hours: f64| (core(name), hours / life_h(&c.goods[core(name)]));
    let lamp = c.goods[core("fat_lamp")].light.as_ref().expect("a light");
    vec![
        (core("bread"), y.kcal / c.goods[core("bread")].kcal_per_kg),
        worn("iron_hoe", y.hoe_h),
        worn("iron_sickle", y.reap_h),
        worn("iron_axe", y.axe_h),
        worn("fat_lamp", y.light_h),
        (
            lamp.fuel.expect("a named fuel"),
            y.light_h * lamp.kg_per_hour,
        ),
    ]
}

/// Units of every good made in a year for one family that uses `used`, each made the cheapest way
/// of `costs`, down through what it is made of and what it wears. What is gathered, dug or grown is
/// no workshop's line, though the tools it wears are. Worn iron is not welded up again, so more new
/// bar is asked for here than a family would need.
fn asked_a_year(costs: &Costs, used: &[(usize, f64)]) -> Vec<f64> {
    fn add(costs: &Costs, g: usize, amount: f64, asked: &mut [f64], depth: u32) {
        let way = costs.way[g].as_ref().expect("a way to it");
        if amount < 1e-9 || depth > 60 {
            return;
        }
        if !way.got {
            asked[g] += amount;
        }
        for &(x, a) in &way.takes {
            add(costs, x, amount * a, asked, depth + 1);
        }
    }
    let mut asked = vec![0.0; costs.h.len()];
    for &(g, amount) in used {
        add(costs, g, amount, &mut asked, 0);
    }
    asked
}

/// A line of work and the families whose year keeps a hand at it.
struct Order {
    good: usize,
    way: String,
    /// The hands its machine wants together.
    crew: f64,
    units: f64,
    /// Hours of hands' work a unit, all of a crew's.
    hands_h: f64,
    /// Families whose orders fill one hand's year.
    one: f64,
}

/// Every line some family's year asks for, made the cheapest way of `costs`.
fn orders(costs: &Costs) -> Vec<Order> {
    let reg = registry();
    let (c, p) = (&reg.catalog, &reg.people.params);
    // A workshop of hand tools hires for so many hours at each of its reviews; at a machine that
    // wants a crew each hand works a shift, every day.
    let hired_h = p.firm.max_hire_hours * DAYS / f64::from(p.market.review_days);
    let shift_h = p.firm.shift_h * DAYS;
    let asked = asked_a_year(costs, &used_a_year(&Year::new()));
    let lines = asked.iter().enumerate().filter(|(_, units)| **units > 0.0);
    lines
        .map(|(good, &units)| {
            let way = costs.way[good].as_ref().expect("a way to it");
            let r = c.recipes.iter().find(|r| r.id == way.name);
            let crew = f64::from(crew_of(&c.goods, r.expect("a recipe")));
            let year_h = if crew > 1.0 { shift_h } else { hired_h };
            Order {
                good,
                way: way.name.clone(),
                crew,
                units,
                hands_h: way.own_h,
                one: year_h / (units * way.own_h),
            }
        })
        .collect()
}

#[test]
fn how_many_families_keep_a_workshop_busy() {
    let c = &registry().catalog;
    let made: Vec<usize> = c.recipes.iter().map(|r| r.outputs[0].0).collect();
    for (with, kit) in [
        ("hand tools alone", Kit::hand(c)),
        ("every machine the content holds", Kit::all(c)),
    ] {
        let costs = Costs::with(c, &kit);
        let mut book = orders(&costs);
        book.sort_by(|a, b| a.one.total_cmp(&b.one));
        let mut s = format!(
            "\nFamilies whose year keeps one hand and ten hands busy, with {with}\n\
             | line | way | hands together | a family's year | hands' h each | one hand | ten |\n\
             |---|---|---|---|---|---|---|\n"
        );
        for o in &book {
            let _ = writeln!(
                s,
                "| {} | {} | {} | {:.3} | {:.2} | {:.0} | {:.0} |",
                short(&c.goods[o.good].id),
                short(&o.way),
                o.crew,
                o.units,
                o.hands_h,
                o.one,
                10.0 * o.one
            );
        }
        let unasked = (0..c.goods.len()).filter(|g| made.contains(g));
        let unasked = unasked.filter(|&g| !book.iter().any(|o| o.good == g));
        let unasked: Vec<String> = unasked.map(|g| short(&c.goods[g].id)).collect();
        let _ = writeln!(s, "- : no figure for a year of {}", unasked.join(", "));
        println!("{s}");

        // Every hour of making in what a family uses is in some line's orders, once.
        let whole: f64 = used_a_year(&Year::new())
            .iter()
            .map(|&(g, a)| costs.ground_up(g, a).make_h)
            .sum();
        let told: f64 = book.iter().map(|o| o.units * o.hands_h).sum();
        assert!((whole - told).abs() < 1e-4 * whole, "{told} of {whole} h");
        // A crew's line counts every hand of it.
        for o in book.iter().filter(|o| o.crew > 1.0) {
            let r = c.recipes.iter().find(|r| r.id == o.way).expect("a recipe");
            let speed = r
                .skill
                .map_or(1.0, |k| interpolate(&c.skills[k].speed, SKILL));
            let least = hands_h(&c.goods, r) / speed / r.outputs[0].1;
            assert!(o.hands_h > least - 1e-9, "{}: {} h", r.id, o.hands_h);
        }
        let of = |name: &str| book.iter().find(|o| o.good == core(name));
        let bread = of("bread").expect("bread is asked for");
        let bar = of("iron").expect("bar is asked for");
        // Bread keeps a hand on a few families, and iron on hundreds.
        assert!(bread.one < 5.0, "{} families to a baker", bread.one);
        assert!(bar.one > 50.0, "{} families to a smith", bar.one);
    }
}
