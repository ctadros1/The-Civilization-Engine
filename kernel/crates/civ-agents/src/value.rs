//! What goods are worth to a household, in hours of its own work: the time it would take it to
//! get one more unit itself (slice I). It anchors the terms a household posts and is the
//! yardstick by which it judges an offer (research 08-04 §1.2: prices from a smoothed normal
//! cost; 08-15 §2.1: keep work time per unit beside prices).

use civ_core::time::DAYS_PER_YEAR;
use civ_land::{CropParams, ResourceParams};

use crate::better;
use crate::make::hands_h;
use crate::params::{Catalog, RecipeDef, interpolate};
use crate::person::KnownPatch;

/// Rounds of relaxation over the recipes: enough for the content's chains (an input of an input
/// of an input).
const ROUNDS: usize = 4;
/// Hours a gathering trip takes over the hours of work at the place: the walk there and back (a
/// tuning value).
const TRIP_OVERHEAD: f64 = 1.25;
/// What a household expects of a place it has not been to, a share of the best rate a resource
/// gives (a tuning value).
const UNSEEN_RATE_SHARE: f64 = 0.5;

/// Hours per kilogram of growing each crop's grain and seed: the crop's field work over a
/// cautious yield less the seed (`yield_share` of the average), and threshing; and kept from the
/// crop's harvest to `day` (a day index), what the store took of it meanwhile at
/// `half_life(good)` days (0 for none). A kilogram held in spring had to be grown as more than a
/// kilogram in the autumn before: storage links harvest prices to later ones (research 08-05
/// §1.6), so grain is cheapest as it ripens and dearest just before.
pub fn grown_costs<'a>(
    crops: impl IntoIterator<Item = &'a CropParams>,
    goods: usize,
    yield_share: f64,
    day: i64,
    half_life: &dyn Fn(usize) -> f64,
) -> Vec<Option<f64>> {
    let mut out = vec![None; goods];
    for c in crops {
        let net = c.yield_kg_per_ha * yield_share - c.seed_kg_per_ha;
        if net <= 0.0 {
            continue;
        }
        let field_h = c.prepare_h_per_ha + c.sow_h_per_ha + c.tend_h_per_ha + c.reap_h_per_ha;
        let h = field_h / net + c.thresh_h_per_kg;
        let ripe = i64::from(c.sow_from_day) + i64::from(c.grow_days);
        let kept = (civ_land::day_of_year(day) - ripe).rem_euclid(DAYS_PER_YEAR) as f64;
        for g in [c.good, c.seed_good] {
            let life = half_life(g);
            let carried = if life > 0.0 {
                h * (kept * std::f64::consts::LN_2 / life).exp()
            } else {
                h
            };
            if let Some(slot) = out.get_mut(g) {
                *slot = Some(slot.map_or(carried, |x: f64| x.min(carried)));
            }
        }
    }
    out
}

/// Hours per unit of gathering each good, from what a household has seen of the places it knows
/// (the best return it found, with the walk there and back), or for a good it has never gone out
/// for, half the best rate its resources give.
pub fn gathered_costs(
    resources: &[ResourceParams],
    known: &[KnownPatch],
    goods: usize,
) -> Vec<Option<f64>> {
    let mut out = vec![None; goods];
    let mut seen = vec![false; goods];
    for k in known {
        if let Some(r) = resources.get(usize::from(k.resource))
            && let Some(s) = seen.get_mut(r.good)
        {
            *s = true;
        }
    }
    for r in resources {
        let per_hour = r.max_rate_per_hour * r.unit_kg * UNSEEN_RATE_SHARE;
        if per_hour <= 0.0 || seen.get(r.good).copied().unwrap_or(true) {
            continue;
        }
        let h = TRIP_OVERHEAD / per_hour;
        if let Some(slot) = out.get_mut(r.good) {
            *slot = Some(slot.map_or(h, |x: f64| x.min(h)));
        }
    }
    for k in known {
        let Some(r) = resources.get(usize::from(k.resource)) else {
            continue;
        };
        let per_hour = f64::from(k.rate) * r.unit_kg;
        if per_hour <= 0.0 {
            continue;
        }
        let h = TRIP_OVERHEAD / per_hour;
        if let Some(slot) = out.get_mut(r.good) {
            *slot = Some(slot.map_or(h, |x: f64| x.min(h)));
        }
    }
    out
}

