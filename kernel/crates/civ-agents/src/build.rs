//! Building (plan §7 M1; ADR-0004 §2–3, ADR-0009): the home a household designs for itself and
//! the storehouse it would build beside it, the ground it claims for them, the work and materials
//! still needed, and how pressing that work is. Whether anyone builds, and when, is decided like
//! every other activity ([`crate::decide`]); nothing here makes anyone build.

use std::f64::consts::TAU;

use civ_core::time::DAYS_PER_YEAR;
use civ_grammar::{
    BuildingSpec, Footprint, HUT_VERSION, PARAMS, ProgramRules, Stage, StageNeeds, TURN, expand,
    frame_materials, frame_params, hut_params,
};
use civ_land::{Building, Land, RectCm};
use civ_world::nav::NavGrid;
use civ_world::{WATER_LAND, WorldMap};

use crate::params::{BuildingDef, GoodDef, GoodUse};
use crate::person::Keeping;

/// Least distance between a plot and another plot or a field, centimetres: room to walk between
/// them (a tuning value; the research gives no spacing).
pub const PLOT_GAP_CM: i32 = 100;
/// Least distance between a plot and the settlement's hearth, metres (a tuning value).
const HEARTH_GAP_M: f64 = 4.0;
/// Hours a household reckons each load of building material takes to cut and carry home: about
/// an hour's work and the walk there and back (a tuning value).
pub const HAUL_H_PER_LOAD: f64 = 1.5;
/// Share of its working hours a farming household reckons it can spare for building when it
/// weighs how pressing its roof is (a tuning value: fields, food, water and firewood take the
/// rest).
pub const BUILD_LABOUR_SHARE: f64 = 0.5;
/// Share of what a household could spare, in hours of its own work, that it puts into a larger
/// home than its members need: with goods in store it need not work for, it can give more time to
/// building (research 08-14 §2.3: households meet consumption and keep reserves before they
/// invest; §3.7 proposes 0.10, 0.30 and 0.60 as the share of discretionary resources offered to
/// feasible investments, to be varied. The middle one; a tuning value).
pub const HOUSE_INVESTMENT_SHARE: f64 = 0.3;
/// Share of the building time a household can give before its roof deadline
/// ([`BUILD_LABOUR_SHARE`]) that a larger home may take in all: nobody designs a hut it would have
/// to work at every spare hour to roof in time (a tuning value).
pub const HOUSE_TIME_SHARE: f64 = 0.5;
/// Floor area a new home must add to the home a household has before it builds again, a share
/// of the floor it has: nobody pulls down a sound home for a little more room (a tuning value;
/// research 10-06 gives none).
pub const REBUILD_GAIN: f64 = 0.25;
/// Step between the rings of points tried when a home's own ground is not clear, metres.
const SEARCH_STEP_M: f64 = 2.0;
/// Most shapes on less ground a household weighs beside the one it would build, each with the
/// ground it would take (M8d slice CZ; a bound on the search, not a behaviour).
pub const COMPACT_SHAPES: usize = 2;
/// Points tried on each ring.
const SEARCH_DIRECTIONS: usize = 16;

/// How far beyond a home site search's farthest point its plots are looked for at once, metres:
/// more than a plot reaches from its point (a plot reaching farther is checked against every
/// field and plot, so the answer is the same either way).
const SEARCH_MARGIN_M: f64 = 40.0;

fn cm(m: f64) -> i32 {
    (m * 100.0).round() as i32
}

/// The direction from `from` to `to` in 1/65,536 of a turn from east toward south; east when they
/// are the same point.
fn direction(from: (f32, f32), to: (f32, f32)) -> i32 {
    let (dx, dy) = (f64::from(to.0 - from.0), f64::from(to.1 - from.1));
    if dx == 0.0 && dy == 0.0 {
        return 0;
    }
    ((dy.atan2(dx) / TAU * TURN).round() as i32).rem_euclid(TURN as i32)
}

/// The hut a household designs standing at `at` (metres), its wall line `radius` centimetres from
/// the centre ([`HutRules::radius_for`] for the floor its members need, or
/// [`radius_within`]), built to the hut program `def`'s usual wall height and pitch, its door
/// toward `toward` (the settlement's hearth), or facing east when there is none.
///
/// [`HutRules::radius_for`]: civ_grammar::HutRules::radius_for
pub fn design(
    def: &BuildingDef,
    goods: &[GoodDef],
    radius: i32,
    at: (f32, f32),
    toward: Option<(f32, f32)>,
) -> BuildingSpec {
    let mut params = [0; PARAMS];
    params[hut_params::EAVE_CM] = def.eave_cm;
    params[hut_params::PITCH_CENTIDEG] = def.pitch_centideg;
    params[hut_params::DOOR_DIR] = toward.map_or(0, |t| direction(at, t));
    BuildingSpec {
        program: def.id.clone(),
        version: HUT_VERSION,
        footprint: Footprint::Round {
            x: cm(f64::from(at.0)),
            y: cm(f64::from(at.1)),
            radius,
        },
        storeys: 1,
        params,
        materials: def
            .materials
            .iter()
            .map(|&g| goods.get(g).map_or_else(String::new, |g| g.id.clone()))
            .collect(),
        style_seed: 0,
    }
}

/// The centre of a building, metres.
pub fn centre_m(spec: &BuildingSpec) -> (f32, f32) {
    let (x, y) = spec.footprint.centre();
    ((f64::from(x) / 100.0) as f32, (f64::from(y) / 100.0) as f32)
}

/// Floor area of a building over every level, square metres, from its design alone (what its
/// expansion gives: a hut's circle, a frame's storeys and lofts, each to its wall lines).
pub fn floor_m2(spec: &BuildingSpec) -> f64 {
    match spec.footprint {
        Footprint::Round { radius, .. } => {
            std::f64::consts::PI * f64::from(radius) * f64::from(radius) * 1e-4
        }
        Footprint::Rect { length, width, .. } => {
            let bays = spec.params[frame_params::BAYS].max(1);
            let lofts = spec.params[frame_params::LOFT_BAYS].count_ones() as f64;
            let storey = f64::from(length) * f64::from(width);
            let bay = storey / f64::from(bays);
            (storey * f64::from(spec.storeys) + bay * lofts) * 1e-4
        }
    }
}

/// The ground a building's roof covers, which its household claims as its plot: the box round
/// the roof's edge (a hut's overhang is its program's; a frame's, its spec's).
pub fn plot_rect(spec: &BuildingSpec, def: &BuildingDef) -> RectCm {
    let roof = match spec.footprint {
        Footprint::Round { x, y, radius } => Footprint::Round {
            x,
            y,
            radius: radius + def.hut().map_or(0, |h| h.roof_overhang_cm.max(0)),
        },
        Footprint::Rect {
            x,
            y,
            length,
            width,
            angle,
        } => {
            let o = spec.params[frame_params::OVERHANG_CM].max(0);
            Footprint::Rect {
                x,
                y,
                length: length + 2 * o,
                width: width + 2 * o,
                angle,
            }
        }
    };
    let (x, y) = spec.footprint.centre();
    let [x0, y0, x1, y1] = roof.bounds().unwrap_or([x, y, x, y]);
    RectCm {
        x: x0,
        y: y0,
        w: x1 - x0,
        h: y1 - y0,
    }
}

/// Whether ground can be claimed as a plot: inside the map, every cell under it dry walkable
/// land, and clear of every field, plot, pit, spoil heap and well.
pub fn plot_clear(land: &Land, map: &WorldMap, nav: &NavGrid, rect: &RectCm) -> bool {
    ground_clear(land, map, nav, rect, true)
}

/// Whether `rect` is clear as [`plot_clear`] asks, fields aside: the ground a plan that takes or
/// pays for the fields under it may lay over (M8c slice CU, fifth part).
pub fn clear_but_fields(land: &Land, map: &WorldMap, nav: &NavGrid, rect: &RectCm) -> bool {
    ground_clear(land, map, nav, rect, false)
}

/// The fields, plots, and pits and heaps that could lie within [`PLOT_GAP_CM`] of a rectangle
/// inside `within`, gathered once for a search that tries many rectangles about one place (M9b
/// slice DJ). A rectangle inside `within` is clear of the world's exactly when it is clear of
/// these; one reaching outside it is checked against them all.
struct Nearby<'a> {
    within: RectCm,
    dug: Vec<civ_land::earth::Earthwork>,
    fields: Vec<&'a RectCm>,
    plots: Vec<&'a RectCm>,
}

impl<'a> Nearby<'a> {
    fn of(land: &'a Land, within: RectCm) -> Self {
        Nearby {
            dug: land
                .earthworks
                .iter()
                .filter(|w| w.rect.near(&within, PLOT_GAP_CM))
                .copied()
                .collect(),
            fields: land
                .fields
                .iter()
                .filter(|f| keeps_ground(f) && f.rect.near(&within, PLOT_GAP_CM))
                .map(|f| &f.rect)
                .collect(),
            plots: land
                .plots
                .iter()
                .filter(|p| p.rect.near(&within, PLOT_GAP_CM))
                .map(|p| &p.rect)
                .collect(),
            within,
        }
    }

    fn covers(&self, rect: &RectCm) -> bool {
        rect.x >= self.within.x
            && rect.y >= self.within.y
            && rect.x + rect.w <= self.within.x + self.within.w
            && rect.y + rect.h <= self.within.y + self.within.h
    }
}

/// Whether a field keeps its ground from building: a field a plan reserved that lies idle keeps
/// none (M8c slice CU, fifth part).
pub(crate) fn keeps_ground(f: &civ_land::Field) -> bool {
    !(f.reserved.is_some() && f.lies_idle())
}

/// Whether `rect` is clear of water, works, wells, tips' ground, plots and (with `fields`) fields;
/// a field a plan reserved that lies idle keeps no ground (M8c slice CU, fifth part).
fn ground_clear(land: &Land, map: &WorldMap, nav: &NavGrid, rect: &RectCm, fields: bool) -> bool {
    ground_clear_near(land, map, nav, rect, fields, None)
}

/// [`ground_clear`], looking among `nearby`'s fields and plots when they cover `rect`.
fn ground_clear_near(
    land: &Land,
    map: &WorldMap,
    nav: &NavGrid,
    rect: &RectCm,
    fields: bool,
    nearby: Option<&Nearby>,
) -> bool {
    let cell_cm = cm(f64::from(map.cell_size_m)).max(1);
    let (map_w, map_h) = (map.width as i32 * cell_cm, map.height as i32 * cell_cm);
    if rect.w <= 0
        || rect.h <= 0
        || rect.x < 0
        || rect.y < 0
        || rect.x + rect.w > map_w
        || rect.y + rect.h > map_h
    {
        return false;
    }
    let nearby = nearby.filter(|n| n.covers(rect));
    let works = nearby.map_or(land.earthworks.as_slice(), |n| &n.dug);
    debug_assert_eq!(
        civ_land::earth::dug_near(works, rect, PLOT_GAP_CM),
        civ_land::earth::dug_near(&land.earthworks, rect, PLOT_GAP_CM),
        "the pits gathered about a home are not those near {rect:?}"
    );
    let taken = match nearby {
        Some(n) => {
            (fields && n.fields.iter().any(|f| f.near(rect, PLOT_GAP_CM)))
                || n.plots.iter().any(|p| p.near(rect, PLOT_GAP_CM))
        }
        None => {
            (fields
                && land
                    .fields
                    .iter()
                    .any(|f| keeps_ground(f) && f.rect.near(rect, PLOT_GAP_CM)))
                || land.plots.iter().any(|p| p.rect.near(rect, PLOT_GAP_CM))
        }
    };
    if taken
        || civ_land::earth::dug_near(works, rect, PLOT_GAP_CM)
        || land.wells.near(rect, PLOT_GAP_CM)
        || land.tips.near(rect, PLOT_GAP_CM)
    {
        return false;
    }
    let w = map.width as usize;
    let (x0, y0) = (rect.x / cell_cm, rect.y / cell_cm);
    let (x1, y1) = (
        (rect.x + rect.w - 1) / cell_cm,
        (rect.y + rect.h - 1) / cell_cm,
    );
    (y0..=y1).all(|y| {
        (x0..=x1).all(|x| {
            let c = y as usize * w + x as usize;
            map.water[c] == WATER_LAND && nav.walkable(c)
        })
    })
}

/// Where a household builds: the hut `design_at` designs at its home if the ground it needs there
/// is clear and level enough to build on as it is, otherwise at the nearest such point found
/// stepping outward from home (away from the hearth first) no farther than `max_m`. When all the
/// clear ground within that would have to be levelled, the plot that needs least, the nearest
/// among equals: `levelling` says how much a plot's ground needs (0 for none; ADR-0010 §2), or
/// `None` for ground too steep to build on. Never on the hearth. `design_at` returns `None` for a
/// point the household would not build on (out of reach). `None` if no ground is clear.
#[allow(clippy::too_many_arguments)]
pub fn home_site(
    land: &Land,
    map: &WorldMap,
    nav: &NavGrid,
    def: &BuildingDef,
    design_at: &dyn Fn((f32, f32)) -> Option<BuildingSpec>,
    home: (f32, f32),
    hearth: Option<(f32, f32)>,
    max_m: f64,
    levelling: &dyn Fn(&RectCm) -> Option<f64>,
) -> Option<BuildingSpec> {
    home_site_above(
        land,
        map,
        nav,
        def,
        design_at,
        home,
        hearth,
        max_m,
        levelling,
        &|_| false,
    )
}

/// Where a household builds, as [`home_site`] finds it, keeping above the water its people
/// remember (ADR-0022 §8, amended 2026-12-18): `under` says whether a building would stand where
/// a flood they remember would stand over its floor. Ground above it is taken before ground under
/// it, level or not: the first plot clear, level and above it; else, of the clear plots, one
/// above it before one under it, and among those the one that needs least levelling, the nearest
/// among equals. Ground under it is built on when no clear ground within `max_m` is above it
/// (research 10-01 §3: hazard exposure enters the choice beside the rest; it is not forbidden).
#[allow(clippy::too_many_arguments)]
pub fn home_site_above(
    land: &Land,
    map: &WorldMap,
    nav: &NavGrid,
    def: &BuildingDef,
    design_at: &dyn Fn((f32, f32)) -> Option<BuildingSpec>,
    home: (f32, f32),
    hearth: Option<(f32, f32)>,
    max_m: f64,
    levelling: &dyn Fn(&RectCm) -> Option<f64>,
    under: &dyn Fn(&BuildingSpec) -> bool,
) -> Option<BuildingSpec> {
    let away = hearth.map_or(0.0, |h| {
        f64::from(home.1 - h.1).atan2(f64::from(home.0 - h.0))
    });
    let clear_of_hearth = |rect: &RectCm| {
        hearth.is_none_or(|(hx, hy)| {
            let (x, y) = (cm(f64::from(hx)), cm(f64::from(hy)));
            let dx = (rect.x - x).max(x - (rect.x + rect.w)).max(0);
            let dy = (rect.y - y).max(y - (rect.y + rect.h)).max(0);
            f64::from(dx).hypot(f64::from(dy)) >= HEARTH_GAP_M * 100.0
        })
    };
    let rings = (max_m / SEARCH_STEP_M).floor().max(0.0) as usize;
    let around = (1..=rings).flat_map(|ring| {
        let d = ring as f64 * SEARCH_STEP_M;
        (0..SEARCH_DIRECTIONS).map(move |k| {
            // Either side of the direction away from the hearth in turn: 0, +1, -1, +2, ...
            let side = k.div_ceil(2) as f64 * if k % 2 == 1 { 1.0 } else { -1.0 };
            let a = away + side * TAU / SEARCH_DIRECTIONS as f64;
            (home.0 + (d * a.cos()) as f32, home.1 + (d * a.sin()) as f32)
        })
    });
    // Every point tried lies within `max_m` of home; a plot about it within a margin more.
    let reach = cm(max_m + SEARCH_MARGIN_M);
    let (hx, hy) = (cm(f64::from(home.0)), cm(f64::from(home.1)));
    let nearby = Nearby::of(
        land,
        RectCm {
            x: hx - reach,
            y: hy - reach,
            w: 2 * reach,
            h: 2 * reach,
        },
    );
    // The plot to take if no plot is level and above the remembered water: whether it is under
    // that water, and the levelling it needs.
    let mut least: Option<((bool, f64), BuildingSpec)> = None;
    for at in std::iter::once(home).chain(around) {
        let Some(spec) = design_at(at) else {
            continue;
        };
        let rect = plot_rect(&spec, def);
        if !(clear_of_hearth(&rect)
            && ground_clear_near(land, map, nav, &rect, true, Some(&nearby)))
        {
            continue;
        }
        let Some(need) = levelling(&rect) else {
            continue;
        };
        let wet = under(&spec);
        if need <= 0.0 && !wet {
            return Some(spec);
        }
        let better = least
            .as_ref()
            .is_none_or(|&((w, l), _)| (w && !wet) || (w == wet && need < l));
        if better {
            least = Some(((wet, need), spec));
        }
    }
    least.map(|(_, spec)| spec)
}

/// What each construction stage of the building `spec` designs needs; `None` if the design does not
/// expand under `def`'s rules.
pub fn stage_needs(spec: &BuildingSpec, def: &BuildingDef) -> Option<Vec<StageNeeds>> {
    expand(spec, &def.rules).ok().map(|e| e.stages)
}

/// Hours of work the building `spec` designs takes in all: building it through every stage and
/// bringing what it is built of, `carry_kg` a load ([`HAUL_H_PER_LOAD`]). `None` if the design
/// does not expand under `def`'s rules.
pub fn building_hours(spec: &BuildingSpec, def: &BuildingDef, carry_kg: f64) -> Option<f64> {
    let e = expand(spec, &def.rules).ok()?;
    let loads = e.total_materials_kg().iter().sum::<f64>() / carry_kg.max(1e-6);
    Some(e.total_labour_h() + loads * HAUL_H_PER_LOAD)
}

/// The wall-line radius of the hut a household of `residents` designs, centimetres: the floor its
/// members need ([`HutRules::radius_for`]), made larger a decimetre at a time, up to the largest
/// the rules allow, while the extra work stays within `budget_h` hours (what the household puts
/// into its home of the goods it could spare, [`HOUSE_INVESTMENT_SHARE`]) and the whole hut
/// within `time_h` hours (the share of the building time it can give before its roof deadline
/// that a home may take, [`HOUSE_TIME_SHARE`]). Never smaller than its members need; `None` if
/// `def` is not a hut program.
///
/// [`HutRules::radius_for`]: civ_grammar::HutRules::radius_for
pub fn radius_within(
    def: &BuildingDef,
    goods: &[GoodDef],
    residents: usize,
    carry_kg: f64,
    budget_h: f64,
    time_h: f64,
) -> Option<i32> {
    let hut = def.hut()?;
    let need = hut.radius_for(residents);
    let mut spec = design(def, goods, need, (0.0, 0.0), None);
    let hours = |spec: &BuildingSpec| building_hours(spec, def, carry_kg);
    let Some(base) = hours(&spec) else {
        return Some(need);
    };
    let mut best = need;
    while best + 10 <= hut.radius_cm.1 {
        spec.footprint = Footprint::Round {
            x: 0,
            y: 0,
            radius: best + 10,
        };
        match hours(&spec) {
            Some(h) if h - base <= budget_h && h <= time_h => best += 10,
            _ => break,
        }
    }
    Some(best)
}

/// The wall-line radius of the new home a household of `residents` living in a hut of radius
/// `current` would build, centimetres, if any: the largest whose work its means pay for in all
/// (`budget_h` hours: while it has a home, all of a new one is beyond its needs) and that takes
/// no more than `time_h` hours, among those at least [`REBUILD_GAIN`] larger in floor area than
/// the home it has and as large as its members need. `None` when it cannot afford the least of
/// them, or `def` is not a hut program.
pub fn rebuild_radius(
    def: &BuildingDef,
    goods: &[GoodDef],
    residents: usize,
    current: i32,
    carry_kg: f64,
    budget_h: f64,
    time_h: f64,
) -> Option<i32> {
    let hut = def.hut()?;
    let larger =
        (f64::from(current.max(0)) * (1.0 + REBUILD_GAIN).sqrt() / 10.0).ceil() as i32 * 10;
    let mut r = larger.max(hut.radius_for(residents));
    let mut spec = design(def, goods, r, (0.0, 0.0), None);
    let mut best = None;
    while r <= hut.radius_cm.1 {
        spec.footprint = Footprint::Round {
            x: 0,
            y: 0,
            radius: r,
        };
        match building_hours(&spec, def, carry_kg) {
            Some(h) if h <= budget_h && h <= time_h => best = Some(r),
            _ => break,
        }
        r += 10;
    }
    best
}

/// The shape a building of a program takes (ADR-0009 §1): how large a hut is, or how many bays,
/// storeys and lofts a frame building has (its other sizes are the program's
/// [`FrameDesign`](crate::params::FrameDesign)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Shape {
    /// A hut whose wall line is `radius` centimetres from its centre.
    Round {
        /// Radius of the wall line, centimetres.
        radius: i32,
    },
    /// A frame building of `bays` bays and `storeys` storeys, with lofts over its first `lofts`
    /// bays from the end its length runs from.
    Bays {
        /// Bays.
        bays: i32,
        /// Storeys.
        storeys: u8,
        /// Bays floored as lofts.
        lofts: i32,
    },
}

/// What a shape of a program gives and costs. Neither depends on where it stands or which way it
/// faces, so each program's shapes are expanded once, when the content is compiled.
#[derive(Clone, Debug, PartialEq)]
pub struct ShapeCost {
    /// The shape.
    pub shape: Shape,
    /// Person-hours of a capable adult to build it, every stage.
    pub labour_h: f64,
    /// Kilograms of every material it is built of.
    pub materials_kg: f64,
    /// Floor area over every level, square metres.
    pub floor_m2: f64,
    /// Living floor, square metres.
    pub living_m2: f64,
    /// Living floor of each storey, the first's first, square metres (ADR-0042 §1: who climbs).
    pub living_by_storey: Vec<f64>,
    /// Goods it holds under its roof, kilograms.
    pub storage_kg: f64,
    /// The same by kind of room: raised floors, lofts, other floors ([`civ_grammar::storage`]).
    pub room_kg: [f64; 3],
    /// Places to work at a craft.
    pub work_places: u32,
}

impl ShapeCost {
    /// Hours of work it takes in all: building it and bringing what it is built of, `carry_kg` a
    /// load ([`HAUL_H_PER_LOAD`]).
    pub fn hours(&self, carry_kg: f64) -> f64 {
        self.labour_h + self.materials_kg / carry_kg.max(1e-6) * HAUL_H_PER_LOAD
    }
}

/// Plot `plot` (its id and rectangle) of `household`, claimed at `now`: when its ground drops more
/// than `lev`'s threshold across it, a platform is begun to level it, cut and filled to the level
/// at which its earth balances (ADR-0010 §2). The hours its levelling takes, which the building's
/// first stage takes on; 0 for ground level enough to build on as it is.
pub fn level_plot(
    land: &mut civ_land::Land,
    map: &civ_world::WorldMap,
    ids: &mut civ_core::IdAllocator,
    lev: &crate::params::Levelling,
    (plot, rect): (civ_core::PermanentId, civ_land::RectCm),
    household: civ_core::PermanentId,
    now: civ_core::SimTime,
) -> f64 {
    use civ_land::earth;
    let bed = |x: f64, y: f64| earth::bed_height(map, (x, y));
    if earth::drop_across(&rect, &bed) <= lev.from_m {
        return 0.0;
    }
    let Some(level) = earth::platform_level(&rect, lev.side_run, &bed) else {
        return 0.0;
    };
    let level_cm = (level * 100.0).round() as i32;
    let shaped = earth::shape_platform(
        &rect,
        f64::from(level_cm) / 100.0,
        lev.side_run,
        1.0,
        &bed,
        &mut |_, _, _, _| {},
    );
    let work = earth::Earthwork {
        id: ids.allocate(),
        kind: earth::EarthKind::Platform,
        rect,
        level_cm,
        side_run_cm: (lev.side_run * 100.0).round().clamp(1.0, 65_535.0) as u16,
        plot: Some(plot),
        deposit: None,
        heap: None,
        household,
        cut_m3: shaped.cut_m3 as f32,
        done: 0.0,
        version: earth::EARTH_VERSION,
        begun: now,
    };
    land.earthworks.push(work);
    f64::from(work.cut_m3) * lev.h_per_m3
}

/// The design of a building of program `def` in shape `shape` standing at `at` (metres), its
/// door toward `toward` (the settlement's hearth), or facing east when there is none. A hut is
/// built to the program's usual wall height and pitch; a frame building to its usual sizes, its
/// door in the middle of the long wall that faces `toward` and its lofts from the back. `None`
/// when the shape is not the program's kind.
pub fn design_shape(
    def: &BuildingDef,
    goods: &[GoodDef],
    shape: Shape,
    at: (f32, f32),
    toward: Option<(f32, f32)>,
) -> Option<BuildingSpec> {
    design_cautious(def, goods, shape, at, toward, 1.0, None, None)
}

/// What the builder considers about fire resistance when designing a frame building (ADR-0022 §7).
#[derive(Clone, Copy, Debug, Default)]
pub struct FireDesign {
    /// Fire caution for thatch covering.
    pub caution_thatch: f64,
    /// Fire caution for wattle walls.
    pub caution_wattle: f64,
    /// Whether someone in the household knows rubble walling.
    pub knows_rubble: bool,
    /// Whether someone in the household knows mud brick.
    pub knows_mud_brick: bool,
    /// Whether someone in the household knows firing (kiln firing).
    pub knows_firing: bool,
    /// Whether someone in the household knows lime burning.
    pub knows_lime: bool,
    /// Whether someone in the household knows the technique that opens each of the program's
    /// version 3 systems: a trussed roof, storeyed posts and wall ties (ADR-0031 §2), version 4's
    /// steel skeleton (ADR-0037 §3) and version 5's concrete frame.
    pub knows_systems: [bool; 5],
}

impl FireDesign {
    /// Whether its builders know how to lay mass walls of kind `kind`: 1 rubble, 2 mud brick,
    /// 3 fired brick in lime (ADR-0022 §10).
    pub fn knows_wall(&self, kind: u8) -> bool {
        match kind {
            1 => self.knows_rubble,
            2 => self.knows_mud_brick,
            3 => self.knows_firing && self.knows_lime,
            _ => false,
        }
    }
}

/// The good a roof that does not burn is laid in.
pub const ROOF_TILE: &str = "core:good/roof_tile";

/// The good each kind of mass wall is laid in, wall kinds 1 to 3: rubble, mud brick and fired
/// brick (ADR-0022 §10).
pub const WALL_GOODS: [&str; 3] = ["core:good/stone", "core:good/mud_brick", "core:good/brick"];

/// What of a fire-wary design is beyond its builders' means (slice B27): they know how to make it,
/// and cannot come by it or would pay more hours for it than it is worth to them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Beyond {
    /// A roof of tile.
    pub tile: bool,
    /// Mass walls of each kind, 1 to 3: rubble, mud brick, fired brick.
    pub walls: [bool; 3],
}

/// Whether building `spec` is charged in the goods it names ([`frame_params::NAMED`], slice B27),
/// not in its program's own as every building begun before that slice is.
pub fn names_its_materials(spec: &BuildingSpec, def: &BuildingDef) -> bool {
    matches!(def.rules, ProgramRules::Frame(_)) && spec.params[frame_params::NAMED] == 1
}