/// A place a household may pick over (ADR-0044 §2): its own heap or its polity's open tip. What
/// lies there in all, kilograms; the goods it holds whole, by catalog index and kilograms; and the
/// hours of the walk there, one way (none for a heap at home).
#[derive(Clone, Debug, PartialEq)]
pub struct PickSite {
    pub walk_h: f64,
    pub kg: f64,
    pub goods: Vec<(usize, f64)>,
}

impl PickSite {
    /// Hours per kilogram of picking good `g` here (ADR-0044 §2): sorting `sort_kg_h` of what lies
    /// here an hour, `1 / (sort_kg_h × share)` with `share` the good's share of it, and the walk
    /// there and back over a load (`carry_kg`, or what lies here of the good if less). `None`
    /// where none of it lies here.
    pub fn hours_per_kg(&self, g: usize, sort_kg_h: f64, carry_kg: f64) -> Option<f64> {
        let kg: f64 = self
            .goods
            .iter()
            .filter(|&&(x, _)| x == g)
            .map(|&(_, kg)| kg)
            .sum();
        if kg <= 0.0 || self.kg <= 0.0 || sort_kg_h <= 0.0 {
            return None;
        }
        let share = (kg / self.kg).min(1.0);
        let load = carry_kg.min(kg).max(1e-9);
        Some(1.0 / (sort_kg_h * share) + 2.0 * self.walk_h.max(0.0) / load)
    }
}

/// Hours per kilogram of picking each good (ADR-0044 §2), at whichever of `sites` gives it
/// cheapest ([`PickSite::hours_per_kg`]); `None` for a good no site holds. No price, recovery rate
/// or share of salvage is authored: what lies where, and the sorting rate, decide.
pub fn picked_costs(
    sites: &[PickSite],
    goods: usize,
    sort_kg_h: f64,
    carry_kg: f64,
) -> Vec<Option<f64>> {
    let mut out = vec![None; goods];
    for s in sites {
        for &(g, _) in &s.goods {
            let (Some(h), Some(slot)) = (s.hours_per_kg(g, sort_kg_h, carry_kg), out.get_mut(g))
            else {
                continue;
            };
            *slot = Some(slot.map_or(h, |x: f64| x.min(h)));
        }
    }
    out
}

/// Hours a kilocalorie costs a household in the cheapest food it has a cost for (`costs`); `None`
/// where it has none.
pub fn hours_per_kcal(goods: &[crate::params::GoodDef], costs: &[Option<f64>]) -> Option<f64> {
    use crate::params::GoodUse;
    let per_kcal = goods
        .iter()
        .zip(costs.iter())
        .filter(|(d, _)| d.purpose == GoodUse::Food && d.kcal_per_kg > 0.0)
        .filter_map(|(d, c)| c.map(|c| c / d.kcal_per_kg))
        .fold(f64::INFINITY, f64::min);
    per_kcal.is_finite().then_some(per_kcal)
}

/// Food a household cannot get itself (provisions carried in) is worth what the same energy
/// costs it in its cheapest food: fills in those costs, by energy, of the foods there are any of
/// `to_be_had`.
pub fn food_by_energy(
    goods: &[crate::params::GoodDef],
    costs: &mut [Option<f64>],
    to_be_had: &dyn Fn(usize) -> bool,
) {
    use crate::params::GoodUse;
    let Some(per_kcal) = hours_per_kcal(goods, costs) else {
        return;
    };
    for (g, (d, c)) in goods.iter().zip(costs.iter_mut()).enumerate() {
        if d.purpose == GoodUse::Food && d.kcal_per_kg > 0.0 && c.is_none() && to_be_had(g) {
            *c = Some(per_kcal * d.kcal_per_kg);
        }
    }
}