/// What building `spec` of program `def` is made of, slot by slot, by index in `goods`: the goods
/// its design names where it is charged in them ([`names_its_materials`]), else its program's own.
/// Every reader of a building's materials asks this (slice B27): what is held, needed and used in
/// building and mending it, what catches fire or is torn off its roof, and what the pages say. A
/// good that has left the content is its program's.
pub fn materials_of<'a>(
    spec: &BuildingSpec,
    def: &'a BuildingDef,
    goods: &[GoodDef],
) -> std::borrow::Cow<'a, [usize]> {
    if !names_its_materials(spec, def) {
        return std::borrow::Cow::Borrowed(&def.materials);
    }
    std::borrow::Cow::Owned(
        def.materials
            .iter()
            .enumerate()
            .map(|(slot, &own)| {
                let Some(name) = spec.materials.get(slot) else {
                    return own;
                };
                // Most slots are the program's own: only the others are looked for.
                if goods.get(own).is_some_and(|g| g.id == *name) {
                    return own;
                }
                goods.iter().position(|g| g.id == *name).unwrap_or(own)
            })
            .collect(),
    )
}

/// Whether the roof of building `spec` of program `def` is of tile as it is charged
/// ([`materials_of`]).
pub fn tiled(spec: &BuildingSpec, def: &BuildingDef) -> bool {
    names_its_materials(spec, def) && crate::rules::roof_unburnt(spec)
}

/// Names good `id` in material slot `slot` of building `spec`, which is from then on charged in
/// what it names; false, and `spec` as it was, where the content has no such good or the spec no
/// such slot.
pub fn name_material(spec: &mut BuildingSpec, goods: &[GoodDef], slot: u8, id: &str) -> bool {
    let Some(named) = spec
        .materials
        .get_mut(usize::from(slot))
        .filter(|_| goods.iter().any(|g| g.id == id))
    else {
        return false;
    };
    id.clone_into(named);
    spec.params[frame_params::NAMED] = 1;
    true
}

/// Whether frame program `def` is built with a trussed roof: the technique it takes is the one
/// that opens the roof system (slice B21). Its builders know it, as nobody else may build it.
fn trussed(def: &BuildingDef) -> bool {
    def.technique.is_some() && def.technique == def.systems[0]
}

/// Whether frame program `def` of `storeys` storeys stands on storeyed posts, the technique it
/// takes being the one that opens them (slice B21). A single storey has none, nor have mass
/// walls, which the caller looks to.
fn storeyed_posts(def: &BuildingDef, storeys: u8) -> bool {
    storeys > 1 && def.technique.is_some() && def.technique == def.systems[1]
}

/// Building `spec` of frame program `def` made in what is at hand (slice B27): with its program's
/// own covering where `roof`, and with walls of wattle and daub where `walls`, everything else as
/// it was designed. `None` when that changes nothing, or lays out nothing its program allows.
pub fn at_hand(
    spec: &BuildingSpec,
    def: &BuildingDef,
    goods: &[GoodDef],
    roof: bool,
    walls: bool,
) -> Option<BuildingSpec> {
    use frame_params as fp;
    if !names_its_materials(spec, def) {
        return None;
    }
    let own = |slot: u8| {
        def.materials
            .get(usize::from(slot))
            .and_then(|&g| goods.get(g))
            .map(|g| g.id.clone())
    };
    let mut plain = spec.clone();
    if roof {
        let slot = frame_materials::COVERING;
        *plain.materials.get_mut(usize::from(slot))? = own(slot)?;
    }
    if walls && plain.params[fp::WALL_KIND] > 0 {
        let slot = frame_materials::WATTLE;
        *plain.materials.get_mut(usize::from(slot))? = own(slot)?;
        plain.params[fp::WALL_KIND] = 0;
        plain.params[fp::FOOTING] = 0;
        plain.params[fp::TIES] = 0;
        plain.params[fp::WALL_CM] = def.design?.wall_cm;
        plain.params[fp::STOREY_WALL_CM..fp::OPENINGS].fill(0);
        // Its posts carry it again, storeyed ones where the program is built with them.
        if plain.params[fp::POST_SYSTEM] == 0 && storeyed_posts(def, plain.storeys) {
            plain.params[fp::POST_SYSTEM] = 1;
        }
    }
    // One made of its program's own throughout names nothing.
    let differs = (0..plain.materials.len())
        .any(|slot| own(slot as u8).as_deref() != plain.materials.get(slot).map(String::as_str));
    plain.params[fp::NAMED] = i32::from(differs);
    (plain != *spec && expand(&plain, &def.rules).is_ok()).then_some(plain)
}

/// [`design_shape`], by builders who make the members that carry a frame building's load
/// `caution` times as strong as usual after failures they have seen (ADR-0009 §6): a joist's
/// diameter by the cube root of it (bending strength goes as d³), a post's by its fourth root
/// (buckling goes as d⁴), each to the nearest centimetre and no more than the program allows.
/// A hut is built as usual: its rules leave nothing to size. `style`, when given, is the roof
/// pitch, eaves and overhang it is built to ([`crate::style::commission`], within what the program
/// allows; a hut's overhang is its rules'), else the program's usual ones; and from frame version
/// 3 its front: every storey's openings, its ornament, its finish, and symmetry where its bays are
/// odd, so its door is central (M8d slice DD). When `fire` caution
/// is elevated, mass walls and tile roofs are chosen where known techniques permit (ADR-0022 §7, §10).
/// Where its builders know a steel skeleton its program offers, a frame of infill walls is built
/// as one (version 4, ADR-0037 §3) only when that takes fewer hours of work or kilograms of
/// material than the timber design and more of neither, or when it has more storeys than a timber
/// frame may (ADR-0042 §3).
#[allow(clippy::too_many_arguments)]
pub fn design_cautious(
    def: &BuildingDef,
    goods: &[GoodDef],
    shape: Shape,
    at: (f32, f32),
    toward: Option<(f32, f32)>,
    caution: f64,
    style: Option<[i32; crate::params::Taste::TRAITS]>,
    fire: Option<FireDesign>,
) -> Option<BuildingSpec> {
    design_within(
        def,
        goods,
        shape,
        at,
        toward,
        caution,
        style,
        fire,
        Beyond::default(),
    )
}

/// [`design_cautious`], by builders for whom some of what a fire-wary design would be made of is
/// `beyond` their means (slice B27): they build in the best of the rest.
#[allow(clippy::too_many_arguments)]
pub fn design_within(
    def: &BuildingDef,
    goods: &[GoodDef],
    shape: Shape,
    at: (f32, f32),
    toward: Option<(f32, f32)>,
    caution: f64,
    style: Option<[i32; crate::params::Taste::TRAITS]>,
    fire: Option<FireDesign>,
    beyond: Beyond,
) -> Option<BuildingSpec> {
    match (shape, &def.rules) {
        (Shape::Round { radius }, ProgramRules::Hut(_)) => {
            let mut spec = design(def, goods, radius, at, toward);
            if let Some([pitch, eave, ..]) = style {
                spec.params[hut_params::PITCH_CENTIDEG] = pitch;
                spec.params[hut_params::EAVE_CM] = eave;
            }
            Some(spec)
        }
        (
            Shape::Bays {
                bays,
                storeys,
                lofts,
            },
            ProgramRules::Frame(rules),
        ) => {
            use frame_params as fp;
            let d = def.design?;
            let mut params = [0; PARAMS];
            params[fp::EAVE_CM] = def.eave_cm;
            params[fp::PITCH_CENTIDEG] = def.pitch_centideg;
            params[fp::BAYS] = bays;
            params[fp::DOOR] = fp::door(fp::SIDE_RIGHT, bays / 2);
            params[fp::LOFT_BAYS] = (1 << lofts.clamp(0, bays)) - 1;
            // Three storeys or more are reached by a stair (frame version 3).
            if storeys > 2 {
                params[fp::STAIR] = 1;
            }
            let caution = if caution.is_finite() {
                caution.max(1.0)
            } else {
                1.0
            };
            let stronger = |cm: i32, root: f64, most: i32| {
                let sized = (f64::from(cm) * caution.powf(1.0 / root)).round() as i32;
                sized.min(most).max(cm)
            };
            if lofts > 0 || storeys > 1 || d.floor_raise_cm > 0 {
                params[fp::JOIST_CM] = stronger(d.joist_cm, 3.0, rules.joist_cm.1);
            }
            params[fp::FLOOR_RAISE_CM] = d.floor_raise_cm;
            params[fp::OVERHANG_CM] = d.overhang_cm;
            if let Some([pitch, eave, overhang, openings, ornament, finish, symmetry]) = style {
                params[fp::PITCH_CENTIDEG] = pitch;
                params[fp::EAVE_CM] = eave;
                params[fp::OVERHANG_CM] = overhang;
                if civ_grammar::FRAME_DESIGN_VERSION >= 3 {
                    for t in 0..usize::from(storeys.clamp(0, 4)) {
                        params[fp::OPENINGS + t] = openings;
                    }
                    params[fp::ORNAMENT] = ornament;
                    // Lime wash takes someone who knows how to burn lime; daub anyone.
                    params[fp::FINISH] = if finish >= 2 && !fire.is_some_and(|f| f.knows_lime) {
                        1
                    } else {
                        finish
                    };
                    params[fp::SYMMETRY] = if bays % 2 == 1 { symmetry } else { 0 };
                }
            }
            params[fp::POST_CM] = stronger(d.post_cm, 4.0, rules.post_cm.1);
            params[fp::WALL_CM] = d.wall_cm;
            let mut wall_kind = 0;
            let mut footing = 0;
            // Version 3's four slots; a skeleton's fifth is added below.
            let mut materials: Vec<String> = def
                .materials
                .iter()
                .take(frame_materials::COUNT)
                .map(|&g| goods.get(g).map_or_else(String::new, |g| g.id.clone()))
                .collect();
            // What the design is charged in where it is not its program's own (slice B27).
            let mut named = false;
            let mut name = |slot: u8, id: &str| {
                let good = goods.iter().any(|g| g.id == id);
                if good && let Some(m) = materials.get_mut(usize::from(slot)) {
                    id.clone_into(m);
                    named = true;
                }
            };
            if let Some(fd) = fire {
                // If fire caution for thatch is elevated (> 1.0) and firing is known, select tile covering.
                if fd.caution_thatch > 1.0 && fd.knows_firing && !beyond.tile {
                    name(frame_materials::COVERING, ROOF_TILE);
                }
                // If fire caution for wattle/daub is elevated (> 1.0) and a masonry technique is known,
                // select a mass wall on a stone footing: fired brick, else mud brick, else rubble.
                if fd.caution_wattle > 1.0
                    && let Some(kind) = [3u8, 2, 1]
                        .into_iter()
                        .find(|&k| fd.knows_wall(k) && !beyond.walls[usize::from(k) - 1])
                {
                    wall_kind = i32::from(kind);
                    footing = 1;
                    name(frame_materials::WATTLE, WALL_GOODS[usize::from(kind) - 1]);
                }
            }
            params[fp::NAMED] = i32::from(named);
            params[fp::WALL_KIND] = wall_kind;
            params[fp::FOOTING] = footing;
            // Mass walls of more than a storey are tied at each floor where the builders know
            // how: untied, a wall stands its whole height (ADR-0031 §2).
            if wall_kind > 0
                && storeys > 1
                && civ_grammar::FRAME_DESIGN_VERSION >= 3
                && fire.is_some_and(|f| f.knows_systems[2])
            {
                params[fp::TIES] = 1;
            }
            // The program's own way of building is in its frame: a trussed roof, or posts a storey
            // high set one on another, which mass walls leave no place for.
            if trussed(def) {
                params[fp::ROOF_SYSTEM] = 1;
            }
            if wall_kind == 0 && storeyed_posts(def, storeys) {
                params[fp::POST_SYSTEM] = 1;
            }
            // From frame version 3 a mass wall keeps to the program's own range, at its least,
            // thickened by caution as it bears more by its square root (ADR-0031 §2: crushing
            // grows with the thickness and so does the height it stands; a design prior).
            if wall_kind > 0 && civ_grammar::FRAME_DESIGN_VERSION >= 3 {
                params[fp::WALL_CM] = stronger(rules.mass_wall_cm.0, 2.0, rules.mass_wall_cm.1);
            }
            // The door's wall faces `toward`: it faces a quarter turn on from the length.
            let facing = toward.map_or(0, |t| direction(at, t));
            let angle = (facing - TURN as i32 / 4).rem_euclid(TURN as i32) as u16;
            let spec = BuildingSpec {
                program: def.id.clone(),
                version: civ_grammar::FRAME_DESIGN_VERSION,
                footprint: Footprint::Rect {
                    x: cm(f64::from(at.0)),
                    y: cm(f64::from(at.1)),
                    length: bays * d.bay_cm,
                    width: d.width_cm,
                    angle,
                },
                storeys,
                params,
                materials,
                style_seed: 0,
            };
            // A steel skeleton (ADR-0037 §3), where its builders know it and its program offers
            // it, taken only when it is the cheaper design.
            let frame = def
                .materials
                .get(usize::from(frame_materials::FRAME))
                .and_then(|&g| goods.get(g));
            if let Some(frame) = frame
                && wall_kind == 0
                && rules.frame_kg_per_m3 > 0.0
                && fire.is_some_and(|f| f.knows_systems[3])
            {
                let mut skeleton = spec.clone();
                skeleton.version = SKELETON_VERSION;
                skeleton.params[fp::POST_SYSTEM] = 2;
                skeleton.materials.push(frame.id.clone());
                // Above the storeys a timber frame may have, only a skeleton rises (ADR-0042 §3).
                let beyond_timber = storeys > civ_grammar::frame_limits(spec.version).1;
                if cheaper(&skeleton, &spec, &def.rules)
                    || (beyond_timber && expand(&skeleton, &def.rules).is_ok())
                {
                    return Some(skeleton);
                }
            }
            // A concrete frame (frame version 5), on the same terms: its builders know it, its
            // program offers it, and it is the cheaper design, or the only one that rises so high.
            let goods_of = |slot: u8| {
                def.materials
                    .get(usize::from(slot))
                    .and_then(|&g| goods.get(g))
            };
            if let (Some(frame), Some(concrete), Some(bar)) = (
                goods_of(frame_materials::FRAME),
                goods_of(frame_materials::CONCRETE),
                goods_of(frame_materials::BAR),
            ) && rules.concrete_kg_per_m3 > 0.0
                && fire.is_some_and(|f| f.knows_systems[4])
            {
                // Mass walls in it are infill the frame holds: no ties (frame version 5).
                let mut cast = spec.clone();
                cast.version = CONCRETE_VERSION;
                cast.params[fp::POST_SYSTEM] = 3;
                cast.params[fp::TIES] = 0;
                cast.materials
                    .extend([frame.id.clone(), concrete.id.clone(), bar.id.clone()]);
                let beyond_timber = storeys > civ_grammar::frame_limits(spec.version).1;
                if cheaper(&cast, &spec, &def.rules)
                    || (beyond_timber && expand(&cast, &def.rules).is_ok())
                {
                    return Some(cast);
                }
            }
            Some(spec)
        }
        _ => None,
    }
}