/// A household's own cost of each good, hours of a capable adult's work per unit: the cheapest of
/// gathering it (`gathered`), growing it (`grown`), or making it by a recipe from inputs at their
/// own cost, with the tools the recipe wears. A recipe is made at `level(recipe)`, the skill of
/// the best of its members who know the technique it needs, and counts only if one of them does
/// (`None`; ADR-0008 §1). `None` where it has no way to get the good.
pub fn own_costs(
    catalog: &Catalog,
    level: &dyn Fn(&RecipeDef) -> Option<f64>,
    gathered: &[Option<f64>],
    grown: &[Option<f64>],
) -> Vec<Option<f64>> {
    let pace = |r: &RecipeDef| {
        let level = level(r)?;
        let skill = r.skill.and_then(|k| catalog.skills.get(k));
        Some((level, better::pace(skill, level, 1.0)))
    };
    own_costs_turned(catalog, &pace, &|| None, gathered, grown)
}

/// What stands in a wheel's place where a household has no falling water (slice B17).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turned {
    /// The engine, drive of the sky's or motor that turns the machine, by good index, and its
    /// rating.
    pub drive: usize,
    pub rated_kw: f64,
    /// What a kilowatt-hour of its work takes: an engine's fuel, or the food a motor's current is
    /// paid for with.
    pub takes: Option<(usize, f64)>,
}

/// [`own_costs`] of a household whose powered ways are turned by `turned`, or for `None` by a
/// wheel: asked only once it knows such a way. `pace(recipe)` gives the level it is made at and
/// the work done an hour at that level where the household lives ([`better::pace`]).
pub fn own_costs_turned(
    catalog: &Catalog,
    pace: &dyn Fn(&RecipeDef) -> Option<(f64, f64)>,
    turned: &dyn Fn() -> Option<Turned>,
    gathered: &[Option<f64>],
    grown: &[Option<f64>],
) -> Vec<Option<f64>> {
    let n = catalog.goods.len();
    // The recipes a round goes through, in the catalogue's order: all in the first, and after it
    // only those it knows (an exact cut, ADR-0028 §1: the others give nothing in any round).
    let mut ways: Vec<usize> = (0..catalog.recipes.len()).collect();
    let pick = |a: Option<f64>, b: Option<f64>| match (a, b) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    };
    let mut cost: Vec<Option<f64>> = (0..n)
        .map(|g| {
            pick(
                gathered.get(g).copied().flatten(),
                grown.get(g).copied().flatten(),
            )
        })
        .collect();
    // Each recipe's level, and the work and quality it gives, are reckoned once, not every round:
    // its level reads every member. The work is the hours its tools are at it, and its hands' the
    // hours of every hand of a machine's crew (B11a).
    let mut paces: Vec<Option<Option<(f64, f64, f64)>>> = vec![None; catalog.recipes.len()];
    for _ in 0..ROUNDS {
        let mut changed = false;
        for &ri in &ways {
            let r = &catalog.recipes[ri];
            let Some(&(out, per)) = r.outputs.first() else {
                continue;
            };
            // A recipe nobody in the household knows is no way for it to get a good
            // (ADR-0008 §1).
            let worked = *paces[ri].get_or_insert_with(|| {
                let (level, speed) = pace(r)?;
                let speed = speed.max(1e-6);
                let made_tool = catalog.goods.get(out).is_some_and(|g| g.tool.is_some());
                let quality = match r.skill.and_then(|k| catalog.skills.get(k)) {
                    Some(s) if made_tool => interpolate(&s.quality, level).max(1e-6),
                    _ => 1.0,
                };
                let hands = hands_h(&catalog.goods, r) / speed;
                Some((r.unit_h / speed, hands, quality))
            });
            let Some((work, hands, quality)) = worked else {
                continue;
            };
            let mut hours = Some(hands);
            for &(g, amount) in &r.inputs {
                hours = match (hours, cost.get(g).copied().flatten()) {
                    (Some(h), Some(c)) => Some(h + amount * c),
                    _ => None,
                };
            }
            let turned = (r.kwh_per_unit > 0.0).then(turned).flatten();
            if let Some((g, amount)) = turned.and_then(|t| t.takes) {
                hours = match (hours, cost.get(g).copied().flatten()) {
                    (Some(h), Some(c)) => Some(h + r.kwh_per_unit * amount * c),
                    _ => None,
                };
            }
            for &t in &r.tools {
                let place = catalog.goods.get(t).is_some_and(|d| d.power.is_some());
                // What fills a wheel's place wears by the work it gives.
                let (t, work) = match turned.filter(|_| place) {
                    Some(x) => (x.drive, r.kwh_per_unit / x.rated_kw.max(1e-9)),
                    None => (t, work),
                };
                let life = catalog
                    .goods
                    .get(t)
                    .and_then(|g| g.tool.as_ref())
                    .map(|d| d.life_h);
                hours = match (hours, cost.get(t).copied().flatten(), life) {
                    (Some(h), Some(c), Some(life)) if life > 0.0 => Some(h + work / life * c),
                    _ => None,
                };
            }
            let Some(h) = hours else {
                continue;
            };
            let unit = h / (per * quality).max(1e-9);
            if cost[out].is_none_or(|c| unit < c - 1e-12) {
                cost[out] = Some(unit);
                changed = true;
            }
        }
        if !changed {
            break;
        }
        ways.retain(|&ri| paces[ri] != Some(None));
    }
    cost
}