/// Until when building `b` of program `def` waits for its cast frame to cure (frame version 5): a
/// concrete frame's walls are begun only once its forms may be stripped, the concrete's
/// `strip_days` after its frame was finished. `None` for any other building or stage.
pub fn curing_until(
    def: &BuildingDef,
    goods: &[GoodDef],
    b: &Building,
) -> Option<civ_core::SimTime> {
    use civ_grammar::frame::{frame_materials, frame_params as fp};
    if b.spec.params.get(fp::POST_SYSTEM) != Some(&3)
        || usize::from(b.stage) != civ_grammar::Stage::Walls.index()
    {
        return None;
    }
    let cast = def
        .materials
        .get(usize::from(frame_materials::CONCRETE))
        .and_then(|&g| goods.get(g))
        .and_then(|g| g.timber)
        .and_then(|t| t.cast)?;
    let minutes = (cast.strip_days * civ_core::time::MINUTES_PER_DAY as f64).ceil() as i64;
    Some(civ_core::SimTime::from_minutes(
        b.stage_since.minutes() + minutes,
    ))
}

/// Steel skeleton `spec` of program `def`, cased in the program's concrete for at least
/// `minutes` (ADR-0037 §5): written as frame version 5, the program's concrete and bar named, its
/// members cased. False, and `spec` as it was, where it is no skeleton or the program cases none
/// or for fewer minutes.
pub fn case_skeleton(
    spec: &mut BuildingSpec,
    def: &BuildingDef,
    goods: &[GoodDef],
    minutes: f64,
) -> bool {
    use civ_grammar::frame::{frame_materials, frame_params as fp};
    let ProgramRules::Frame(r) = &def.rules else {
        return false;
    };
    if spec.params[fp::POST_SYSTEM] != 2 || r.encasement_min < minutes {
        return false;
    }
    let mut cased = spec.clone();
    if cased.version < CONCRETE_VERSION {
        let named = |slot: u8| {
            def.materials
                .get(usize::from(slot))
                .and_then(|&g| goods.get(g))
                .map(|g| g.id.clone())
        };
        let (Some(concrete), Some(bar)) = (
            named(frame_materials::CONCRETE),
            named(frame_materials::BAR),
        ) else {
            return false;
        };
        cased.version = CONCRETE_VERSION;
        cased.materials.truncate(frame_materials::COUNT_V4);
        cased.materials.extend([concrete, bar]);
    }
    cased.params[fp::ENCASEMENT] = 1;
    if expand(&cased, &def.rules).is_err() {
        return false;
    }
    *spec = cased;
    true
}

/// The frame version a steel skeleton is designed under (ADR-0037 §3).
pub const SKELETON_VERSION: u16 = 4;
/// The frame version a concrete frame is designed under (ADR-0037, amendment of 2026-11-01).
pub const CONCRETE_VERSION: u16 = 5;

/// Whether design `a` is cheaper than `b` under `rules`: it expands, and takes fewer hours of
/// work or kilograms of material than `b` and more of neither (whatever load is carried, it then
/// takes fewer of the hours [`ShapeCost::hours`] reckons). False when `b` does not expand.
pub fn cheaper(a: &BuildingSpec, b: &BuildingSpec, rules: &ProgramRules) -> bool {
    let cost = |s: &BuildingSpec| {
        expand(s, rules).ok().map(|e| {
            (
                e.total_labour_h(),
                e.total_materials_kg().iter().sum::<f64>(),
            )
        })
    };
    let (Some((ah, akg)), Some((bh, bkg))) = (cost(a), cost(b)) else {
        return false;
    };
    ah <= bh && akg <= bkg && (ah < bh || akg < bkg)
}

/// Every shape people would build program `def` in, with what each gives and costs: a hut of
/// each radius its rules allow, a decimetre apart; a frame building of each number of bays and
/// storeys its rules allow, with lofts over none to all of its bays where it may have them.
/// Shapes that do not expand are left out.
pub fn shapes(def: &BuildingDef, goods: &[GoodDef]) -> Vec<ShapeCost> {
    let mut candidates = Vec::new();
    match &def.rules {
        ProgramRules::Hut(h) => {
            let mut radius = h.radius_cm.0;
            while radius <= h.radius_cm.1 {
                candidates.push(Shape::Round { radius });
                radius += 10;
            }
        }
        ProgramRules::Frame(f) => {
            for storeys in f.storeys.0..=f.storeys.1 {
                for bays in f.bays.0..=f.bays.1 {
                    for lofts in 0..=(if f.lofts { bays } else { 0 }) {
                        candidates.push(Shape::Bays {
                            bays,
                            storeys,
                            lofts,
                        });
                    }
                }
            }
        }
    }
    candidates
        .into_iter()
        .filter_map(|shape| {
            let spec = design_shape(def, goods, shape, (0.0, 0.0), None)?;
            let e = expand(&spec, &def.rules).ok()?;
            Some(ShapeCost {
                shape,
                labour_h: e.total_labour_h(),
                materials_kg: e.total_materials_kg().iter().sum(),
                floor_m2: e.floor_area_m2,
                living_m2: e.floor_by_use[civ_grammar::SpaceUse::Living.index()],
                living_by_storey: crate::climb::living_by_storey(&e),
                storage_kg: e.storage_total_kg(),
                room_kg: e.storage_kg,
                work_places: e.work_places,
            })
        })
        .collect()
}

/// Why nothing can be built to program `def`'s design, when nothing can: the grammar's refusal of
/// its least shape. `None` when it has [`shapes`].
pub fn unbuildable(def: &BuildingDef, goods: &[GoodDef]) -> Option<String> {
    if !def.shapes.is_empty() {
        return None;
    }
    let least = match &def.rules {
        ProgramRules::Hut(h) => Shape::Round {
            radius: h.radius_cm.0,
        },
        ProgramRules::Frame(f) => Shape::Bays {
            bays: f.bays.0,
            storeys: f.storeys.0,
            lofts: 0,
        },
    };
    Some(match design_shape(def, goods, least, (0.0, 0.0), None) {
        None => "it has no design".to_owned(),
        Some(spec) => match expand(&spec, &def.rules) {
            Err(e) => e.to_string(),
            Ok(_) => "every shape it has is refused".to_owned(),
        },
    })
}

/// What a household needs of a home: room for its members to live, and for its goods under the
/// roof (ADR-0009 §1; research 10-06 §2.3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HomeNeed {
    /// Its members.
    pub residents: usize,
    /// The goods it keeps under a roof, kilograms.
    pub storage_kg: f64,
}

/// The living floor program `def` gives `residents` people, square metres: what a household
/// needs whatever its size and what each resident adds (research 10-06 §2.3).
fn living_need_m2(def: &BuildingDef, residents: usize) -> f64 {
    let (base, per) = match &def.rules {
        ProgramRules::Hut(h) => (h.floor_base_m2, h.floor_m2_per_sleeper),
        ProgramRules::Frame(f) => (f.floor_base_m2, f.floor_m2_per_sleeper),
    };
    base + per * residents as f64
}

/// How well shape `c` of program `def` covers `need`: 2 for its members and its goods, 1 for its
/// members only, 0 for neither.
fn coverage(def: &BuildingDef, c: &ShapeCost, need: &HomeNeed) -> u8 {
    let living = c.living_m2 + 1e-9 >= living_need_m2(def, need.residents);
    let goods = c.storage_kg + 1e-9 >= need.storage_kg;
    match (living, goods) {
        (true, true) => 2,
        (true, false) => 1,
        _ => 0,
    }
}

/// Whether shape `c` (`hours` of work, covering `need` this well) is a better first home than
/// `b`: one that covers more of the need; among those covering it all, the cheaper; among those
/// covering only its members, the one holding more goods, then the cheaper; otherwise the one
/// with more living floor, then the cheaper.
fn better_base(c: (&ShapeCost, u8, f64), b: (&ShapeCost, u8, f64)) -> bool {
    let ((c, c_cov, c_h), (b, b_cov, b_h)) = (c, b);
    if c_cov != b_cov {
        return c_cov > b_cov;
    }
    let near = |x: f64, y: f64| (x - y).abs() <= 1e-9;
    match c_cov {
        2 => c_h < b_h,
        1 => c.storage_kg > b.storage_kg + 1e-9 || (near(c.storage_kg, b.storage_kg) && c_h < b_h),
        _ => c.living_m2 > b.living_m2 + 1e-9 || (near(c.living_m2, b.living_m2) && c_h < b_h),
    }
}

/// The first home a household designs, as a program (an index into `buildings`) and a shape.
/// Among the programs `programs` it may build, the shape that covers `need` for the fewest hours
/// of work (`carry_kg` a load); if none can hold all its goods, the one covering its members that
/// holds the most of them, and if none covers its members, the one with the most living floor
/// (see `better_base`). Then, within
/// that program, the shape with the most floor whose extra hours over that one stay within
/// `budget_h` (what it puts into its home of the goods it could spare,
/// [`HOUSE_INVESTMENT_SHARE`]) and whose whole stays within `time_h` (the share of the building
/// time it can give before its roof deadline that a home may take, [`HOUSE_TIME_SHARE`]): never
/// less than the first, and more means never give less floor. `None` if it may build none.
pub fn first_home(
    buildings: &[BuildingDef],
    programs: &[usize],
    need: HomeNeed,
    carry_kg: f64,
    budget_h: f64,
    time_h: f64,
) -> Option<(usize, Shape)> {
    let mut base: Option<(usize, &ShapeCost, u8, f64)> = None;
    for &p in programs {
        let Some(def) = buildings.get(p) else {
            continue;
        };
        for c in &def.shapes {
            let (cov, h) = (coverage(def, c, &need), c.hours(carry_kg));
            if base.is_none_or(|(_, b, b_cov, b_h)| better_base((c, cov, h), (b, b_cov, b_h))) {
                base = Some((p, c, cov, h));
            }
        }
    }
    let (p, b, cov, b_h) = base?;
    let def = &buildings[p];
    let mut best = (b, b_h);
    for c in &def.shapes {
        let h = c.hours(carry_kg);
        let affordable = h - b_h <= budget_h && h <= time_h;
        if affordable
            && coverage(def, c, &need) >= cov
            && (c.floor_m2 > best.0.floor_m2 + 1e-9
                || ((c.floor_m2 - best.0.floor_m2).abs() <= 1e-9 && h < best.1))
            && c.floor_m2 + 1e-9 >= b.floor_m2
        {
            best = (c, h);
        }
    }
    Some((p, best.0.shape))
}

/// The new home a household living in a home of `current_m2` square metres of floor would build,
/// if any: among the programs `programs` it may build, the shape with the most floor whose work
/// its means pay for in all (`budget_h` hours: while it has a home, all of a new one is beyond its
/// needs) and that takes no more than `time_h` hours, among those at least [`REBUILD_GAIN`]
/// larger in floor than the home it has and with living floor for its members (room for its
/// goods comes with the floor). `None` when it can afford none.
pub fn new_home(
    buildings: &[BuildingDef],
    programs: &[usize],
    need: HomeNeed,
    current_m2: f64,
    carry_kg: f64,
    budget_h: f64,
    time_h: f64,
) -> Option<(usize, Shape)> {
    let least = current_m2.max(0.0) * (1.0 + REBUILD_GAIN);
    let mut best: Option<(usize, &ShapeCost, f64)> = None;
    for &p in programs {
        let Some(def) = buildings.get(p) else {
            continue;
        };
        for c in &def.shapes {
            let h = c.hours(carry_kg);
            if c.floor_m2 + 1e-9 < least
                || coverage(def, c, &need) == 0
                || !(h <= budget_h && h <= time_h)
            {
                continue;
            }
            let better = best.is_none_or(|(_, b, b_h)| {
                c.floor_m2 > b.floor_m2 + 1e-9
                    || ((c.floor_m2 - b.floor_m2).abs() <= 1e-9 && h < b_h)
            });
            if better {
                best = Some((p, c, h));
            }
        }
    }
    best.map(|(p, c, _)| (p, c.shape))
}

/// The fewest hours of work of the homes [`new_home`] could choose for a household living in a home
/// of `current_m2` square metres, whatever its means: those at least [`REBUILD_GAIN`] larger in
/// floor, with living floor for its members, taking no more than `time_h` hours. `None` when there
/// is none: then `new_home` finds none at any budget, as it does at a budget below these hours.
pub fn new_home_least_h(
    buildings: &[BuildingDef],
    programs: &[usize],
    need: HomeNeed,
    current_m2: f64,
    carry_kg: f64,
    time_h: f64,
) -> Option<f64> {
    let least = current_m2.max(0.0) * (1.0 + REBUILD_GAIN);
    let mut fewest: Option<f64> = None;
    for &p in programs {
        let Some(def) = buildings.get(p) else {
            continue;
        };
        for c in &def.shapes {
            let h = c.hours(carry_kg);
            if c.floor_m2 + 1e-9 < least
                || coverage(def, c, &need) == 0
                || h.partial_cmp(&time_h).is_none_or(std::cmp::Ordering::is_gt)
            {
                continue;
            }
            fewest = Some(fewest.map_or(h, |f| f.min(h)));
        }
    }
    fewest
}

/// The shapes of program `def` on less ground than `chosen` that a household might build instead
/// (M8d slice CZ, ADR-0031 §2: height weighed against ground): no less floor, covering `need` no
/// worse, on fewer bays (the same width, more storeys or lofts), and `affordable` in their hours
/// (`carry_kg` a load). The least ground first, then the fewest hours; at most
/// [`COMPACT_SHAPES`].
pub fn compact_alternatives(
    def: &BuildingDef,
    chosen: Shape,
    need: &HomeNeed,
    carry_kg: f64,
    affordable: &dyn Fn(f64) -> bool,
) -> Vec<Shape> {
    let Shape::Bays { bays, .. } = chosen else {
        return Vec::new();
    };
    let Some(base) = def.shapes.iter().find(|c| c.shape == chosen) else {
        return Vec::new();
    };
    let cov = coverage(def, base, need);
    let mut out: Vec<(&ShapeCost, i32, f64)> = def
        .shapes
        .iter()
        .filter_map(|c| match c.shape {
            Shape::Bays { bays: b, .. } if b < bays => Some((c, b, c.hours(carry_kg))),
            _ => None,
        })
        .filter(|(c, _, h)| {
            c.floor_m2 + 1e-9 >= base.floor_m2 && coverage(def, c, need) >= cov && affordable(*h)
        })
        .collect();
    out.sort_by(|a, b| a.1.cmp(&b.1).then(a.2.total_cmp(&b.2)));
    out.into_iter()
        .take(COMPACT_SHAPES)
        .map(|(c, _, _)| c.shape)
        .collect()
}

/// The frame programs of `programs` a household might build in place of `chosen`, a program's
/// index in `buildings` and a shape of it, each in the shape that takes fewest hours of those
/// covering `need` as well as `chosen` does (`carry_kg` a load): what a builder who fears fire
/// weighs against a hut (slice B27).
pub fn framed_alternatives(
    buildings: &[BuildingDef],
    programs: &[usize],
    need: &HomeNeed,
    chosen: (usize, Shape),
    carry_kg: f64,
) -> Vec<(usize, Shape)> {
    let Some(cov) = buildings.get(chosen.0).and_then(|d| {
        let c = d.shapes.iter().find(|c| c.shape == chosen.1)?;
        Some(coverage(d, c, need))
    }) else {
        return Vec::new();
    };
    programs
        .iter()
        .filter(|&&p| p != chosen.0)
        .filter_map(|&p| {
            let def = buildings
                .get(p)
                .filter(|d| matches!(d.rules, ProgramRules::Frame(_)))?;
            def.shapes
                .iter()
                .filter(|c| coverage(def, c, need) >= cov)
                .min_by(|a, b| a.hours(carry_kg).total_cmp(&b.hours(carry_kg)))
                .map(|c| (p, c.shape))
        })
        .collect()
}

/// The shapes of `programs`, of rooms to let, a household might build in place of `chosen`, a
/// program's index in `buildings` and a shape of it (slice B21): no less floor to sleep on, since
/// that is what lets, covering `need` no worse, larger than the home of `current_m2` square metres
/// it has by [`REBUILD_GAIN`], and `affordable` in their hours (`carry_kg` a load). Of each program
/// the one that takes fewest hours and the one with most floor to sleep on: rent grows with that
/// floor as hours do, so what is best to let lies at one end or the other.
pub fn rooms_alternatives(
    buildings: &[BuildingDef],
    programs: &[usize],
    need: &HomeNeed,
    chosen: (usize, Shape),
    current_m2: f64,
    carry_kg: f64,
    affordable: &dyn Fn(f64) -> bool,
) -> Vec<(usize, Shape)> {
    let Some((cov, living)) = buildings.get(chosen.0).and_then(|d| {
        let c = d.shapes.iter().find(|c| c.shape == chosen.1)?;
        Some((coverage(d, c, need), c.living_m2))
    }) else {
        return Vec::new();
    };
    let least = current_m2.max(0.0) * (1.0 + REBUILD_GAIN);
    let mut out = Vec::new();
    for &p in programs {
        let Some(def) = buildings.get(p) else {
            continue;
        };
        let open: Vec<&ShapeCost> = def
            .shapes
            .iter()
            .filter(|c| {
                c.living_m2 + 1e-9 >= living
                    && c.floor_m2 + 1e-9 >= least
                    && coverage(def, c, need) >= cov
                    && affordable(c.hours(carry_kg))
            })
            .collect();
        let hours = |c: &ShapeCost| c.hours(carry_kg);
        let fewest = open
            .iter()
            .copied()
            .min_by(|a, b| hours(a).total_cmp(&hours(b)));
        let most = open.iter().copied().max_by(|a, b| {
            a.living_m2
                .total_cmp(&b.living_m2)
                .then(hours(b).total_cmp(&hours(a)))
        });
        out.extend(fewest.map(|c| (p, c.shape)));
        out.extend(
            most.filter(|m| fewest.is_none_or(|f| f.shape != m.shape))
                .map(|c| (p, c.shape)),
        );
    }
    out
}

/// What goods kept in a store instead of in the open would save over `horizon_days`, in hours of
/// its household's own work: `goods_kg` kilograms of each good, worth `cost_h` hours a kilogram,
/// in `room` kilograms of room by kind ([`civ_grammar::storage`]). The goods that gain most from a
/// roof fill it first, raised floors first ([`Keeping::fill`]); each kilogram saves what it would
/// lose in the open over the horizon less what it loses there, at its sheltered half-life
/// (`raised_factor` times as long on a raised floor). Goods that keep no better under a roof take
/// no room and save nothing.
pub fn store_saves_h(
    goods_kg: &[f64],
    goods: &[GoodDef],
    cost_h: &[f64],
    room: [f64; 3],
    raised_factor: f64,
    horizon_days: f64,
) -> f64 {
    use civ_grammar::storage;
    let keeps = |half_life: f64| {
        if half_life > 0.0 {
            0.5f64.powf(horizon_days.max(0.0) / half_life)
        } else {
            1.0
        }
    };
    let placed = Keeping::fill(goods_kg, goods, room);
    goods
        .iter()
        .enumerate()
        .map(|(g, d)| {
            let open = keeps(d.half_life_days);
            let roofed = keeps(d.sheltered_half_life_days) - open;
            let raised = keeps(d.sheltered_half_life_days * raised_factor.max(1.0)) - open;
            let kept = placed[storage::RAISED][g] * raised
                + (placed[storage::LOFT][g] + placed[storage::FLOOR][g]) * roofed;
            kept.max(0.0) * cost_h.get(g).copied().unwrap_or(0.0).max(0.0)
        })
        .sum()
}

/// Food, kcal, that `goods_kg` keep over `horizon_days` in `room` beyond what they would keep in
/// the open: [`store_saves_h`]'s reckoning, each kilogram valued by the food in it.
pub fn store_saves_kcal(
    goods_kg: &[f64],
    goods: &[GoodDef],
    room: [f64; 3],
    raised_factor: f64,
    horizon_days: f64,
) -> f64 {
    let kcal: Vec<f64> = goods
        .iter()
        .map(|d| {
            if d.purpose == GoodUse::Food {
                d.kcal_per_kg
            } else {
                0.0
            }
        })
        .collect();
    store_saves_h(goods_kg, goods, &kcal, room, raised_factor, horizon_days)
}

/// The pots a household under a roof would gain from (M3b slice Q), each keeping `keeps_kg` of
/// what lies under the roof as a raised floor does, and the food the next one would keep over
/// `horizon_days`, kcal: as many as would hold the food lying in lofts and on floors (not on a
/// raised floor or in a pot) that keeps better under a roof, the next one worth what moving its
/// `keeps_kg` from the floor into a pot adds to what `keeping` (its pots counted) keeps
/// ([`store_saves_kcal`]). Food in the open gains nothing: a pot takes room under the roof. None
/// while there is no roof to keep pots under.
pub fn pots_wanted(
    stores: &[f64],
    goods: &[GoodDef],
    keeping: &Keeping,
    sheltered: bool,
    keeps_kg: f64,
    horizon_days: f64,
) -> (f64, f64) {
    if !sheltered || keeps_kg <= 0.0 {
        return (0.0, 0.0);
    }
    let room = [keeping.raised_kg, keeping.roofed_kg, 0.0];
    let placed = Keeping::fill(stores, goods, room);
    // Food in lofts and on floors (all of it in the loft's place here), which a pot would keep
    // better.
    let on_floors: f64 = goods
        .iter()
        .enumerate()
        .filter(|(_, d)| d.purpose == GoodUse::Food)
        .map(|(g, _)| placed[civ_grammar::storage::LOFT][g])
        .sum();
    if on_floors <= 0.0 {
        return (0.0, 0.0);
    }
    let factor = keeping.raised_factor;
    let now = store_saves_kcal(stores, goods, room, factor, horizon_days);
    let moved = keeps_kg.min(room[1].max(0.0));
    let more = [room[0] + moved, room[1] - moved, room[2]];
    let next = store_saves_kcal(stores, goods, more, factor, horizon_days) - now;
    ((on_floors / keeps_kg).ceil(), next.max(0.0))
}

/// What a household would keep in a storehouse (ADR-0009 §7): the goods its roofs have no room
/// for, what each is worth to it, and how it reckons what a store would save.
#[derive(Clone, Copy, Debug)]
pub struct StoreNeed<'a> {
    /// Kilograms of each good its roofs have no room for.
    pub overflow: &'a [f64],
    /// Hours of its own work a kilogram of each good is worth to it.
    pub cost_h: &'a [f64],
    /// How many times as long goods keep on a raised floor as elsewhere under a roof.
    pub raised_factor: f64,
    /// Days over which it reckons what a store would save.
    pub horizon_days: f64,
}

/// The storehouse a household would build beside its home, if one is worth it: among the shapes
/// of the store programs `programs` it may build, the one whose saving on `need`'s overflow
/// ([`store_saves_h`]) most exceeds the hours it takes in all (`carry_kg` a load), among those its
/// means pay for in all (`budget_h` hours, as for a new home: all of a store is beyond its needs)
/// and that take no more than `time_h` hours. `None` when none saves more than it costs, or none
/// is affordable.
pub fn storehouse(
    buildings: &[BuildingDef],
    programs: &[usize],
    need: &StoreNeed,
    goods: &[GoodDef],
    carry_kg: f64,
    budget_h: f64,
    time_h: f64,
) -> Option<(usize, Shape)> {
    let mut best: Option<(usize, Shape, f64, f64)> = None;
    for &p in programs {
        let Some(def) = buildings
            .get(p)
            .filter(|d| d.use_ == civ_land::PlotUse::Store)
        else {
            continue;
        };
        for c in &def.shapes {
            let h = c.hours(carry_kg);
            if !(h <= budget_h && h <= time_h) {
                continue;
            }
            let saves = store_saves_h(
                need.overflow,
                goods,
                need.cost_h,
                c.room_kg,
                need.raised_factor,
                need.horizon_days,
            );
            let net = saves - h;
            let better = best.is_none_or(|(_, _, b_net, b_h)| {
                net > b_net + 1e-9 || ((net - b_net).abs() <= 1e-9 && h < b_h)
            });
            if net > 0.0 && better {
                best = Some((p, c.shape, net, h));
            }
        }
    }
    best.map(|(p, shape, _, _)| (p, shape))
}

/// The workshop a household would build for a firm that has had `at_once` people working for it
/// at once: among the shapes of the work programs `programs` it may build with places for them
/// all, the one taking the fewest hours in all (`carry_kg` a load), among those its means pay for
/// in all (`budget_h` hours, as for a new home) and that take no more than `time_h` hours. For more
/// than any has places for, the largest will do; and where that is beyond its means, the largest of
/// the program that comes next, so a firm too poor for a works hall still gets a workshop (slice
/// B21). A house for drives is no workshop. `None` when none is affordable.
pub fn workshop(
    buildings: &[BuildingDef],
    programs: &[usize],
    at_once: u32,
    carry_kg: f64,
    budget_h: f64,
    time_h: f64,
) -> Option<(usize, Shape)> {
    let work = || {
        programs
            .iter()
            .filter_map(move |&p| buildings.get(p).map(|d| (p, d)))
            .filter(|(_, d)| d.use_ == civ_land::PlotUse::Work && !d.when.houses_drives())
    };
    // The most places each program offers, the roomiest first.
    let mut most: Vec<u32> = work()
        .filter_map(|(_, d)| d.shapes.iter().map(|c| c.work_places).max())
        .collect();
    most.sort_unstable_by(|a, b| b.cmp(a));
    most.dedup();
    most.into_iter().find_map(|most| {
        let places = at_once.min(most);
        let mut best: Option<(usize, Shape, f64)> = None;
        for (p, def) in work() {
            for c in def.shapes.iter().filter(|c| c.work_places >= places) {
                let h = c.hours(carry_kg);
                if h <= budget_h && h <= time_h && best.is_none_or(|(_, _, b_h)| h < b_h) {
                    best = Some((p, c.shape, h));
                }
            }
        }
        best.map(|(p, shape, _)| (p, shape))
    })
}

/// The building a firm at work in one with `now` places would leave it for, needing `need` (slice
/// B21), chosen as [`workshop`] chooses for `need`: `None` unless it needs more than it has, and
/// that offers [`REBUILD_GAIN`] more places, as a new home must more floor.
pub fn roomier_workshop(
    buildings: &[BuildingDef],
    programs: &[usize],
    (now, need): (u32, u32),
    carry_kg: f64,
    budget_h: f64,
    time_h: f64,
) -> Option<(usize, Shape)> {
    if need <= now {
        return None;
    }
    let least = (f64::from(now) * (1.0 + REBUILD_GAIN)).ceil() as u32;
    let (p, shape) = workshop(
        buildings,
        programs,
        need.max(least),
        carry_kg,
        budget_h,
        time_h,
    )?;
    let offers = |c: &ShapeCost| c.shape == shape && c.work_places >= least;
    buildings[p].shapes.iter().any(offers).then_some((p, shape))
}