/// How a way of making is worked, for [`way_h`].
#[derive(Clone, Copy, Debug)]
pub struct WayAt {
    /// Units of the recipe wanted, which its sessions' own work and fuel are spread over.
    pub units: f64,
    /// What a unit gives, tools in standard tools.
    pub per: f64,
    /// Work done an hour against the recipe's rates.
    pub speed: f64,
    /// Hands at it together.
    pub crew: f64,
    /// What turns it, where it takes power: a unit waits on it as well as on its hands.
    pub power: Power,
}

/// What turns a powered way of making, for [`way_h`].
#[derive(Clone, Copy, Debug)]
pub struct Power {
    /// Kilowatts there are for it; none for work done by hand.
    pub kw: f64,
    /// Hours of the household's work a kilowatt-hour costs it: an engine's fuel and wear, or what a
    /// motor's current is paid for. Falling water costs nothing.
    pub kwh_h: f64,
    /// Whether a wheel turns it, which wears as the recipe's tools do.
    pub wheel: bool,
}

impl Default for Power {
    fn default() -> Power {
        Power {
            kw: 0.0,
            kwh_h: 0.0,
            wheel: true,
        }
    }
}

/// Hours of a household's work a unit of what recipe `r` makes costs it by that recipe: the hours
/// of every hand at it, a session's own work among them; the wear of the tools it is worked with,
/// at their cost; and what it takes, fuel by the unit and by the session included, at `price`
/// (hours a unit of a good). Its power costs what [`Power`] says a kilowatt-hour does (falling water
/// nothing but the wear of the wheel it turns), and the hours it takes to turn a unit where there is
/// little of it. A
/// tool it can put no figure on, having come by it some other way than making it, is worn for
/// nothing. `None` where it can put no figure on something the recipe takes.
pub fn way_h(
    goods: &[crate::params::GoodDef],
    r: &RecipeDef,
    at: WayAt,
    price: &dyn Fn(usize) -> Option<f64>,
) -> Option<f64> {
    let units = at.units.max(1e-9);
    let sessions = if r.max_units > 0.0 {
        (units / r.max_units).ceil().max(1.0)
    } else {
        1.0
    };
    // Someone minds it for as long as its power takes, however little there is to do.
    let turning = if r.kwh_per_unit > 0.0 && at.power.kw > 0.0 {
        units * r.kwh_per_unit / at.power.kw
    } else {
        0.0
    };
    let speed = at.speed.max(1e-6);
    let work = (units * r.unit_h / speed).max(turning) + sessions * r.session_h / speed;
    let mut hours = work * at.crew.max(1.0);
    for &(g, a) in &r.inputs {
        hours += units * a * price(g)?;
    }
    for &(g, a) in &r.session_inputs {
        hours += sessions * a * price(g)?;
    }
    hours += units * r.kwh_per_unit * at.power.kwh_h;
    for &t in &r.tools {
        let life = goods.get(t)?.tool.as_ref()?.life_h;
        // A wheel's place that something else fills wears no wheel.
        let place = r.kwh_per_unit > 0.0 && goods[t].power.is_some();
        if life > 0.0 && (at.power.wheel || !place) {
            hours += work / life * price(t).unwrap_or(0.0);
        }
    }
    Some(hours / (units * at.per).max(1e-9))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::params::{Eaten, GoodDef, GoodUse, RecipeDef, SkillDef, ToolDef};

    fn good(id: &str, purpose: GoodUse, tool: Option<f64>) -> GoodDef {
        GoodDef {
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
            kcal_per_kg: 0.0,
            half_life_days: 0.0,
            sheltered_half_life_days: 0.0,
            eaten: Eaten::Never,
            cook_wood_kg: 0.0,
            shared: false,
            reserve_for: None,
            tool: tool.map(|life_h| ToolDef {
                life_h,
                per_worker: 1.0,
                fixed: false,
                serves: None,
                crew: 1,
                scrap: None,
            }),
            timber: None,
            store: None,
            fire: None,
        }
    }

    /// Flint (0), wood (1), a sickle (2) made from them by knapping (skill 0), and an axe (3)
    /// that nobody can make.
    fn catalog() -> Catalog {
        Catalog {
            goods: vec![
                good("flint", GoodUse::Material, None),
                good("wood", GoodUse::Material, None),
                good("sickle", GoodUse::Tool, Some(100.0)),
                good("axe", GoodUse::Tool, Some(200.0)),
            ],
            recipes: vec![RecipeDef {
                elapsed_days: 0.0,
                kwh_per_unit: 0.0,
                id: "make_sickle".into(),
                name: "Make a sickle".into(),
                inputs: vec![(0, 0.3), (1, 0.5)],
                outputs: vec![(2, 1.0)],
                session_inputs: Vec::new(),
                unit_h: 3.0,
                session_h: 0.0,
                max_units: 1.0,
                tools: Vec::new(),
                skill: Some(0),
                technique: None,
            }],
            skills: vec![SkillDef {
                id: "knapping".into(),
                name: "Knapping".into(),
                t80_h: 1000.0,
                speed: vec![(0.0, 0.5), (1.0, 1.5)],
                quality: vec![(0.0, 0.5), (1.0, 1.5)],
                founder_level: [0.2, 0.6],
            }],
            ..Catalog::default()
        }
    }

    #[test]
    fn a_unit_made_at_a_machine_costs_every_hand_of_its_crew() {
        // Breadth-first slice B11a: iron (1) from ore (0) at a furnace (2) of 1,000 hours that wants
        // four hands together, half an hour of the furnace a kilogram.
        let mut furnace = good("furnace", GoodUse::Tool, Some(1000.0));
        let tool = furnace.tool.as_mut().expect("a tool");
        (tool.fixed, tool.crew) = (true, 4);
        let mut c = catalog();
        c.goods = vec![
            good("ore", GoodUse::Material, None),
            good("iron", GoodUse::Material, None),
            furnace,
        ];
        let r = &mut c.recipes[0];
        (r.inputs, r.outputs, r.tools) = (vec![(0, 2.0)], vec![(1, 1.0)], vec![2]);
        (r.unit_h, r.max_units, r.skill) = (0.5, 0.0, None);
        let had = [Some(0.25), None, Some(200.0)];
        let costs = own_costs(&c, &|_| Some(0.5), &had, &[]);
        // Two hours of four hands, half an hour of ore, and half a furnace-hour's wear, once.
        let due = 4.0 * 0.5 + 2.0 * 0.25 + 0.5 / 1000.0 * 200.0;
        let iron = costs[1].expect("a way to it");
        assert!((iron - due).abs() < 1e-9, "{iron}, not {due}");
        assert!((hands_h(&c.goods, &c.recipes[0]) - 2.0).abs() < 1e-12);
        // The sum by which ways are weighed says the same.
        let at = WayAt {
            units: 1.0,
            per: 1.0,
            speed: 1.0,
            crew: f64::from(crate::make::crew_of(&c.goods, &c.recipes[0])),
            power: Power::default(),
        };
        let way = way_h(&c.goods, &c.recipes[0], at, &|g| costs[g]).expect("a figure");
        assert!((way - iron).abs() < 1e-9, "{way} against {iron}");
        // One hand alone costs what it did.
        let tool = c.goods[2].tool.as_mut().expect("a tool");
        tool.crew = 1;
        let alone = own_costs(&c, &|_| Some(0.5), &had, &[])[1].expect("a way to it");
        assert!((alone - (due - 1.5)).abs() < 1e-9, "{alone}");
    }

    #[test]
    fn a_skilled_household_makes_a_tool_for_fewer_hours() {
        let c = catalog();
        let gathered = vec![Some(2.0), Some(0.5), None, None];
        let novice = own_costs(&c, &|_| Some(0.0), &gathered, &[]);
        let master = own_costs(&c, &|_| Some(1.0), &gathered, &[]);
        // Materials: 0.3 kg of flint at 2 h/kg and 0.5 kg of wood at 0.5 h/kg, 0.85 h.
        // A novice works 3 / 0.5 = 6 h and makes half a standard sickle: 13.7 h a sickle.
        let n = novice[2].expect("a novice can make one");
        assert!((n - (6.0 + 0.85) / 0.5).abs() < 1e-9, "{n}");
        // A master works 2 h and makes 1.5 standard sickles: 1.9 h a sickle.
        let m = master[2].expect("so can a master");
        assert!((m - (2.0 + 0.85) / 1.5).abs() < 1e-9, "{m}");
        // What nobody can make or find has no cost: it can only be had from someone else.
        assert_eq!(novice[3], None);
        // Without flint to be found, no sickle either.
        let none = own_costs(&c, &|_| Some(1.0), &[None, Some(0.5), None, None], &[]);
        assert_eq!(none[2], None);
        // Nor when nobody in the household knows how to make one (ADR-0008 §1).
        let unknown = own_costs(&c, &|_| None, &gathered, &[]);
        assert_eq!(unknown[2], None);
    }

    #[test]
    fn a_way_costs_its_hands_fuel_and_wear_and_a_small_batch_pays_its_firing_alone() {
        let c = catalog();
        // A firing for the sickle (2) as its tool, of 100 hours' life: 2 h and 6 kg of wood a
        // session of at most 4 units, half an hour and 0.5 kg of flint a unit.
        let r = RecipeDef {
            unit_h: 0.5,
            session_h: 2.0,
            max_units: 4.0,
            inputs: vec![(0, 0.5)],
            session_inputs: vec![(1, 6.0)],
            tools: vec![2],
            ..c.recipes[0].clone()
        };
        let price = |g: usize| [Some(2.0), Some(0.5), Some(10.0), None][g];
        let at = |units: f64, crew: f64| WayAt {
            units,
            per: 1.0,
            speed: 1.0,
            crew,
            power: Power::default(),
        };
        let h = |units, crew| way_h(&c.goods, &r, at(units, crew), &price).expect("a figure");
        // Four units: 4 h at it, 2 kg of flint (4 h), 6 kg of wood (3 h) and 0.4 h of wear.
        assert!((h(4.0, 1.0) - (4.0 + 4.0 + 3.0 + 0.4) / 4.0).abs() < 1e-9);
        // One unit pays the firing alone, and five pay a second.
        assert!((h(1.0, 1.0) - (2.5 + 1.0 + 3.0 + 0.25)).abs() < 1e-9);
        assert!((h(5.0, 1.0) - (6.5 + 5.0 + 6.0 + 0.65) / 5.0).abs() < 1e-9);
        // Every hand's hours count, though the tool wears by the hour once.
        assert!((h(4.0, 3.0) - (12.0 + 4.0 + 3.0 + 0.4) / 4.0).abs() < 1e-9);
        // A tool with no figure is worn for nothing; of a way that takes what has none, nothing
        // can be said.
        let axe = RecipeDef {
            tools: vec![3],
            ..r.clone()
        };
        let worn = way_h(&c.goods, &axe, at(4.0, 1.0), &price).expect("a figure");
        assert!((worn - (4.0 + 4.0 + 3.0) / 4.0).abs() < 1e-9);
        let takes = RecipeDef {
            inputs: vec![(3, 0.1)],
            ..r.clone()
        };
        assert_eq!(way_h(&c.goods, &takes, at(4.0, 1.0), &price), None);
        // Turned by power: with plenty it costs its hands' hours; with little, the hours its
        // power takes (four units at 0.5 kWh over a quarter kilowatt, 8 h, for the hands' 2 h).
        let turned = RecipeDef {
            kwh_per_unit: 0.5,
            ..r.clone()
        };
        let by = |kw: f64| {
            let power = Power {
                kw,
                ..Power::default()
            };
            let at = WayAt {
                power,
                ..at(4.0, 1.0)
            };
            way_h(&c.goods, &turned, at, &price).expect("a figure")
        };
        assert!((by(10.0) - h(4.0, 1.0)).abs() < 1e-9);
        assert!((by(0.25) - (10.0 + 4.0 + 3.0 + 1.0) / 4.0).abs() < 1e-9);
        // An engine's kilowatt-hours cost what they burn: two for the four units, at 0.3 h each.
        let engine = WayAt {
            power: Power {
                kw: 10.0,
                kwh_h: 0.3,
                wheel: false,
            },
            ..at(4.0, 1.0)
        };
        let burnt = way_h(&c.goods, &turned, engine, &price).expect("a figure");
        assert!((burnt - h(4.0, 1.0) - 2.0 * 0.3 / 4.0).abs() < 1e-9);
    }

    #[test]
    fn grain_costs_the_field_work_over_a_cautious_yield_less_the_seed() {
        let crop = CropParams {
            id: "emmer".into(),
            name: "Emmer".into(),
            good: 0,
            seed_good: 1,
            seed_kg_per_ha: 90.0,
            yield_kg_per_ha: 900.0,
            prepare_from_day: 59,
            sow_from_day: 80,
            sow_until_day: 125,
            late_sowing_loss_per_day: 0.005,
            grow_days: 120,
            standing_loss_per_day: 0.02,
            left_share: 0.0,
            untended_loss: 0.4,
            break_h_per_ha: 1000.0,
            prepare_h_per_ha: 300.0,
            sow_h_per_ha: 120.0,
            tend_h_per_ha: 200.0,
            reap_h_per_ha: 280.0,
            thresh_h_per_kg: 0.1,
            straw: None,
            kc: [0.4, 1.15, 0.4],
            kc_days: [30, 30, 40, 20],
            ky: 1.15,
            grain_n: 0.020,
            straw_n: 0.006,
            crop_n: 0.035,
            fixed_n: 0.0,
        };
        let ripe = i64::from(crop.sow_from_day) + i64::from(crop.grow_days);
        let costs = grown_costs(std::slice::from_ref(&crop), 3, 0.8, ripe, &|_| 0.0);
        let h = 900.0 / (900.0 * 0.8 - 90.0) + 0.1;
        assert!((costs[0].expect("grain") - h).abs() < 1e-9);
        assert_eq!(costs[0], costs[1], "seed is grain");
        assert_eq!(costs[2], None);
        // Kept in store, it costs what was lost meanwhile: half a half-life after the harvest,
        // √2 as much; a year on, as it ripens again, as little as ever.
        let half = |_: usize| 200.0;
        let kept = grown_costs(std::slice::from_ref(&crop), 3, 0.8, ripe + 100, &half);
        assert!((kept[0].expect("grain") - h * 2f64.sqrt()).abs() < 1e-9);
        let again = grown_costs(&[crop], 3, 0.8, ripe + DAYS_PER_YEAR, &half);
        assert!((again[0].expect("grain") - h).abs() < 1e-9);
    }
}