/// The house a household would build for its `drives` drives, rated at `kw` kilowatts together
/// (slice B21): among the shapes of the programs `programs` for more than which that is too much
/// ([`crate::params::BuildingWhen::drive_kw`]), with a place for each, the one taking the fewest
/// hours in all (`carry_kg` a load), within `budget_h` and `time_h` hours. `None` when it is too
/// much for none, or none is affordable.
pub fn power_house(
    buildings: &[BuildingDef],
    programs: &[usize],
    (kw, drives): (f64, u32),
    carry_kg: f64,
    budget_h: f64,
    time_h: f64,
) -> Option<(usize, Shape)> {
    let mut best: Option<(usize, Shape, f64)> = None;
    for &p in programs {
        let Some(def) = buildings.get(p) else {
            continue;
        };
        if !def.when.houses_drives() || kw <= def.when.drive_kw {
            continue;
        }
        for c in def.shapes.iter().filter(|c| c.work_places >= drives) {
            let h = c.hours(carry_kg);
            if h <= budget_h && h <= time_h && best.is_none_or(|(_, _, b_h)| h < b_h) {
                best = Some((p, c.shape, h));
            }
        }
    }
    best.map(|(p, shape, _)| (p, shape))
}

/// Work on a building: what each of its stages needs, the stage under way and the hours done on
/// it.
#[derive(Clone, Debug, PartialEq)]
pub struct HomeWork {
    /// What each stage needs, in order ([`stage_needs`]).
    pub stages: Vec<StageNeeds>,
    /// The stage under way, an index into `stages` (their number once finished).
    pub stage: usize,
    /// Hours of a capable adult's work done on the stage under way.
    pub done_h: f64,
}

impl HomeWork {
    /// The work on `building`, whose stages need `stages`.
    pub fn of(building: &Building, stages: Vec<StageNeeds>) -> HomeWork {
        HomeWork {
            stages,
            stage: usize::from(building.stage),
            done_h: f64::from(building.work_h),
        }
    }

    /// Upkeep on a building, as work of one stage: renewing a share of one of its groups, which
    /// needs `needs` ([`crate::condition::mend_needs`]), `done_h` hours of it done.
    pub fn mend(needs: StageNeeds, done_h: f64) -> HomeWork {
        HomeWork {
            stages: vec![needs],
            stage: 0,
            done_h,
        }
    }

    /// The work on a building not yet begun, whose stages need `stages`.
    pub fn begin(stages: Vec<StageNeeds>) -> HomeWork {
        HomeWork {
            stages,
            stage: 0,
            done_h: 0.0,
        }
    }

    /// The labour and materials of the stage under way; `None` once every stage is done.
    pub fn needs(&self) -> Option<&StageNeeds> {
        self.stages.get(self.stage)
    }

    /// The share of stage `i` still to do. A stage that needs no labour is done at once and uses
    /// nothing (crate `civ-land`, [`Building::work`]).
    fn left(&self, i: usize, s: &StageNeeds) -> f64 {
        if i < self.stage || s.labour_h <= 0.0 {
            0.0
        } else if i > self.stage {
            1.0
        } else {
            (1.0 - self.done_h / s.labour_h).clamp(0.0, 1.0)
        }
    }

    /// Hours of a capable adult's work left through stage `last`.
    pub fn hours_left(&self, last: Stage) -> f64 {
        self.stages
            .iter()
            .enumerate()
            .take(last.index() + 1)
            .map(|(i, s)| s.labour_h * self.left(i, s))
            .sum()
    }

    /// Kilograms of each material slot still to be built in through stage `last`: a stage uses its
    /// materials in proportion to its work.
    pub fn materials_left(&self, last: Stage) -> Vec<f64> {
        let slots = self
            .stages
            .iter()
            .map(|s| s.materials_kg.len())
            .max()
            .unwrap_or(0);
        let mut out = vec![0.0; slots];
        for (i, s) in self.stages.iter().enumerate().take(last.index() + 1) {
            let share = self.left(i, s);
            for (o, kg) in out.iter_mut().zip(&s.materials_kg) {
                *o += kg.max(0.0) * share;
            }
        }
        out
    }

    /// Kilograms of each material slot at hand for the stage under way, from `stores` (by good) of
    /// a building made of `materials` ([`materials_of`]). A good that fills more than one slot the
    /// stage needs is shared between them by need.
    pub fn held_by_slot(&self, materials: &[usize], stores: &[f64]) -> Vec<f64> {
        let Some(needs) = self.needs() else {
            return Vec::new();
        };
        let slots = &needs.materials_kg;
        slots
            .iter()
            .enumerate()
            .map(|(slot, need)| {
                let Some(&g) = materials.get(slot) else {
                    return 0.0;
                };
                let have = stores.get(g).copied().unwrap_or(0.0).max(0.0);
                let total: f64 = slots
                    .iter()
                    .enumerate()
                    .filter(|(t, _)| materials.get(*t) == Some(&g))
                    .map(|(_, kg)| kg.max(0.0))
                    .sum();
                if total > 0.0 {
                    have * need.max(0.0) / total
                } else {
                    have
                }
            })
            .collect()
    }

    /// Hours of the stage under way that `held_by_slot` kilograms of each slot's material allow.
    pub fn workable_h(&self, held_by_slot: &[f64]) -> f64 {
        self.needs().map_or(0.0, |s| {
            civ_land::workable_h(s.labour_h, self.done_h, &s.materials_kg, held_by_slot)
        })
    }

    /// Kilograms of each good (by index; `goods` of them) the household still has to bring for
    /// the work through stage `last` on a building made of `materials` ([`materials_of`]), beyond
    /// what `stores` holds.
    pub fn need_by_good(
        &self,
        materials: &[usize],
        last: Stage,
        stores: &[f64],
        goods: usize,
    ) -> Vec<f64> {
        let mut need = vec![0.0; goods];
        for (slot, kg) in self.materials_left(last).into_iter().enumerate() {
            if let Some(n) = materials.get(slot).and_then(|&g| need.get_mut(g)) {
                *n += kg;
            }
        }
        for (n, held) in need.iter_mut().zip(stores) {
            *n = (*n - held.max(0.0)).max(0.0);
        }
        // What the scraps about the site make up is not worth a trip.
        for n in &mut need {
            if *n <= civ_land::MATERIAL_SLACK_KG {
                *n = 0.0;
            }
        }
        need
    }
}

/// The day (a day index) a household that began building on day `since` wants to be under its
/// roof by: the first `roof_by_day` of a year on or after `since`.
pub fn roof_deadline(since: i64, roof_by_day: u16) -> i64 {
    let this_year = since - civ_land::day_of_year(since) + i64::from(roof_by_day);
    if this_year >= since {
        this_year
    } else {
        this_year + DAYS_PER_YEAR
    }
}

/// How pressing building is on day `day`: the hours of work left until the roof is on (building,
/// and bringing what it is built of) over the hours a household giving `labour_per_day` can spare
/// for it ([`BUILD_LABOUR_SHARE`]) before `deadline`. Once the deadline has passed, what is left
/// over one day's work.
pub fn urgency(hours_left: f64, deadline: i64, labour_per_day: f64, day: i64) -> f64 {
    let days = (deadline - day).max(1) as f64;
    hours_left.max(0.0) / ((labour_per_day * BUILD_LABOUR_SHARE).max(1e-6) * days)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::params::GoodUse;
    use civ_core::{PermanentId, SimTime};
    use civ_grammar::{FRAME_VERSION, HutRules, ProgramRules, hut_materials};
    use civ_land::PlotUse;

    /// The core hut's figures (content `core:building/hut`).
    pub(crate) fn hut_rules() -> HutRules {
        HutRules {
            radius_cm: (150, 400),
            eave_cm: (150, 250),
            pitch_centideg: (4500, 5500),
            post_spacing_cm: 100,
            post_diameter_cm: 12,
            posthole_depth_cm: 60,
            wall_thickness_cm: 15,
            roof_overhang_cm: 50,
            thatch_thickness_cm: 30,
            hearth_cm: 80,
            floor_base_m2: 6.0,
            floor_m2_per_sleeper: 4.8,
            groundwork_h_per_m2: 3.0,
            posthole_h: 0.5,
            post_h: 2.0,
            rafter_h: 1.6,
            wattle_h_per_m2: 1.0,
            daub_h_per_m2: 2.0,
            thatch_h_per_m2: 2.4,
            finish_h_per_m2: 3.0,
            post_kg: 22.0,
            rafter_kg: 21.0,
            wattle_kg_per_m2: 6.0,
            thatch_kg_per_m2: 30.0,
            store_kg_per_m2: 60.0,
        }
    }

    /// The core hut program.
    pub(crate) fn def() -> BuildingDef {
        BuildingDef {
            id: "core:building/hut".into(),
            name: "Hut".into(),
            use_: PlotUse::Dwelling,
            rules: ProgramRules::Hut(hut_rules()),
            // Posts, rafters and wattle are all timber; the roof is thatch.
            materials: vec![0, 0, 1],
            eave_cm: 180,
            pitch_centideg: 4500,
            roof_by_day: 304,
            technique: None,
            design: None,
            shapes: Vec::new(),
            skill: None,
            upkeep: crate::params::Upkeep::default(),
            systems: [None; 5],
            when: Default::default(),
        }
    }

    fn goods() -> Vec<GoodDef> {
        let good = |id: &str| GoodDef {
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
            purpose: GoodUse::Material,
            kcal_per_kg: 0.0,
            half_life_days: 0.0,
            sheltered_half_life_days: 0.0,
            eaten: crate::params::Eaten::Never,
            cook_wood_kg: 0.0,
            shared: false,
            reserve_for: None,
            tool: None,
            timber: None,
            store: None,
            fire: None,
        };
        vec![good("core:good/timber"), good("core:good/thatch")]
    }

    #[test]
    fn a_hut_for_five_faces_the_hearth_and_claims_the_ground_its_roof_covers() {
        let (def, goods) = (def(), goods());
        // The hearth lies 20 m south of home.
        let spec = design(
            &def,
            &goods,
            hut_rules().radius_for(5),
            (100.0, 100.0),
            Some((100.0, 120.0)),
        );
        // 6 + 4.8 · 5 = 30 m² of floor: a radius of 3.09 m, rounded up to 3.1 m.
        assert_eq!(
            spec.footprint,
            Footprint::Round {
                x: 10_000,
                y: 10_000,
                radius: 310
            }
        );
        // A quarter turn from east toward south.
        assert_eq!(spec.params[hut_params::DOOR_DIR], 16_384);
        assert_eq!(spec.params[hut_params::EAVE_CM], 180);
        assert_eq!(
            spec.materials,
            vec!["core:good/timber", "core:good/timber", "core:good/thatch"]
        );
        assert_eq!(centre_m(&spec), (100.0, 100.0));
        // The roof reaches 50 cm beyond the wall line: a plot 7.2 m square.
        assert_eq!(
            plot_rect(&spec, &def),
            RectCm {
                x: 9_640,
                y: 9_640,
                w: 720,
                h: 720
            }
        );
        // Without a hearth the door faces east; the design expands under the hut's rules.
        let lone = design(
            &def,
            &goods,
            hut_rules().radius_for(5),
            (100.0, 100.0),
            None,
        );
        assert_eq!(lone.params[hut_params::DOOR_DIR], 0);
        let e = expand(&spec, &def.rules).expect("a valid hut");
        assert!(e.sleeping_places >= 5, "{}", e.sleeping_places);
    }

    #[test]
    fn a_frame_building_claims_the_box_round_its_roof() {
        let def = def();
        let mut params = [0; PARAMS];
        params[frame_params::OVERHANG_CM] = 50;
        let at = |angle: u16| BuildingSpec {
            program: "core:building/longhouse".into(),
            version: FRAME_VERSION,
            footprint: Footprint::Rect {
                x: 10_000,
                y: 20_000,
                length: 750,
                width: 500,
                angle,
            },
            storeys: 1,
            params,
            materials: Vec::new(),
            style_seed: 0,
        };
        // Along the east-west axis: the roof is 8.5 m by 6 m.
        assert_eq!(
            plot_rect(&at(0), &def),
            RectCm {
                x: 10_000 - 425,
                y: 20_000 - 300,
                w: 850,
                h: 600
            }
        );
        // Turned a quarter, north to south.
        assert_eq!(
            plot_rect(&at(16_384), &def),
            RectCm {
                x: 10_000 - 300,
                y: 20_000 - 425,
                w: 600,
                h: 850
            }
        );
        // At an eighth of a turn the box is wider than the roof: (4.25 + 3) / √2 each way.
        let r = plot_rect(&at(8_192), &def);
        assert_eq!((r.w, r.h), (1_026, 1_026));
        assert_eq!(centre_m(&at(8_192)), (100.0, 200.0));
    }

    #[test]
    fn goods_to_spare_buy_a_larger_hut_within_the_time_before_winter() {
        let (def, goods) = (def(), goods());
        let (need, most) = (hut_rules().radius_for(5), hut_rules().radius_cm.1);
        let carry = 20.0;
        let hours = |r: i32| {
            building_hours(&design(&def, &goods, r, (0.0, 0.0), None), &def, carry)
                .expect("expands")
        };
        let within = |budget: f64, time: f64| {
            radius_within(&def, &goods, 5, carry, budget, time).expect("a hut program")
        };
        // Nothing to spare: the hut its members need.
        assert_eq!(within(0.0, f64::INFINITY), need);
        // Ample means and time: the largest the rules allow.
        assert_eq!(within(1e9, 1e9), most);
        // In between, the largest whose extra work its means cover.
        let budget = 150.0;
        let r = within(budget, 1e9);
        assert!(r > need && r < most, "{r}");
        assert!(hours(r) - hours(need) <= budget);
        assert!(hours(r + 10) - hours(need) > budget);
        // More to spare never makes a hut smaller.
        let mut last = need;
        for b in [0.0, 50.0, 100.0, 200.0, 400.0, 800.0] {
            let r = within(b, 1e9);
            assert!(r >= last, "{b} h: {r} after {last}");
            last = r;
        }
        // Short of time, the hut its members need whatever it could spare, and never smaller.
        assert_eq!(within(1e9, hours(need) - 1.0), need);
        let tight = within(1e9, hours(need) + 100.0);
        assert!(
            tight > need && hours(tight) <= hours(need) + 100.0,
            "{tight}"
        );
        // A household that needs the largest hut builds it already.
        assert_eq!(radius_within(&def, &goods, 12, carry, 0.0, 1e9), Some(most));
        // Nonsense means change nothing.
        assert_eq!(within(f64::NAN, 1e9), need);
        assert_eq!(within(-5.0, 1e9), need);
    }

    #[test]
    fn a_household_with_a_home_builds_again_only_for_a_markedly_larger_one_it_can_pay_for() {
        let (def, goods) = (def(), goods());
        let carry = 20.0;
        let hours = |r: i32| {
            building_hours(&design(&def, &goods, r, (0.0, 0.0), None), &def, carry)
                .expect("expands")
        };
        let rebuild = |current: i32, budget: f64, time: f64| {
            rebuild_radius(&def, &goods, 5, current, carry, budget, time)
        };
        let need = hut_rules().radius_for(5);
        // At least a quarter more floor: 310 cm grows to 350 (√1.25 · 310 = 346.6, rounded up).
        let least = 350;
        assert_eq!(rebuild(need, hours(least), 1e9), Some(least));
        // All of the new hut must be paid for, not just what it adds.
        assert_eq!(rebuild(need, hours(least) - 1.0, 1e9), None);
        assert_eq!(rebuild(need, hours(least) - hours(need), 1e9), None);
        // More means build larger, up to the largest the rules allow.
        let r = rebuild(need, hours(least + 30), 1e9).expect("affordable");
        assert_eq!(r, least + 30);
        assert_eq!(rebuild(need, 1e9, 1e9), Some(hut_rules().radius_cm.1));
        // Not without the time, and never from the largest.
        assert_eq!(rebuild(need, 1e9, hours(least) - 1.0), None);
        assert_eq!(rebuild(hut_rules().radius_cm.1, 1e9, 1e9), None);
        // A crowded household builds at least what its members need now.
        let small = 200;
        let crowded = rebuild(small, 1e9, 1e9).expect("affordable");
        assert!(crowded >= need, "{crowded}");
        assert_eq!(
            rebuild_radius(&def, &goods, 5, small, carry, hours(need), 1e9),
            Some(need),
            "the least it would build is what its members need"
        );
    }

    #[test]
    fn the_work_left_counts_down_through_the_stages() {
        let (def, goods) = (def(), goods());
        let spec = design(
            &def,
            &goods,
            hut_rules().radius_for(5),
            (100.0, 100.0),
            None,
        );
        let e = expand(&spec, &def.rules).expect("expands");
        let mut work = HomeWork::begin(stage_needs(&spec, &def).expect("expands"));
        let roof: f64 = e.stages[..=Stage::Roof.index()]
            .iter()
            .map(|s| s.labour_h)
            .sum();
        assert!((work.hours_left(Stage::Roof) - roof).abs() < 1e-9);
        assert!((work.hours_left(Stage::Finish) - e.total_labour_h()).abs() < 1e-9);
        assert_eq!(work.materials_left(Stage::Finish), e.total_materials_kg());
        // The foundation needs no material, so all of it can be done with nothing at hand.
        let held = work.held_by_slot(&def.materials, &[0.0, 0.0]);
        assert_eq!(work.workable_h(&held), e.stages[0].labour_h);
        // Halfway through the frame, half its timber is still to come; the rest of the timber
        // is wattle.
        work.stage = Stage::Frame.index();
        let frame = &e.stages[Stage::Frame.index()];
        work.done_h = frame.labour_h / 2.0;
        let left = work.materials_left(Stage::Roof);
        let wattle =
            e.stages[Stage::Walls.index()].materials_kg[usize::from(hut_materials::WATTLE)];
        let timber = frame.materials_kg[usize::from(hut_materials::TIMBER)];
        assert!((left[0] - timber / 2.0).abs() < 1e-9);
        assert!((left[1] - wattle).abs() < 1e-9);
        // By good: timber for the frame's other half and the walls, less the 100 kg in store.
        let need = work.need_by_good(&def.materials, Stage::Roof, &[100.0, 0.0], 2);
        assert!((need[0] - (timber / 2.0 + wattle - 100.0)).abs() < 1e-9);
        // The frame needs only the timber slot: all the timber at hand is there for it, and it
        // allows as many hours as it has wood for.
        let held = work.held_by_slot(&def.materials, &[100.0, 0.0]);
        assert_eq!(held, vec![100.0, 0.0, 0.0]);
        let per_hour = timber / frame.labour_h;
        assert!((work.workable_h(&held) - 100.0 / per_hour).abs() < 1e-9);
        // The household's own building gives the same figures.
        let b = Building {
            stage: Stage::Frame.index() as u8,
            work_h: work.done_h as f32,
            ..Building::new(
                PermanentId::from_raw(3).expect("non-zero"),
                PermanentId::from_raw(2).expect("non-zero"),
                PermanentId::from_raw(4).expect("non-zero"),
                spec,
                SimTime::ZERO,
            )
        };
        let of = HomeWork::of(&b, e.stages.clone());
        assert!((of.hours_left(Stage::Roof) - work.hours_left(Stage::Roof)).abs() < 1e-3);
        // Finished, nothing is left and nothing can be done.
        work.stage = Stage::ALL.len();
        assert_eq!(work.hours_left(Stage::Finish), 0.0);
        assert_eq!(work.workable_h(&[1e9; 3]), 0.0);
    }

    #[test]
    fn the_roof_is_wanted_before_winter_and_presses_harder_as_it_nears() {
        // Begun on 1 March of the first year (day 59): wanted by day 304 of that year.
        assert_eq!(roof_deadline(59, 304), 304);
        // Begun in December: by day 304 of the next year.
        assert_eq!(roof_deadline(340, 304), 365 + 304);
        // 400 hours, with half of 15 hours a day to spare: plenty of time in March, pressing by
        // October, and overdue after the deadline stays overdue.
        let march = urgency(400.0, 304, 15.0, 59);
        let october = urgency(400.0, 304, 15.0, 290);
        assert!(march < 0.3 && october > 3.0, "{march} {october}");
        assert_eq!(urgency(400.0, 304, 15.0, 400), 400.0 / 7.5);
        assert_eq!(urgency(0.0, 304, 15.0, 100), 0.0);
    }

    #[test]
    fn pots_are_wanted_for_food_on_floors_under_a_roof_and_add_no_room() {
        use crate::params::{Eaten, StoreDef};
        let good = |id: &str, purpose, kcal, half, sheltered| GoodDef {
            fuel: None,
            power: None,
            light: None,
            holder: None,
            telegraph: None,
            lift: None,
            beast: None,
            money: None,
            id: id.to_owned(),
            name: id.to_owned(),
            purpose,
            kcal_per_kg: kcal,
            half_life_days: half,
            sheltered_half_life_days: sheltered,
            eaten: Eaten::Never,
            cook_wood_kg: 0.0,
            shared: false,
            reserve_for: None,
            tool: None,
            timber: None,
            store: None,
            fire: None,
        };
        let goods = vec![
            good("grain", GoodUse::Food, 3340.0, 1560.0, 4932.0),
            GoodDef {
                fuel: None,
                power: None,
                light: None,
                holder: None,
                telegraph: None,
                lift: None,
                beast: None,
                store: Some(StoreDef { keeps_kg: 15.0 }),
                ..good("pot", GoodUse::Store, 0.0, 1100.0, 0.0)
            },
        ];
        let keeping = Keeping {
            raised_kg: 0.0,
            roofed_kg: 100.0,
            raised_factor: 2.0,
        };
        // 160 kg of grain: the 100 kg on the floor under the roof would keep better in seven
        // pots, and the next moves 15 kg of it from the floor into a pot; the 60 kg in the open
        // gains nothing, as pots stand under the roof.
        let (want, kcal) = pots_wanted(&[160.0, 0.0], &goods, &keeping, true, 15.0, 1095.0);
        assert_eq!(want, 7.0);
        let floor = 0.5f64.powf(1095.0 / 4932.0);
        let raised = 0.5f64.powf(1095.0 / (4932.0 * 2.0));
        assert!(
            (kcal - 15.0 * (raised - floor) * 3340.0).abs() < 1.0,
            "{kcal}"
        );
        // Pots already held keep part of the floor's room as a raised floor would: four of them
        // leave three to make, and add no room.
        let with_pots = keeping.with_stores(&[160.0, 4.0], &goods);
        assert_eq!((with_pots.raised_kg, with_pots.roofed_kg), (60.0, 40.0));
        let (fewer, _) = pots_wanted(&[160.0, 4.0], &goods, &with_pots, true, 15.0, 1095.0);
        assert_eq!(fewer, 3.0);
        // More pots than the roof has room for keep only what it has room for.
        let crowded = keeping.with_stores(&[160.0, 20.0], &goods);
        assert_eq!((crowded.raised_kg, crowded.roofed_kg), (100.0, 0.0));
        // No roof to keep pots under, or nothing that keeps better in them: none.
        assert_eq!(
            pots_wanted(&[160.0, 0.0], &goods, &keeping, false, 15.0, 1095.0),
            (0.0, 0.0)
        );
        let all_raised = Keeping {
            raised_kg: 200.0,
            ..keeping
        };
        assert_eq!(
            pots_wanted(&[160.0, 0.0], &goods, &all_raised, true, 15.0, 1095.0),
            (0.0, 0.0)
        );
    }

    #[test]
    fn fire_caution_selects_tile_and_mass_wall() {
        use civ_grammar::FrameRules;
        let frame_rules = FrameRules {
            bays: (1, 8),
            bay_cm: (200, 400),
            width_cm: (400, 700),
            storeys: (1, 2),
            eave_cm: (180, 300),
            pitch_centideg: (4500, 5500),
            joist_cm: (8, 25),
            post_cm: (12, 30),
            overhang_cm: (20, 120),
            floor_raise_cm: (0, 0),
            wall_cm: (10, 25),
            lofts: true,
            ground_use: civ_grammar::SpaceUse::Living,
            upper_use: civ_grammar::SpaceUse::Living,
            posthole_depth_cm: 60,
            beam_cm: 15,
            rafter_cm: 10,
            rafter_spacing_cm: 50,
            joist_spacing_cm: 40,
            decking_cm: 3,
            thatch_thickness_cm: 20,
            hearth_cm: 80,
            door_cm: 90,
            floor_base_m2: 15.0,
            floor_m2_per_sleeper: 4.0,
            work_m2_per_worker: 5.0,
            store_kg_per_m2: 200.0,
            loft_kg_per_m2: 100.0,
            living_kg_per_m2: 50.0,
            timber_kg_per_m3: 700.0,
            frame_kg_per_m3: 0.0,
            concrete_kg_per_m3: 0.0,
            bar_kg_per_m3: 0.0,
            concrete_h_per_m3: 0.0,
            encasement_kg_per_m3: 0.0,
            encasement_h_per_m3: 0.0,
            encasement_min: 0.0,
            groundwork_h_per_m2: 0.5,
            posthole_h: 2.0,
            post_h: 4.0,
            beam_h_per_m: 1.0,
            rafter_h: 1.5,
            joist_h_per_m: 0.5,
            wattle_h_per_m2: 1.0,
            daub_h_per_m3: 5.0,
            thatch_h_per_m2: 1.5,
            finish_h_per_m2: 0.5,
            decking_h_per_m2: 1.0,
            ladder_h: 3.0,
            wattle_kg_per_m2: 15.0,
            thatch_kg_per_m2: 20.0,
            ladder_kg: 25.0,
            mass_wall_cm: (30, 90),
            masonry: [civ_grammar::Masonry {
                h_per_m3: 20.0,
                kg_per_m3: 1800.0,
                strength_pa: 1.5e6,
            }; 3],
        };
        let def = BuildingDef {
            id: "core:building/longhouse".into(),
            name: "Longhouse".into(),
            use_: PlotUse::Dwelling,
            rules: ProgramRules::Frame(Box::new(frame_rules)),
            materials: vec![0, 0, 1, 0],
            eave_cm: 200,
            pitch_centideg: 4500,
            roof_by_day: 304,
            technique: None,
            design: Some(crate::params::FrameDesign {
                bay_cm: 250,
                width_cm: 500,
                post_cm: 15,
                wall_cm: 15,
                overhang_cm: 50,
                floor_raise_cm: 0,
                joist_cm: 15,
            }),
            shapes: Vec::new(),
            skill: None,
            upkeep: crate::params::Upkeep::default(),
            systems: [None; 5],
            when: Default::default(),
        };
        let good = |id: &str| GoodDef {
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
            purpose: GoodUse::Material,
            kcal_per_kg: 0.0,
            half_life_days: 0.0,
            sheltered_half_life_days: 0.0,
            eaten: crate::params::Eaten::Never,
            cook_wood_kg: 0.0,
            shared: false,
            reserve_for: None,
            tool: None,
            timber: None,
            store: None,
            fire: None,
        };
        let goods = vec![
            good("core:good/timber"),
            good("core:good/thatch"),
            good("core:good/roof_tile"),
        ];
        let shape = Shape::Bays {
            bays: 3,
            storeys: 1,
            lofts: 0,
        };

        // Shapes on less ground that give no less floor (M8d slice CZ): fewer bays, more storeys.
        let mut def = def;
        def.shapes = shapes(&def, &goods);
        let wide = Shape::Bays {
            bays: 4,
            storeys: 1,
            lofts: 0,
        };
        let need = HomeNeed {
            residents: 4,
            storage_kg: 0.0,
        };
        let floor = |s: Shape| {
            def.shapes
                .iter()
                .find(|c| c.shape == s)
                .map(|c| c.floor_m2)
                .expect("a shape")
        };
        let compact = compact_alternatives(&def, wide, &need, 25.0, &|_| true);
        assert!(!compact.is_empty() && compact.len() <= COMPACT_SHAPES);
        let bays = |s: Shape| match s {
            Shape::Bays { bays, .. } => bays,
            Shape::Round { .. } => 0,
        };
        for s in &compact {
            assert!(bays(*s) < 4, "{s:?}");
            assert!(floor(*s) + 1e-9 >= floor(wide), "{s:?}");
        }
        assert!(
            compact.windows(2).all(|w| bays(w[0]) <= bays(w[1])),
            "least ground first"
        );
        assert!(compact_alternatives(&def, wide, &need, 25.0, &|_| false).is_empty());

        // Without fire caution: thatch covering and wattle walls (wall_kind = 0, footing = 0).
        let normal = design_cautious(&def, &goods, shape, (0.0, 0.0), None, 1.0, None, None)
            .expect("normal design");
        assert_eq!(normal.params[frame_params::WALL_KIND], 0);
        assert_eq!(normal.params[frame_params::FOOTING], 0);
        assert_eq!(
            normal.materials[frame_materials::COVERING as usize],
            "core:good/thatch"
        );

        // Fire caution for thatch with firing technique known -> tile covering!
        let fire_tile = FireDesign {
            caution_thatch: 1.5,
            knows_firing: true,
            ..Default::default()
        };
        let tiled = design_cautious(
            &def,
            &goods,
            shape,
            (0.0, 0.0),
            None,
            1.0,
            None,
            Some(fire_tile),
        )
        .expect("tiled design");
        assert_eq!(
            tiled.materials[frame_materials::COVERING as usize],
            "core:good/roof_tile"
        );
        assert_eq!(tiled.params[frame_params::WALL_KIND], 0);

        // Fire caution for wattle with rubble technique known -> rubble mass wall (kind 1, footing 1)!
        let fire_rubble = FireDesign {
            caution_wattle: 1.5,
            knows_rubble: true,
            ..Default::default()
        };
        let rubble = design_cautious(
            &def,
            &goods,
            shape,
            (0.0, 0.0),
            None,
            1.0,
            None,
            Some(fire_rubble),
        )
        .expect("rubble design");
        assert_eq!(rubble.params[frame_params::WALL_KIND], 1);
        assert_eq!(rubble.params[frame_params::FOOTING], 1);
        // Under frame version 3 a mass wall takes the program's own least thickness (30 cm), and
        // caution thickens it by its square root, within the program's range.
        assert_eq!(rubble.version, civ_grammar::FRAME_DESIGN_VERSION);
        assert_eq!(rubble.params[frame_params::WALL_CM], 30);
        let wary = design_cautious(
            &def,
            &goods,
            shape,
            (0.0, 0.0),
            None,
            4.0,
            None,
            Some(fire_rubble),
        )
        .expect("a wary rubble design");
        assert_eq!(wary.params[frame_params::WALL_CM], 60, "30 cm × √4");
        assert!(civ_grammar::expand(&wary, &def.rules).is_ok());
        // Two storeys of rubble are tied at each floor only where tied masonry is known.
        let tall = Shape::Bays {
            bays: 3,
            storeys: 2,
            lofts: 0,
        };
        let design = |knows_ties: bool| {
            design_cautious(
                &def,
                &goods,
                tall,
                (0.0, 0.0),
                None,
                1.0,
                None,
                Some(FireDesign {
                    knows_systems: [false, false, knows_ties, false, false],
                    ..fire_rubble
                }),
            )
            .expect("two storeys of rubble")
        };
        assert_eq!(design(false).params[frame_params::TIES], 0);
        let tied = design(true);
        assert_eq!(tied.params[frame_params::TIES], 1);
        assert_eq!(
            rubble.params[frame_params::TIES],
            0,
            "one storey is not tied"
        );
        let e = civ_grammar::expand(&tied, &def.rules).expect("tied rubble expands");
        assert!(
            e.groups
                .iter()
                .any(|g| g.kind == civ_grammar::GroupKind::Ties)
        );

        // Fire caution for wattle with mud brick known -> mud brick mass wall (kind 2, footing 1)!
        let fire_mud = FireDesign {
            caution_wattle: 1.5,
            knows_mud_brick: true,
            ..Default::default()
        };
        let mud = design_cautious(
            &def,
            &goods,
            shape,
            (0.0, 0.0),
            None,
            1.0,
            None,
            Some(fire_mud),
        )
        .expect("mud brick design");
        assert_eq!(mud.params[frame_params::WALL_KIND], 2);
        assert_eq!(mud.params[frame_params::FOOTING], 1);

        // Fire caution with firing and lime burning -> fired brick mass wall (kind 3, footing 1) and tile!
        let fire_brick_tile = FireDesign {
            caution_thatch: 1.5,
            caution_wattle: 1.5,
            knows_firing: true,
            knows_lime: true,
            ..Default::default()
        };
        let brick_tile = design_cautious(
            &def,
            &goods,
            shape,
            (0.0, 0.0),
            None,
            1.0,
            None,
            Some(fire_brick_tile),
        )
        .expect("brick tile design");
        assert_eq!(brick_tile.params[frame_params::WALL_KIND], 3);
        assert_eq!(brick_tile.params[frame_params::FOOTING], 1);
        assert_eq!(
            brick_tile.materials[frame_materials::COVERING as usize],
            "core:good/roof_tile"
        );

        // A steel skeleton (ADR-0037 §3): offered where the program names a frame material and
        // density and its builders know it, and taken only when it is the cheaper design.
        let skeleton_def = |frame_kg_per_m3: f64| {
            let mut d = def.clone();
            d.materials.push(3);
            if let ProgramRules::Frame(r) = &mut d.rules {
                r.frame_kg_per_m3 = frame_kg_per_m3;
            }
            d
        };
        let mut goods = goods;
        goods.push(good("core:good/steel_section"));
        let knows = |skeleton: bool| FireDesign {
            knows_systems: [false, false, false, skeleton, false],
            ..Default::default()
        };
        let designed = |d: &BuildingDef, fire: Option<FireDesign>| {
            design_cautious(d, &goods, shape, (0.0, 0.0), None, 1.0, None, fire).expect("a design")
        };
        let timber = designed(&def, None);
        assert_eq!(timber.version, civ_grammar::FRAME_DESIGN_VERSION);
        // Not known, or no density: the timber design as ever, its four materials.
        for (d, fire) in [
            (skeleton_def(1119.0), None),
            (skeleton_def(1119.0), Some(knows(false))),
            (skeleton_def(0.0), Some(knows(true))),
            (def.clone(), Some(knows(true))),
        ] {
            assert_eq!(designed(&d, fire), timber);
        }
        // Known and dearer: steel heavier than the timber it replaces, at the same labour.
        assert_eq!(designed(&skeleton_def(1119.0), Some(knows(true))), timber);
        // Known and cheaper (a lighter frame than timber): taken, as version 4.
        let light = skeleton_def(300.0);
        let steel = designed(&light, Some(knows(true)));
        assert_eq!(steel.version, SKELETON_VERSION);
        assert_eq!(CONCRETE_VERSION, civ_grammar::FRAME_VERSION);
        assert_eq!(steel.params[frame_params::POST_SYSTEM], 2);
        assert_eq!(steel.materials.len(), frame_materials::COUNT_V4);
        assert_eq!(
            steel.materials[usize::from(frame_materials::FRAME)],
            "core:good/steel_section"
        );
        assert!(cheaper(&steel, &timber, &light.rules));
        assert!(!cheaper(&timber, &steel, &light.rules));
        // With mass walls, never.
        let rubble = designed(
            &light,
            Some(FireDesign {
                caution_wattle: 2.0,
                knows_rubble: true,
                ..knows(true)
            }),
        );
        assert_eq!(rubble.version, civ_grammar::FRAME_DESIGN_VERSION);
        assert_eq!(rubble.params[frame_params::POST_SYSTEM], 0);
        // Above four storeys only a skeleton stands (ADR-0042 §3): taken where it is known and
        // the program allows the storeys, however dear; otherwise the design is the timber one,
        // which its version refuses.
        let mut tall = skeleton_def(1119.0);
        if let ProgramRules::Frame(r) = &mut tall.rules {
            r.storeys = (1, civ_grammar::MAX_STOREYS_V4);
        }
        let six = |fire: Option<FireDesign>| {
            design_cautious(
                &tall,
                &goods,
                Shape::Bays {
                    bays: 2,
                    storeys: 6,
                    lofts: 0,
                },
                (0.0, 0.0),
                None,
                1.0,
                None,
                fire,
            )
            .expect("a design")
        };
        let steel = six(Some(knows(true)));
        assert_eq!(steel.version, SKELETON_VERSION);
        assert_eq!(steel.params[frame_params::STAIR], 1);
        assert!(expand(&steel, &tall.rules).is_ok());
        let timber = six(Some(knows(false)));
        assert_eq!(timber.version, civ_grammar::FRAME_DESIGN_VERSION);
        assert!(expand(&timber, &tall.rules).is_err());

        // A concrete frame (frame version 5), on the skeleton's terms: offered where the program
        // names concrete and bar beside the skeleton's slot, gives its figures and its builders
        // know it; taken only when it is the cheaper design or the only one so tall.
        goods.push(good("core:good/concrete"));
        goods.push(good("core:good/reinforcing_bar"));
        let concrete_def = |kg: f64, h: f64| {
            let mut d = skeleton_def(1119.0);
            d.materials.extend([4, 5]);
            if let ProgramRules::Frame(r) = &mut d.rules {
                r.concrete_kg_per_m3 = kg;
                r.bar_kg_per_m3 = kg / 20.0;
                r.concrete_h_per_m3 = h;
            }
            d
        };
        let cast_knows = |known: bool| FireDesign {
            knows_systems: [false, false, false, false, known],
            ..Default::default()
        };
        let designed = |d: &BuildingDef, fire: Option<FireDesign>| {
            design_cautious(d, &goods, shape, (0.0, 0.0), None, 1.0, None, fire).expect("a design")
        };
        let timber = designed(&def, None);
        // Not known, no figures, or dearer (concrete far heavier than timber): the timber design.
        for (d, fire) in [
            (concrete_def(2250.0, 25.0), None),
            (concrete_def(2250.0, 25.0), Some(cast_knows(false))),
            (concrete_def(0.0, 25.0), Some(cast_knows(true))),
            (concrete_def(2250.0, 25.0), Some(cast_knows(true))),
        ] {
            assert_eq!(designed(&d, fire), timber);
        }
        // Known and cheaper (a frame lighter and quicker than timber's, as no real one is): taken,
        // as version 5, naming the skeleton's, the concrete's and the bar's goods.
        let light = concrete_def(100.0, 0.1);
        let cast = designed(&light, Some(cast_knows(true)));
        assert_eq!(cast.version, CONCRETE_VERSION);
        assert_eq!(cast.params[frame_params::POST_SYSTEM], 3);
        assert_eq!(cast.materials.len(), frame_materials::COUNT_V5);
        assert_eq!(
            cast.materials[usize::from(frame_materials::CONCRETE)..],
            ["core:good/concrete", "core:good/reinforcing_bar"]
        );
        assert!(cheaper(&cast, &timber, &light.rules));
        // Above four storeys, where only a frame of steel or concrete stands: taken however dear.
        let mut tall = concrete_def(2250.0, 25.0);
        if let ProgramRules::Frame(r) = &mut tall.rules {
            r.storeys = (1, civ_grammar::MAX_STOREYS_V4);
        }
        let six = design_cautious(
            &tall,
            &goods,
            Shape::Bays {
                bays: 2,
                storeys: 6,
                lofts: 0,
            },
            (0.0, 0.0),
            None,
            1.0,
            None,
            Some(cast_knows(true)),
        )
        .expect("a design");
        assert_eq!(six.version, CONCRETE_VERSION);
        assert!(expand(&six, &tall.rules).is_ok());

        // A program whose own technique opens a system is built with it (slice B21), whatever its
        // builders fear; one whose technique is another's, or none, is not, though it may be
        // opened to it.
        goods.push(good("core:good/stone"));
        let of = |technique: Option<usize>, systems: [Option<usize>; 5]| {
            let mut d = def.clone();
            d.technique = technique;
            d.systems = systems;
            d
        };
        let two = Shape::Bays {
            bays: 3,
            storeys: 2,
            lofts: 0,
        };
        let built = |d: &BuildingDef, s: Shape, fire: Option<FireDesign>| {
            design_cautious(d, &goods, s, (0.0, 0.0), None, 1.0, None, fire).expect("a design")
        };
        let systems = |spec: &BuildingSpec| {
            (
                spec.params[frame_params::ROOF_SYSTEM],
                spec.params[frame_params::POST_SYSTEM],
            )
        };
        let both = [Some(1), Some(2), None, None, None];
        for d in [of(None, [None; 5]), of(None, both), of(Some(0), both)] {
            assert_eq!(built(&d, shape, None), built(&def, shape, None));
            assert_eq!(built(&d, two, None), built(&def, two, None));
        }
        let trussed = of(Some(1), both);
        assert_eq!(systems(&built(&trussed, shape, None)), (1, 0));
        assert_eq!(systems(&built(&trussed, two, None)), (1, 0));
        let storeyed = of(Some(2), both);
        assert_eq!(
            systems(&built(&storeyed, shape, None)),
            (0, 0),
            "one storey has no posts to set one on another"
        );
        let posts = built(&storeyed, two, None);
        assert_eq!(systems(&posts), (0, 1));
        // Mass walls stand instead of posts; made in what is at hand, its posts carry it again.
        let walled = built(&storeyed, two, Some(fire_rubble));
        assert_eq!(walled.params[frame_params::WALL_KIND], 1);
        assert_eq!(systems(&walled), (0, 0));
        let plain = at_hand(&walled, &storeyed, &goods, true, true).expect("wattle and daub");
        assert_eq!(plain.params[frame_params::WALL_KIND], 0);
        assert_eq!(plain, posts);
        let old = built(&def, two, Some(fire_rubble));
        let plain = at_hand(&old, &def, &goods, true, true).expect("wattle and daub");
        assert_eq!(systems(&plain), (0, 0));
        for (d, spec) in [
            (&trussed, built(&trussed, shape, None)),
            (&storeyed, posts),
            (&storeyed, walled),
        ] {
            assert!(expand(&spec, &d.rules).is_ok(), "{spec:?}");
        }
    }
}
