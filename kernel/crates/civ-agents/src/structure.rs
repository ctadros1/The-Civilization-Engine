//! Loads, margins and what shows of them (ADR-0009 §5; M3b slice P): what each component group of
//! a building carries, how near it is to giving way, and whether it sags or shows the strain.
//! Margins are derived from the expansion, the condition and the loads whenever they are needed,
//! and never saved.
//!
//! Beams, joists and rafters are simply supported members under a load spread along them:
//! bending stress from `M = W·L/8` over the section modulus, deflection `5·W·L³/(384·E·I)`, with
//! load carried for years bending them `(1 + φ)` times as far (research 11-05 §5.2, §2.4). Posts
//! carry their share of the building's weight against buckling (Euler's load, reduced for
//! crooked posts and loose joints) or crushing, whichever comes first. A group's quality scales
//! what it can carry; what it has lost scales its section's strength by `(1 − x)³` in bending and
//! `(1 − x)⁴` in buckling (11-05 §5.1).
//!
//! Nothing here decides who builds, loads or mends what.

use civ_grammar::{Expansion, Group, GroupKind, Level};
use civ_land::{GroupCondition, GroupState};

/// Standard gravity, m/s².
pub const G: f64 = 9.81;

/// A member's own weight: oak at 760 kg/m³ (research 11-08 §2.1).
const TIMBER_KG_M3: f64 = 760.0;

/// The margin below which a group shows the strain: it creaks, cracks or leans (a tuning value).
pub const STRAIN_SHOWS: f64 = 1.5;

/// Deflection over span past which a member visibly sags: 11-05 §2.4's screen of L/180, a
/// serviceability limit, never a failure. It is checked on members that carry lofts, floors and
/// beams, where a sag hinders their use. A roof frame's bow under its covering is not: 11-05 §2.4
/// gives the screen as a later engineering analogue, not as past practice, and thatched rafters
/// bow without harm, so a roof frame shows only its strain.
pub const SAG_SHOWS: f64 = 1.0 / 180.0;

/// How far short of Euler's load a real post buckles: crooked poles and loose joints (11-05 §5.2
/// asks for an imperfection model; a tuning value).
pub const POST_IMPERFECTION: f64 = 0.5;

/// Most a version 3 mass wall's restrained height may be over its thickness and the wall stand
/// at all: EN 1996-1-1 §5.5.4's limit of 27, a design prior (research 11-05 gives height over
/// thickness only as a vulnerability scale, much poorer above 9 to 12).
pub const MOST_SLENDERNESS: f64 = 27.0;

/// What a truss's heel joint, where a principal rafter meets the tie, holds against the roof's
/// thrust, newtons: a design prior for a pegged and notched joint (ADR-0031 §2), logged as such.
pub const TRUSS_JOINT_N: f64 = 20_000.0;

/// A timber as the members of a building are made of it (research 11-05 §2.3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Timber {
    /// Bending strength (modulus of rupture), pascals.
    pub bending_pa: f64,
    /// Strength in compression along the grain, pascals.
    pub compression_pa: f64,
    /// Stiffness (modulus of elasticity), pascals.
    pub stiffness_pa: f64,
    /// How much further a member bends under load it carries for years than at first (φ); a
    /// cast member's, loaded from [`CAST_FULL_DAYS`] on ([`Timber::at_age`]).
    pub creep: f64,
    /// The share of its strength it keeps under load carried for years.
    pub sustained: f64,
    /// A cubic metre's weight, kilograms: what a mass wall above weighs (frame version 3).
    pub density_kg_m3: f64,
    /// The share of its strength a bare member keeps once its building has burnt out (ADR-0037
    /// §5): steel softened by the fire. `None` for a material that chars instead (ADR-0022 §5).
    pub burnt_keeps: Option<f64>,
    /// How a cast member gains its strength with age (frame version 5); `None` for a material
    /// as strong the day it is put in place as ever after.
    pub cast: Option<Cast>,
    /// Minutes of a fully involved fire it keeps its strength through, protected by its own
    /// cover (concrete's; ADR-0037 §5); 0 for a material bare to it.
    pub protection_min: f64,
}

/// How a cast member gains its strength (frame version 5): its forms carry it for `strip_days`
/// after it is cast; from then it carries by itself at `days / (a_days + b × days)` of its full
/// strength, at most all of it (the form of ACI 209's curve for moist-cured concrete; research
/// 11-14 §2.1 gives 0.74 of the 28-day strength at 7 days).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cast {
    /// Days its forms carry it before they are stripped.
    pub strip_days: f64,
    /// The curve's days.
    pub a_days: f64,
    /// The curve's share per day of age.
    pub b: f64,
}

impl Cast {
    /// The share of its full strength a member cast `days` ago carries by itself: all of it while
    /// its forms hold it.
    pub fn share(&self, days: f64) -> f64 {
        if days < self.strip_days {
            1.0
        } else {
            (days / (self.a_days + self.b * days).max(1e-9)).clamp(0.0, 1.0)
        }
    }
}

/// The power of a cast member's share of its full strength that gives its share of its full
/// stiffness: ACI 209R-92's Eq. 2-5 takes the modulus at an age from the square root of the
/// strength at that age, the same curve [`Cast::share`] follows; CEB-FIP Model Code 1990's
/// `β_E = β_cc^0.5` agrees (Eurocode 2's 0.3 is the stiffer reading; research 11-15 §2).
pub const CAST_STIFFNESS_POWER: f64 = 0.5;

/// The age, days, whose strength, stiffness and creep a cast good's content gives: 28 days, the
/// codes' standard age (the kernel's curve reaches its full strength at about 27).
pub const CAST_FULL_DAYS: f64 = 28.0;

/// How a cast member's creep falls with its age at loading: ACI 209R-92's age-of-loading factor
/// for moist-cured concrete, `1.25 t^-0.118` (ACI 209.2R-08 Eq. A-22), taken relative to
/// [`CAST_FULL_DAYS`], so a member loaded at a week creeps 1.18 times as far as one loaded at 28
/// days (research 11-15 §5; CEB-FIP MC90's steeper `β(t0)` gives 1.30).
pub const CAST_CREEP_POWER: f64 = 0.118;

impl Timber {
    /// What a member of this material put in place at `installed` carries at `now`: a cast one
    /// weaker in bending and crushing while it is young ([`Cast::share`]), less stiff, by that
    /// share to [`CAST_STIFFNESS_POWER`], so it buckles, sags and sways more, and creeping
    /// further under its load, as one loaded at that age does ([`CAST_CREEP_POWER`]), so it sags
    /// more again; any other as ever. The kernel keeps no history of when a load came on, so a
    /// day's load is read as put on at the member's age that day. In its forms it is carried,
    /// and from [`CAST_FULL_DAYS`] it creeps as authored.
    pub fn at_age(self, installed: civ_core::SimTime, now: civ_core::SimTime) -> Timber {
        let Some(cast) = self.cast else {
            return self;
        };
        let days = (now.minutes() - installed.minutes()).max(0) as f64
            / civ_core::time::MINUTES_PER_DAY as f64;
        let share = cast.share(days);
        let creep = if days < cast.strip_days {
            self.creep
        } else {
            // A day at least: the codes read creep from loading at a day old (MC90).
            self.creep
                * (CAST_FULL_DAYS / days.max(1.0))
                    .powf(CAST_CREEP_POWER)
                    .max(1.0)
        };
        Timber {
            bending_pa: self.bending_pa * share,
            compression_pa: self.compression_pa * share,
            stiffness_pa: self.stiffness_pa * share.powf(CAST_STIFFNESS_POWER),
            creep,
            ..self
        }
    }
}

/// What presses on a building now, pascals on the area each acts on.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Loads {
    /// The roof covering's own weight, per square metre of roof slope (carried for years).
    pub covering_pa: f64,
    /// The weather on the roof, per square metre of plan: the month's storm on its day and the
    /// snow lying on it (passing; ADR-0012 §5).
    pub peak_pa: f64,
    /// Goods in its lofts, per square metre of loft (carried for years).
    pub loft_pa: f64,
    /// Goods on a raised floor, per square metre of it (carried for years).
    pub raised_pa: f64,
    /// Goods on an upper storey's floor, per square metre of it (carried for years).
    pub upper_pa: f64,
    /// People and what they carry on a floor off the ground, per square metre (passing).
    pub live_pa: f64,
    /// The whole weight of a frame's mass infill, newtons (frame version 5; carried for years):
    /// the frame's posts carry it, as each storey's beams take its storey's ([`infill_weight_n`]).
    pub infill_n: f64,
    /// What a cased steel skeleton's casing weighs, kilograms a cubic metre of its members'
    /// envelope (frame version 5's encasement, ADR-0037 §5; [`casing_kg_m3`]): its program's
    /// `encasement_kg_per_m3`, the figure its frame stage's concrete is reckoned at, so the
    /// members weigh what was cast round them. 0 for a bare skeleton or any other building. It
    /// is the members' own weight, not a load, but rides here as the infill's does: the checks
    /// see only the expansion, which does not say whether its skeleton is cased.
    pub casing_kg_m3: f64,
    /// What a steel skeleton's members weigh, kilograms a cubic metre of their envelope (frame
    /// versions 4 and 5, ADR-0037 §4; [`frame_kg_m3`]): its program's `frame_kg_per_m3`, steel's
    /// density over an I-section's share of the envelope, the figure its frame stage's steel is
    /// reckoned at. 0 where not given, when they weigh timber's. It rides here as the casing's
    /// does: the checks see only the expansion, which carries no program's figures.
    pub frame_kg_m3: f64,
}

/// How near a group is to giving way under its loads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Margin {
    /// What it can carry over what it must, in its mode: bending for beams, joists and rafters,
    /// buckling or crushing for posts. Infinite for a group nothing loads this way.
    pub strength: f64,
    /// Its members' long-term deflection over their span (0 for posts and roof frames, whose
    /// sag shows nothing: [`SAG_SHOWS`]).
    pub sag: f64,
}

impl Margin {
    /// A group that carries nothing this way.
    pub const NONE: Margin = Margin {
        strength: f64::INFINITY,
        sag: 0.0,
    };

    /// How the group stands under its loads alone: failed below a margin of 1, showing below
    /// [`STRAIN_SHOWS`] or once it sags past [`SAG_SHOWS`], otherwise sound.
    pub fn state(self) -> GroupState {
        if self.strength < 1.0 {
            GroupState::Failed
        } else if self.strength < STRAIN_SHOWS || self.sag > SAG_SHOWS {
            GroupState::Symptom
        } else {
            GroupState::Sound
        }
    }
}

/// A member's section: area (m²), section modulus (m³) and second moment of area (m⁴). Equal
/// sides are a round pole of that diameter; unequal, a sawn or split section of that width and
/// depth.
fn section(g: &Group) -> (f64, f64, f64) {
    let [w, d] = g.section_cm.map(|v| f64::from(v.max(0)) / 100.0);
    if (w - d).abs() < 1e-9 {
        let pi = std::f64::consts::PI;
        (
            pi * d * d / 4.0,
            pi * d.powi(3) / 32.0,
            pi * d.powi(4) / 64.0,
        )
    } else {
        (w * d, w * d * d / 6.0, w * d.powi(3) / 12.0)
    }
}

/// Square metres of the roof's plan: a hut's circle, or a frame's gabled roof's edge.
pub fn roof_plan_m2(e: &Expansion) -> f64 {
    let pts = &e.roof_outline;
    if pts.len() >= 3 {
        let mut twice = 0.0;
        for (i, &(x0, y0)) in pts.iter().enumerate() {
            let (x1, y1) = pts[(i + 1) % pts.len()];
            twice += f64::from(x0) * f64::from(y1) - f64::from(x1) * f64::from(y0);
        }
        (twice / 2.0).abs() * 1e-4
    } else {
        let r = f64::from(e.roof_radius_cm) / 100.0;
        std::f64::consts::PI * r * r
    }
}

/// Square metres of roof slope: its coverings' area.
fn roof_slope_m2(e: &Expansion) -> f64 {
    e.groups
        .iter()
        .filter(|g| g.kind == GroupKind::Covering)
        .map(|g| g.area_m2.max(0.0))
        .sum()
}

/// The cosine of the roof's pitch: its plan over its slopes' area (1 for a building without a
/// covering).
pub fn roof_cos(e: &Expansion) -> f64 {
    let slope = roof_slope_m2(e);
    if slope > 0.0 {
        (roof_plan_m2(e) / slope).clamp(0.0, 1.0)
    } else {
        1.0
    }
}

/// What group `g` of a building of program `def` is made of as the checks read it: the
/// `[timber]` of the good its material slot names in the program's materials, a steel skeleton's
/// slot its sections' (ADR-0037 §4); `None` for no slot or a good without one. The program's own
/// materials are read whatever a design names (slice B27): a design names only what covers the
/// roof and fills the walls, and nothing that carries load is laid in those slots but masonry,
/// whose strength is its program's figure ([`crate::rules::masonry`]).
pub fn group_timber(
    goods: &[crate::params::GoodDef],
    def: &crate::params::BuildingDef,
    g: &Group,
) -> Option<Timber> {
    g.material
        .and_then(|slot| def.materials.get(usize::from(slot)))
        .and_then(|&good| goods.get(good))
        .and_then(|good| good.timber)
}

/// A concrete frame's members' own weight over their envelope (frame version 5): reinforced
/// concrete at about 2,400 kg/m³ in a member 1.6 times the envelope's diameter, so 2.56 times its
/// area (the design prior the core's concrete `[timber]` and its programs' figures follow).
const CONCRETE_KG_M3: f64 = 6150.0;

/// A member's own weight, newtons: a cast member's at concrete's density, a steel skeleton's at
/// `loads.frame_kg_m3` over its envelope (timber's where that is not given), with a cased
/// skeleton's casing besides, at `loads.casing_kg_m3` over the same envelope (ADR-0037 §4–§5),
/// and any other's at timber's.
fn own_weight(g: &Group, loads: &Loads) -> f64 {
    use civ_grammar::frame::frame_materials::{CONCRETE, FRAME};
    let (area, _, _) = section(g);
    let density = match g.material {
        Some(CONCRETE) => CONCRETE_KG_M3,
        Some(FRAME) => {
            let steel = if loads.frame_kg_m3 > 0.0 {
                loads.frame_kg_m3
            } else {
                TIMBER_KG_M3
            };
            steel + loads.casing_kg_m3.max(0.0)
        }
        _ => TIMBER_KG_M3,
    };
    area * f64::from(g.length_cm.max(0)) / 100.0 * density * G
}

/// What casing a cubic metre of the members' envelope of building `spec` weighs, kilograms
/// ([`Loads::casing_kg_m3`]): its program's `encasement_kg_per_m3` where it is a skeleton cased
/// in concrete (frame version 5's parameter 28, `ENCASEMENT`), else 0. The grammar refuses a
/// casing anywhere but on a version 5 skeleton, and the casing is only ever on its skeleton's
/// members (the `FRAME` slot's), so [`own_weight`] adds it to those alone.
pub fn casing_kg_m3(spec: &civ_grammar::BuildingSpec, rules: &civ_grammar::ProgramRules) -> f64 {
    let cased = spec.params.get(civ_grammar::frame_params::ENCASEMENT) == Some(&1);
    match rules {
        civ_grammar::ProgramRules::Frame(r) if cased => r.encasement_kg_per_m3.max(0.0),
        _ => 0.0,
    }
}

/// What a cubic metre of a steel skeleton's members' envelope weighs in program `rules`,
/// kilograms ([`Loads::frame_kg_m3`]): its `frame_kg_per_m3`, the figure its frame stage's steel is
/// reckoned at; 0 for a program without one. Only a skeleton's members (the `FRAME` slot's) read
/// it, and the grammar refuses a skeleton in a program without the figure.
pub fn frame_kg_m3(rules: &civ_grammar::ProgramRules) -> f64 {
    match rules {
        civ_grammar::ProgramRules::Frame(r) => r.frame_kg_per_m3.max(0.0),
        _ => 0.0,
    }
}

/// The whole weight of building `e`'s mass infill, newtons ([`Loads::infill_n`]): each mass wall
/// of a frame (frame version 5; a building with posts) at its masonry's density in its program
/// `rules`; 0 for a building without posts, whose mass walls bear the building themselves.
pub fn infill_weight_n(e: &Expansion, rules: &civ_grammar::ProgramRules) -> f64 {
    if !e.groups.iter().any(|g| g.kind == GroupKind::Posts) {
        return 0.0;
    }
    e.groups
        .iter()
        .filter(|g| g.kind == GroupKind::MassWall)
        .map(|g| {
            let (_, density) = crate::rules::masonry(rules, g.spacing_cm);
            f64::from(g.section_cm[0].max(0))
                * f64::from(g.section_cm[1].max(0))
                * f64::from(g.length_cm.max(0))
                * 1e-6
                * density
                * G
        })
        .sum()
}

/// The storey a level is, 0 the first; `None` for a loft, the roof or no level.
fn storey(level: Option<Level>) -> Option<usize> {
    level?.storey_index()
}

/// The level a group's id names.
fn level_of(g: &Group) -> Option<Level> {
    Level::from_code(((g.id >> 24) & 0xff) as u8)
}

/// What one member of bending group `g` of building `e` carries, newtons spread along it, as
/// load carried for years and load in passing. `None` for a group that does not bend.
fn bending_load(g: &Group, e: &Expansion, loads: &Loads) -> Option<(f64, f64)> {
    let per = g.area_m2.max(0.0) / f64::from(g.count.max(1));
    let own = own_weight(g, loads);
    Some(match (g.kind, level_of(g)) {
        (GroupKind::RoofFrame, _) => {
            // Normal to the slope: the covering's weight, and the peak on the plan it covers.
            let c = roof_cos(e);
            (
                (loads.covering_pa * per + own) * c,
                loads.peak_pa * per * c * c,
            )
        }
        (GroupKind::LoftJoists, _) | (GroupKind::TieBeams, Some(Level::Roof)) => {
            (loads.loft_pa * per + own, 0.0)
        }
        (GroupKind::RaisedFloor, _) | (GroupKind::TieBeams, Some(Level::Ground)) => {
            (loads.raised_pa * per + own, loads.live_pa * per)
        }
        (GroupKind::FloorJoists, _) | (GroupKind::TieBeams, _) => {
            (loads.upper_pa * per + own, loads.live_pa * per)
        }
        (GroupKind::Purlins, _) => {
            // Along the slope, a bay long: the covering on its share of the slope, and the peak
            // on that share's plan.
            let c = roof_cos(e);
            (loads.covering_pa * per + own, loads.peak_pa * per * c)
        }
        (GroupKind::Trusses, _) => {
            // A principal rafter carries half its truss's plan, normal to its slope.
            let c = roof_cos(e);
            (
                (loads.covering_pa * per / 2.0 / c + own) * c,
                loads.peak_pa * per / 2.0 * c,
            )
        }
        _ => return None,
    })
}

/// The whole weight on building `e`'s posts, newtons, as load carried for years and load in
/// passing: its roof's covering and the month's peak, what its lofts and floors off the ground
/// hold, its own timber above the ground (with a cased skeleton's casing), and a frame's mass
/// infill.
fn weight_on_posts(e: &Expansion, loads: &Loads) -> (f64, f64) {
    let area = |level: Level| -> f64 {
        e.spaces
            .iter()
            .filter(|s| s.level == level)
            .map(|s| s.area_m2)
            .sum()
    };
    let raised = if e.groups.iter().any(|g| g.kind == GroupKind::RaisedFloor) {
        area(Level::Ground)
    } else {
        0.0
    };
    // Every storey above the first.
    let upper: f64 = e
        .spaces
        .iter()
        .filter(|s| s.level.above_ground())
        .map(|s| s.area_m2)
        .sum();
    let own: f64 = e
        .groups
        .iter()
        .filter(|g| {
            g.material.is_some()
                && !matches!(
                    g.kind,
                    GroupKind::Posts
                        | GroupKind::Covering
                        | GroupKind::Infill
                        | GroupKind::Floor
                        | GroupKind::MassWall
                )
        })
        .map(|g| own_weight(g, loads) * f64::from(g.count))
        .sum();
    (
        loads.covering_pa * roof_slope_m2(e)
            + loads.loft_pa * area(Level::Loft)
            + loads.raised_pa * raised
            + loads.upper_pa * upper
            + own
            + loads.infill_n,
        loads.peak_pa * roof_plan_m2(e) + loads.live_pa * (raised + upper),
    )
}

/// How near group `g` of building `e`, in condition `c`, is to giving way under `loads`, made of
/// `t` (ADR-0009 §5). Coverings, infill and floors on the ground carry nothing this way.
pub fn margin(g: &Group, c: &GroupCondition, e: &Expansion, loads: &Loads, t: &Timber) -> Margin {
    let q = f64::from(c.quality).max(0.0);
    let left = (1.0 - f64::from(c.loss)).clamp(0.0, 1.0);
    let (area, z, i) = section(g);
    let span = f64::from(g.length_cm.max(0)) / 100.0;
    if g.material.is_none() || span <= 0.0 || z <= 0.0 {
        return Margin::NONE;
    }
    let keep = t.sustained.max(1e-6);
    if g.kind == GroupKind::MassWall && e.version >= 3 {
        return mass_wall_by_storey(g, e, loads, t, q * left, keep);
    }
    if g.kind == GroupKind::MassWall {
        let total: f64 = e
            .groups
            .iter()
            .filter(|p| p.kind == GroupKind::MassWall)
            .map(|p| p.area_m2.max(0.0))
            .sum();
        if total <= 0.0 {
            return Margin::NONE;
        }
        let share = g.area_m2.max(0.0) / total / f64::from(g.count.max(1));
        let (held, passing) = weight_on_posts(e, loads);
        let demand = held * share / keep + passing * share;
        if demand <= 0.0 {
            return Margin::NONE;
        }
        let h = f64::from(g.length_cm.max(0)) / 100.0;
        let t_thick = f64::from(g.section_cm[1].max(0)) / 100.0;
        let l_len = f64::from(g.section_cm[0].max(0)) / 100.0;
        if t_thick <= 0.0 || l_len <= 0.0 {
            return Margin::NONE;
        }
        let slenderness = h / t_thick;
        let slenderness_factor = if slenderness <= 6.0 {
            1.0
        } else {
            (1.0 - (slenderness - 6.0) / 12.0).clamp(0.2, 1.0)
        };
        // The wall's strength in compression comes with `t` (its program's masonry figure).
        let fm_pa = t.compression_pa;
        let bearing_area = l_len * t_thick * left;
        let capacity = q * fm_pa * slenderness_factor * bearing_area;
        return Margin {
            strength: capacity / demand,
            sag: 0.0,
        };
    }
    if g.kind == GroupKind::Posts {
        // Its share of what the first storey's posts carry: storeyed posts above carry less
        // (frame version 3); posts through every storey are all the first's.
        let total: f64 = e
            .groups
            .iter()
            .filter(|p| p.kind == GroupKind::Posts && storey(level_of(p)) == Some(0))
            .map(|p| p.area_m2.max(0.0))
            .sum();
        if total <= 0.0 {
            return Margin::NONE;
        }
        let share = g.area_m2.max(0.0) / total / f64::from(g.count.max(1));
        let (held, passing) = weight_on_posts(e, loads);
        let demand = held * share / keep + passing * share;
        if demand <= 0.0 {
            return Margin::NONE;
        }
        let pi = std::f64::consts::PI;
        let buckling =
            pi * pi * t.stiffness_pa * i * left.powi(4) / (span * span) * POST_IMPERFECTION;
        let crushing = t.compression_pa * area * left.powi(2);
        return Margin {
            strength: q * buckling.min(crushing) / demand,
            sag: 0.0,
        };
    }
    let Some((held, passing)) = bending_load(g, e, loads) else {
        return Margin::NONE;
    };
    let demand = (held / keep + passing) * span / 8.0;
    if demand <= 0.0 {
        return Margin::NONE;
    }
    let capacity = t.bending_pa * z * q * left.powi(3);
    let stiffness = t.stiffness_pa * i * left.powi(4);
    let sag = if g.kind == GroupKind::RoofFrame {
        0.0
    } else if stiffness > 0.0 {
        5.0 * span.powi(3) / (384.0 * stiffness) * ((1.0 + t.creep) * held + passing) / span
    } else {
        f64::INFINITY
    };
    let mut strength = capacity / demand;
    if g.kind == GroupKind::Trusses {
        // The heel joint against the roof's thrust: half the truss's load over the pitch's tangent.
        let c = roof_cos(e).clamp(1e-6, 1.0);
        let tan = (1.0 - c * c).sqrt() / c;
        let per = g.area_m2.max(0.0) / f64::from(g.count.max(1));
        let load = loads.covering_pa * per / c / keep + loads.peak_pa * per;
        if load > 0.0 && tan > 0.0 {
            let thrust = load / 2.0 / tan;
            strength = strength.min(q * left * TRUSS_JOINT_N / thrust);
        }
    }
    Margin { strength, sag }
}

/// How near a version 3 mass wall of one storey is to crushing (ADR-0031 §2): it carries its
/// share of what bears on the first storey's walls by the area it carries, its own weight and
/// the walls above it on its line; it is restrained at each floor where the walls are tied and
/// otherwise stands its whole height, and past [`MOST_SLENDERNESS`] it cannot stand. `kept` is
/// its quality times what it keeps of its section.
fn mass_wall_by_storey(
    g: &Group,
    e: &Expansion,
    loads: &Loads,
    t: &Timber,
    kept: f64,
    keep: f64,
) -> Margin {
    let Some(here) = storey(level_of(g)) else {
        return Margin::NONE;
    };
    let line = g.id & 0xff;
    let walls: Vec<&Group> = e
        .groups
        .iter()
        .filter(|p| p.kind == GroupKind::MassWall)
        .collect();
    let first: f64 = walls
        .iter()
        .filter(|p| storey(level_of(p)) == Some(0))
        .map(|p| p.area_m2.max(0.0))
        .sum();
    let (h, thick, long) = (
        f64::from(g.length_cm.max(0)) / 100.0,
        f64::from(g.section_cm[1].max(0)) / 100.0,
        f64::from(g.section_cm[0].max(0)) / 100.0,
    );
    if first <= 0.0 || thick <= 0.0 || long <= 0.0 {
        return Margin::NONE;
    }
    let weight = |p: &Group| {
        f64::from(p.section_cm[0].max(0))
            * f64::from(p.section_cm[1].max(0))
            * f64::from(p.length_cm.max(0))
            * 1e-6
            * t.density_kg_m3
            * G
    };
    let on_line = |p: &&&Group| p.id & 0xff == line;
    // In a frame (version 5's mass infill) each storey's wall is carried by the frame, so it
    // bears only itself and is held at each floor.
    let framed = e.groups.iter().any(|p| p.kind == GroupKind::Posts);
    let above: f64 = if framed {
        0.0
    } else {
        walls
            .iter()
            .filter(on_line)
            .filter(|p| storey(level_of(p)).is_some_and(|s| s > here))
            .map(|p| weight(p))
            .sum()
    };
    let share = g.area_m2.max(0.0) / first;
    let (held, passing) = weight_on_posts(e, loads);
    let demand = (held * share + above + weight(g)) / keep + passing * share;
    if demand <= 0.0 {
        return Margin::NONE;
    }
    // Tied, a wall is held at each floor; untied, nothing holds it between the ground and the
    // roof, so it stands the whole height of its line.
    let tied = framed || e.groups.iter().any(|p| p.kind == GroupKind::Ties);
    let restrained = if tied {
        h
    } else {
        walls
            .iter()
            .filter(on_line)
            .map(|p| f64::from(p.length_cm.max(0)) / 100.0)
            .sum()
    };
    let slenderness = restrained / thick;
    let factor = if slenderness > MOST_SLENDERNESS {
        0.0
    } else if slenderness <= 6.0 {
        1.0
    } else {
        (1.0 - (slenderness - 6.0) / 12.0).clamp(0.2, 1.0)
    };
    Margin {
        strength: kept * t.compression_pa * factor * long * thick / demand,
        sag: 0.0,
    }
}

/// A mass wall's friction across its bed joints (ADR-0031 §3; research 11-05 §2.5: one air-lime
/// rubble calibration fitted μ = 0.558; a design prior).
pub const MASONRY_FRICTION: f64 = 0.55;

/// A sound mass wall's cohesion across its bed joints, and the bond that holds it in bending, as
/// a share of its masonry's strength in compression (research 11-05 §2.5: the same calibration
/// fitted c = 0.0815 MPa for air-lime rubble, about 0.054 of the core's 1.5 MPa; the research
/// asks for joints calibrated by kind, which the content's strengths give; a design prior). A
/// cracked wall has none.
pub const MASONRY_COHESION_SHARE: f64 = 0.054;

/// How near group `g` of building `e`, in condition `c`, is to giving way when the ground shakes
/// it sideways with a share `cs` of its weight (ADR-0031 §3; research 11-05 §5.4: `V = C_s·W`),
/// used only during an event, never daily. A mass wall overturns out of its plane once `cs`
/// passes its thickness over the height it stands unrestrained (11-05 §5.3) and what its joints'
/// bond adds while sound (`c·t²·L / 3Nh`), and slides in its plane once its shear passes
/// `μN + cA` (11-05 §2.5); `c` is its masonry's cohesion, none once `cracked`. A post bends as a
/// cantilever against its share of the shear. Other groups carry nothing this way.
///
/// The weight shaken is all [`weight_on_posts`] reckons, so a frame's mass infill
/// (`loads.infill_n`), a skeleton's steel (`loads.frame_kg_m3`) and a cased skeleton's casing
/// (`loads.casing_kg_m3`) shake with it: more mass, more shear on its posts (ADR-0037's
/// amendment of 2026-11-02). In a frame (a building
/// with posts) each storey's infill is held at each floor and bears only itself, as the daily
/// check has it ([`margin`]): it stands its storey's height and no wall above weighs on it.
/// `t` is the member's material as it is now: a caller passes a cast member's at its age
/// ([`Timber::at_age`]), as the daily check does, so a frame shaken while it cures is weaker.
pub fn lateral_margin(
    g: &Group,
    c: &GroupCondition,
    e: &Expansion,
    loads: &Loads,
    t: &Timber,
    cs: f64,
    cracked: bool,
) -> Margin {
    if cs <= 0.0 || g.material.is_none() {
        return Margin::NONE;
    }
    let q = f64::from(c.quality).max(0.0);
    let left = (1.0 - f64::from(c.loss)).clamp(0.0, 1.0);
    let (held, passing) = weight_on_posts(e, loads);
    let weight = held + passing;
    match g.kind {
        GroupKind::MassWall => {
            let walls: Vec<&Group> = e
                .groups
                .iter()
                .filter(|p| p.kind == GroupKind::MassWall)
                .collect();
            let line = g.id & 0xff;
            let thick = f64::from(g.section_cm[1].max(0)) / 100.0 * left;
            let long = f64::from(g.section_cm[0].max(0)) / 100.0;
            let here = storey(level_of(g)).unwrap_or(0);
            let on_line = |p: &&&Group| p.id & 0xff == line;
            let wall_n = |p: &Group| {
                f64::from(p.section_cm[0].max(0))
                    * f64::from(p.section_cm[1].max(0))
                    * f64::from(p.length_cm.max(0))
                    * 1e-6
                    * t.density_kg_m3
                    * G
            };
            // Unrestrained: its storey where its walls are tied or framed, else its line's whole
            // height.
            let framed = e.groups.iter().any(|p| p.kind == GroupKind::Posts);
            let tied = framed || e.groups.iter().any(|p| p.kind == GroupKind::Ties);
            let h = if tied || e.version < 3 {
                f64::from(g.length_cm.max(0)) / 100.0
            } else {
                walls
                    .iter()
                    .filter(on_line)
                    .map(|p| f64::from(p.length_cm.max(0)) / 100.0)
                    .sum()
            };
            if thick <= 0.0 || long <= 0.0 || h <= 0.0 {
                return Margin {
                    strength: 0.0,
                    sag: 0.0,
                };
            }
            // What bears on it: its share of the building's weight by the area it carries, and
            // the walls above it on its line (none in a frame, which carries them) and itself.
            let first: f64 = walls
                .iter()
                .filter(|p| storey(level_of(p)) == Some(0))
                .map(|p| p.area_m2.max(0.0))
                .sum();
            let share = if first > 0.0 {
                g.area_m2.max(0.0) / first
            } else {
                0.0
            };
            let above: f64 = if framed {
                0.0
            } else {
                walls
                    .iter()
                    .filter(on_line)
                    .filter(|p| storey(level_of(p)).is_some_and(|s| s > here))
                    .map(|p| wall_n(p))
                    .sum()
            };
            let n = weight * share + above + wall_n(g);
            let cohesion = if cracked {
                0.0
            } else {
                MASONRY_COHESION_SHARE * t.compression_pa * q
            };
            // Rocking about its foot (`t/h`), and the bond of its joints in bending while sound.
            let bond = if n > 0.0 {
                cohesion * thick * thick * long / (3.0 * n * h)
            } else {
                0.0
            };
            let out_of_plane = (thick / h + bond) / cs;
            let resist = MASONRY_FRICTION * n + cohesion * long * thick;
            let in_plane = if n > 0.0 {
                resist / (cs * n)
            } else {
                f64::INFINITY
            };
            Margin {
                strength: out_of_plane.min(in_plane),
                sag: 0.0,
            }
        }
        GroupKind::Posts => {
            // A cantilever from its foot against its share of the shear, as it shares the weight.
            let total: f64 = e
                .groups
                .iter()
                .filter(|p| p.kind == GroupKind::Posts && storey(level_of(p)) == Some(0))
                .map(|p| p.area_m2.max(0.0))
                .sum();
            if total <= 0.0 {
                return Margin::NONE;
            }
            let share = g.area_m2.max(0.0) / total / f64::from(g.count.max(1));
            let shear = cs * weight * share;
            let h = f64::from(g.length_cm.max(0)) / 100.0;
            let (_, z, _) = section(g);
            if shear <= 0.0 || h <= 0.0 {
                return Margin::NONE;
            }
            Margin {
                strength: t.bending_pa * z * q * left.powi(3) / (shear * h),
                sag: 0.0,
            }
        }
        _ => Margin::NONE,
    }
}

/// The pressure coefficient of the wind on a tall frame's face (ADR-0042 §4: windward and leeward
/// faces together; a design prior).
pub const WIND_CP: f64 = 1.3;

/// A frame's sway under the wind over its height past which it shows (ADR-0042 §4; research
/// 11-14 §1.4, §2.4: about H/500, serviceability, never a failure).
pub const DRIFT_SHOWS: f64 = 1.0 / 500.0;

/// The most storeys a frame may have and not be weighed against the wind (ADR-0042 §4).
pub const WIND_FROM_STOREYS: usize = 4;

/// How many storeys building `e` has: one more than its highest storey's index.
pub fn storeys(e: &Expansion) -> usize {
    e.spaces
        .iter()
        .filter_map(|s| s.level.storey_index())
        .max()
        .map_or(0, |t| t + 1)
}

/// The width of building `e`'s broadest face, metres: the longest side of its outline. The
/// storm is taken square on it, whatever its direction (ADR-0042 §4; a simplification).
fn face_m(e: &Expansion) -> f64 {
    let pts = &e.outline;
    (0..pts.len())
        .map(|i| {
            let ((x0, y0), (x1, y1)) = (pts[i], pts[(i + 1) % pts.len()]);
            f64::from(x1 - x0).hypot(f64::from(y1 - y0)) / 100.0
        })
        .fold(0.0, f64::max)
}

/// The posts of each storey of building `e`, the first's first, and each storey's height,
/// metres (its posts' length).
fn storey_posts(e: &Expansion) -> Vec<(Vec<&Group>, f64)> {
    let n = storeys(e);
    (0..n)
        .map(|t| {
            let posts: Vec<&Group> = e
                .groups
                .iter()
                .filter(|g| g.kind == GroupKind::Posts && storey(level_of(g)) == Some(t))
                .collect();
            let h = posts
                .iter()
                .map(|g| f64::from(g.length_cm.max(0)) / 100.0)
                .fold(0.0, f64::max);
            (posts, h)
        })
        .collect()
}

/// The wind's shear on each storey of building `e` under a gust of `q_pa` (`½ρv²`), newtons:
/// the pressure `q·Cp` on its broadest face, storey by storey, carried down to each storey by
/// those above it (ADR-0042 §4). Empty for a frame of [`WIND_FROM_STOREYS`] storeys or fewer, or
/// no gust.
pub fn wind_shears(e: &Expansion, q_pa: f64) -> Vec<f64> {
    let posts = storey_posts(e);
    if q_pa <= 0.0 || posts.len() <= WIND_FROM_STOREYS {
        return Vec::new();
    }
    let p = q_pa * WIND_CP * face_m(e);
    let mut above = 0.0;
    let mut out = vec![0.0; posts.len()];
    for t in (0..posts.len()).rev() {
        above += p * posts[t].1;
        out[t] = above;
    }
    out
}

/// How near post group `g` of building `e`, in condition `c`, made of `t`, is to giving way under
/// a gust of `q_pa` on a frame of more than [`WIND_FROM_STOREYS`] storeys (ADR-0042 §4, on
/// ADR-0031 §3's lateral mode): its storey's wind shear shared among its posts, each bent as a
/// member fixed at both ends by the skeleton's rigid joints (`M = V·h/2`). Other groups, lower
/// frames and calm days carry nothing this way.
///
/// `t` is the member's material as it is now: the daily check passes a cast member's at its age
/// ([`Timber::at_age`]), so a frame the storm meets while it cures is weaker. A frame's mass
/// infill and a cased skeleton's casing change nothing here (ADR-0037's amendment of
/// 2026-11-02): the wind's load is the gust on the building's face, and that face is already its
/// outline's broadest side ([`face_m`]), the outer face of its walls, infill or not; weight is
/// no part of this check (sway's second-order effect of weight is not reckoned).
pub fn wind_margin(g: &Group, c: &GroupCondition, e: &Expansion, t: &Timber, q_pa: f64) -> Margin {
    if g.kind != GroupKind::Posts || g.material.is_none() {
        return Margin::NONE;
    }
    let shears = wind_shears(e, q_pa);
    let Some(here) = storey(level_of(g)) else {
        return Margin::NONE;
    };
    let Some(&v) = shears.get(here) else {
        return Margin::NONE;
    };
    let count: u32 = e
        .groups
        .iter()
        .filter(|p| p.kind == GroupKind::Posts && storey(level_of(p)) == Some(here))
        .map(|p| p.count.max(1))
        .sum();
    let h = f64::from(g.length_cm.max(0)) / 100.0;
    let (_, z, _) = section(g);
    let moment = v / f64::from(count.max(1)) * h / 2.0;
    if moment <= 0.0 || z <= 0.0 {
        return Margin::NONE;
    }
    let q = f64::from(c.quality).max(0.0);
    let left = (1.0 - f64::from(c.loss)).clamp(0.0, 1.0);
    Margin {
        strength: t.bending_pa * z * q * left.powi(3) / moment,
        sag: 0.0,
    }
}

/// How far building `e` sways under a gust of `q_pa`, over its height, and the storey that sways
/// most for its height (ADR-0042 §4): each storey's shear over its posts' stiffness against
/// sway, each post fixed at both ends (`12·E·I/h³`), `stiffness` giving a post group's modulus.
/// `None` for a frame of [`WIND_FROM_STOREYS`] storeys or fewer, or no gust; a storey with no
/// stiffness sways without bound.
pub fn wind_drift(
    e: &Expansion,
    q_pa: f64,
    stiffness: impl Fn(&Group) -> Option<f64>,
) -> Option<(f64, usize)> {
    let shears = wind_shears(e, q_pa);
    if shears.is_empty() {
        return None;
    }
    let posts = storey_posts(e);
    let (mut drift, mut height) = (0.0, 0.0);
    let mut worst = (0.0, 0);
    for (t, ((groups, h), v)) in posts.iter().zip(&shears).enumerate() {
        let k: f64 = groups
            .iter()
            .map(|g| {
                let (_, _, i) = section(g);
                let modulus = stiffness(g).unwrap_or(0.0);
                12.0 * modulus * i / h.max(1e-6).powi(3) * f64::from(g.count.max(1))
            })
            .sum();
        let d = if k > 0.0 { v / k } else { f64::INFINITY };
        drift += d;
        height += h;
        if d / h.max(1e-6) > worst.0 {
            worst = (d / h.max(1e-6), t);
        }
    }
    (height > 0.0).then(|| (drift / height, worst.1))
}

#[cfg(test)]
mod tests {
    use super::*;
    use civ_core::SimTime;
    use civ_grammar::{Stage, group_id};

    #[test]
    fn a_cast_member_carries_as_its_age_lets_it() {
        let cast = Cast {
            strip_days: 7.0,
            a_days: 4.0,
            b: 0.85,
        };
        // Its forms carry it until they are stripped; then it gains along the curve, to all.
        assert_eq!(cast.share(0.0), 1.0);
        assert_eq!(cast.share(6.9), 1.0);
        assert!((cast.share(7.0) - 7.0 / (4.0 + 0.85 * 7.0)).abs() < 1e-12);
        assert!(
            (0.69..0.71).contains(&cast.share(7.0)),
            "{}",
            cast.share(7.0)
        );
        assert!(cast.share(14.0) > cast.share(7.0));
        assert_eq!(cast.share(28.0), 1.0);
        assert_eq!(cast.share(1000.0), 1.0);
        let t = Timber {
            bending_pa: 82e6,
            compression_pa: 51e6,
            stiffness_pa: 98e9,
            creep: 2.0,
            sustained: 0.85,
            density_kg_m3: 2400.0,
            burnt_keeps: Some(0.75),
            cast: Some(cast),
            protection_min: 0.0,
        };
        let day = |d: i64| civ_core::SimTime::from_minutes(d * civ_core::time::MINUTES_PER_DAY);
        let young = t.at_age(day(10), day(17));
        assert!((young.bending_pa - 82e6 * cast.share(7.0)).abs() < 1e-3);
        assert!((young.compression_pa - 51e6 * cast.share(7.0)).abs() < 1e-3);
        assert!((young.stiffness_pa - 98e9 * cast.share(7.0).sqrt()).abs() < 1e-3);
        // Loaded at a week it creeps as ACI 209R-92's age of loading has it against 28 days:
        // (28 / 7)^0.118 = 1.178 times as far, at a fortnight 1.085, and from 28 days as authored.
        assert!((young.creep - 2.0 * 4.0_f64.powf(0.118)).abs() < 1e-12);
        assert!(
            (1.17..1.19).contains(&(young.creep / 2.0)),
            "{}",
            young.creep
        );
        let fortnight = t.at_age(day(10), day(24));
        assert!((fortnight.creep - 2.0 * 2.0_f64.powf(0.118)).abs() < 1e-12);
        assert_eq!(t.at_age(day(10), day(38)).creep, 2.0);
        assert_eq!(
            t.at_age(day(10), day(10 + 400)).creep,
            2.0,
            "no less past 28 days"
        );
        assert_eq!(t.at_age(day(10), day(12)), t, "in its forms");
        assert_eq!(t.at_age(day(10), day(100)), t, "fully cured");
        // A timber, as ever.
        let oak = Timber { cast: None, ..t };
        assert_eq!(oak.at_age(day(10), day(17)), oak);
    }

    /// Green oak (11-05 §2.3), with creep of 1 (11-05 §2.4) and 0.6 of its strength kept under
    /// years of load.
    fn oak() -> Timber {
        Timber {
            bending_pa: 57e6,
            compression_pa: 24.5e6,
            stiffness_pa: 8.6e9,
            creep: 1.0,
            sustained: 0.6,
            density_kg_m3: 760.0,
            burnt_keeps: None,
            cast: None,
            protection_min: 0.0,
        }
    }

    fn sound(quality: f32) -> GroupCondition {
        GroupCondition {
            group: 0,
            quality,
            loss: 0.0,
            installed: SimTime::ZERO,
            repaired: SimTime::ZERO,
            state: GroupState::Sound,
        }
    }

    /// Joists of a loft over one bay: `count` round poles of diameter `d_cm` spanning `span_cm`,
    /// carrying `area_m2`.
    fn joists(d_cm: i32, span_cm: i32, count: u32, area_m2: f64) -> Group {
        Group {
            id: group_id(Level::Loft, Some(0), GroupKind::LoftJoists, 0),
            kind: GroupKind::LoftJoists,
            stage: Stage::Frame,
            material: Some(0),
            count,
            section_cm: [d_cm, d_cm],
            length_cm: span_cm,
            spacing_cm: 60,
            area_m2,
        }
    }

    /// A hut's expansion with `groups` in place of its own, and no spaces.
    fn expansion_with(groups: Vec<Group>) -> Expansion {
        let mut params = [0; civ_grammar::PARAMS];
        params[civ_grammar::hut_params::EAVE_CM] = 180;
        params[civ_grammar::hut_params::PITCH_CENTIDEG] = 4500;
        let spec = civ_grammar::BuildingSpec {
            program: "core:building/hut".into(),
            version: civ_grammar::HUT_VERSION,
            footprint: civ_grammar::Footprint::Round {
                x: 10_000,
                y: 10_000,
                radius: 300,
            },
            storeys: 1,
            params,
            materials: vec!["t".into(), "t".into(), "h".into()],
            style_seed: 0,
        };
        let rules = civ_grammar::ProgramRules::Hut(crate::build::tests::hut_rules());
        let mut e = civ_grammar::expand(&spec, &rules).expect("a hut");
        e.groups = groups;
        e.spaces.clear();
        e
    }

    #[test]
    fn a_loft_over_a_wide_bay_strains_where_a_narrow_one_holds() {
        // A full loft, 150 kg a square metre, on 15 cm poles 0.6 m apart.
        let loads = Loads {
            loft_pa: 150.0 * G,
            ..Loads::default()
        };
        let e = expansion_with(vec![joists(15, 500, 4, 4.0 * 0.6 * 5.0)]);
        let m = margin(&e.groups[0], &sound(0.76), &e, &loads, &oak());
        // M = W·L/8, W = 1471.5 Pa × 3 m² and the pole's own weight, at 0.6 of strength.
        let pi = std::f64::consts::PI;
        let z = pi * 0.15f64.powi(3) / 32.0;
        let own = pi * 0.15 * 0.15 / 4.0 * 5.0 * 760.0 * G;
        let w = 150.0 * G * 3.0 + own;
        let expected = 57e6 * z * f64::from(0.76f32) / ((w / 0.6) * 5.0 / 8.0);
        assert!(
            (m.strength - expected).abs() < 1e-9,
            "{} {expected}",
            m.strength
        );
        assert!(
            m.strength > STRAIN_SHOWS,
            "a 5 m loft holds: {}",
            m.strength
        );
        // Over 7 m the bending demand is about twice as much (L²): it shows the strain, and a
        // novice's poorest joists give way.
        let e = expansion_with(vec![joists(15, 700, 4, 4.0 * 0.6 * 7.0)]);
        let fair = margin(&e.groups[0], &sound(0.76), &e, &loads, &oak());
        assert!(
            fair.strength < STRAIN_SHOWS && fair.strength > 1.0,
            "{}",
            fair.strength
        );
        assert_eq!(fair.state(), GroupState::Symptom);
        let poor = margin(&e.groups[0], &sound(0.4), &e, &loads, &oak());
        assert_eq!(poor.state(), GroupState::Failed, "{}", poor.strength);
        // 15 cm poles over 7 m under a full loft bend far past L/180.
        assert!(fair.sag > SAG_SHOWS, "{}", fair.sag);
    }

    #[test]
    fn a_huts_rafters_bow_under_thatch_without_showing() {
        // A hut's roof at 45°: twenty 10 cm rafters from the eaves to the apex under thatch at
        // 30 kg/m² of slope.
        let group = |kind: GroupKind, count: u32, d_cm: i32, length_cm: i32| Group {
            id: group_id(Level::Roof, None, kind, 0),
            kind,
            stage: Stage::Frame,
            material: Some(0),
            count,
            section_cm: [d_cm, d_cm],
            length_cm,
            spacing_cm: 100,
            area_m2: 0.0,
        };
        let mut e = expansion_with(Vec::new());
        let plan = roof_plan_m2(&e);
        let slant = (plan / std::f64::consts::PI).sqrt() * std::f64::consts::SQRT_2;
        let slope = plan * std::f64::consts::SQRT_2;
        let mut rafters = group(GroupKind::RoofFrame, 20, 10, (slant * 100.0) as i32);
        rafters.area_m2 = slope;
        let mut covering = group(GroupKind::Covering, 1, 0, 0);
        covering.area_m2 = slope;
        e.groups = vec![rafters, covering];
        let r = &e.groups[0];
        let calm = Loads {
            covering_pa: 30.0 * G,
            ..Loads::default()
        };
        let m = margin(r, &sound(0.8), &e, &calm, &oak());
        // Over the years they would bend past L/180 under the thatch alone...
        let span = f64::from(r.length_cm) / 100.0;
        let (_, _, i) = section(r);
        let w = (calm.covering_pa * slope / 20.0 + own_weight(r, &calm)) * roof_cos(&e);
        let bow = 5.0 * w * span.powi(3) / (384.0 * 8.6e9 * i) * 2.0 / span;
        assert!(bow > SAG_SHOWS, "{bow}");
        // ...which shows nothing: the roof is sound on a calm day.
        assert_eq!(m.sag, 0.0);
        assert_eq!(m.state(), GroupState::Sound, "{}", m.strength);
        // What a storm does to them shows as their strain, and then as their breaking.
        let storm = |peak_pa: f64| {
            let loads = Loads { peak_pa, ..calm };
            margin(r, &sound(0.8), &e, &loads, &oak())
        };
        let mut seen = Vec::new();
        for kpa in 1..=20 {
            seen.push(storm(f64::from(kpa) * 1_000.0).state());
        }
        seen.dedup();
        assert_eq!(
            seen,
            vec![GroupState::Sound, GroupState::Symptom, GroupState::Failed]
        );
    }

    #[test]
    fn rot_takes_strength_by_the_cube_and_stiffness_by_the_fourth_power() {
        let loads = Loads {
            loft_pa: 150.0 * G,
            ..Loads::default()
        };
        let e = expansion_with(vec![joists(15, 500, 4, 6.0)]);
        let whole = margin(&e.groups[0], &sound(0.76), &e, &loads, &oak());
        let mut rotten = sound(0.76);
        rotten.loss = 0.2;
        let r = margin(&e.groups[0], &rotten, &e, &loads, &oak());
        let left = 1.0 - f64::from(0.2f32);
        assert!((r.strength / whole.strength - left.powi(3)).abs() < 1e-9);
        assert!((r.sag / whole.sag - 1.0 / left.powi(4)).abs() < 1e-9);
        // An empty loft carries only its own joists.
        let empty = margin(&e.groups[0], &sound(0.76), &e, &Loads::default(), &oak());
        assert!(empty.strength > 20.0, "{}", empty.strength);
    }

    #[test]
    fn posts_give_way_only_once_rot_has_eaten_most_of_them() {
        // A hut's twenty 12 cm posts, 1.8 m to the eaves, under 40 m² of roof.
        let posts = Group {
            id: group_id(Level::Ground, None, GroupKind::Posts, 0),
            kind: GroupKind::Posts,
            stage: Stage::Frame,
            material: Some(0),
            count: 20,
            section_cm: [12, 12],
            length_cm: 180,
            spacing_cm: 100,
            area_m2: 40.0,
        };
        let covering = Group {
            id: group_id(Level::Roof, None, GroupKind::Covering, 0),
            kind: GroupKind::Covering,
            stage: Stage::Roof,
            material: Some(2),
            count: 1,
            section_cm: [30, 30],
            length_cm: 500,
            spacing_cm: 0,
            area_m2: 56.6,
        };
        let mut e = expansion_with(vec![posts, covering]);
        e.roof_radius_cm = 357;
        let loads = Loads {
            covering_pa: 30.0 * G,
            peak_pa: 600.0,
            ..Loads::default()
        };
        let m = margin(&e.groups[0], &sound(0.76), &e, &loads, &oak());
        assert!(
            m.strength > 20.0,
            "sound posts carry a hut many times over: {}",
            m.strength
        );
        let mut rotten = sound(0.76);
        rotten.loss = 0.8;
        let r = margin(&e.groups[0], &rotten, &e, &loads, &oak());
        assert!(
            r.strength < 1.0,
            "four fifths rotted through: {}",
            r.strength
        );
        // The covering carries nothing this way.
        assert_eq!(
            margin(&e.groups[1], &sound(0.76), &e, &loads, &oak()),
            Margin::NONE
        );
    }

    /// A rubble wall's strength in compression, as the core's programs give it.
    fn rubble() -> Timber {
        Timber {
            bending_pa: 0.0,
            compression_pa: 1.5e6,
            stiffness_pa: 0.0,
            creep: 0.0,
            sustained: 1.0,
            density_kg_m3: 1900.0,
            burnt_keeps: None,
            cast: None,
            protection_min: 0.0,
        }
    }

    #[test]
    fn mass_walls_fail_by_slenderness_or_loss() {
        let wall = Group {
            id: group_id(Level::Ground, None, GroupKind::MassWall, 0),
            kind: GroupKind::MassWall,
            stage: Stage::Walls,
            material: Some(1),
            count: 1,
            section_cm: [750, 20],
            length_cm: 200,
            spacing_cm: 1,
            area_m2: 30.0,
        };
        let covering = Group {
            id: group_id(Level::Roof, None, GroupKind::Covering, 0),
            kind: GroupKind::Covering,
            stage: Stage::Roof,
            material: Some(2),
            count: 1,
            section_cm: [4, 4],
            length_cm: 500,
            spacing_cm: 0,
            area_m2: 30.0,
        };
        let e = expansion_with(vec![wall, covering]);
        let loads = Loads {
            covering_pa: 65.0 * G,
            peak_pa: 1000.0,
            ..Loads::default()
        };
        let m = margin(&e.groups[0], &sound(1.0), &e, &loads, &rubble());
        assert!(
            m.strength > 10.0,
            "sound rubble wall carries roof: {}",
            m.strength
        );
        assert_eq!(m.state(), GroupState::Sound);

        let mut worn = sound(1.0);
        worn.loss = 0.999;
        let m_worn = margin(&e.groups[0], &worn, &e, &loads, &rubble());
        assert!(
            m_worn.strength < 1.0,
            "heavily eroded wall fails: {}",
            m_worn.strength
        );
        assert_eq!(m_worn.state(), GroupState::Failed);
    }

    /// A version 3 building of four storeys of rubble walls 30 cm thick and 2.5 m high, 10 m
    /// long, on two lines, each storey's carrying half the floors above it; tied or not.
    fn four_storeys_of_rubble(tied: bool) -> Expansion {
        let mut groups = Vec::new();
        for (t, level) in [Level::Ground, Level::Upper, Level::Third, Level::Fourth]
            .into_iter()
            .enumerate()
        {
            for side in 0..2 {
                groups.push(Group {
                    id: group_id(level, None, GroupKind::MassWall, side),
                    kind: GroupKind::MassWall,
                    stage: Stage::Walls,
                    material: Some(1),
                    count: 1,
                    section_cm: [1000, 30],
                    length_cm: 250,
                    spacing_cm: 1,
                    area_m2: 30.0 + 25.0 * (3 - t) as f64,
                });
            }
            if tied {
                groups.push(Group {
                    id: group_id(level, None, GroupKind::Ties, 0),
                    kind: GroupKind::Ties,
                    stage: Stage::Walls,
                    material: Some(0),
                    count: 10,
                    section_cm: [15, 15],
                    length_cm: 250,
                    spacing_cm: 0,
                    area_m2: 0.0,
                });
            }
        }
        let mut e = expansion_with(groups);
        e.version = 3;
        e
    }

    #[test]
    fn an_untied_wall_four_storeys_high_cannot_stand_where_a_tied_one_does() {
        let loads = Loads {
            covering_pa: 30.0 * G,
            ..Loads::default()
        };
        let at = |e: &Expansion, level: Level| {
            let g = e
                .groups
                .iter()
                .find(|g| g.id == group_id(level, None, GroupKind::MassWall, 0))
                .expect("a wall");
            margin(g, &sound(1.0), e, &loads, &rubble())
        };
        // Untied, the first storey's wall stands 10 m over 30 cm: beyond h/t 27.
        let loose = four_storeys_of_rubble(false);
        assert_eq!(at(&loose, Level::Ground).strength, 0.0);
        assert_eq!(at(&loose, Level::Ground).state(), GroupState::Failed);
        // So does its top storey's: nothing holds the line between the ground and the roof.
        assert_eq!(at(&loose, Level::Fourth).strength, 0.0);
        // Tied at each floor, each storey's wall stands a storey high, and the first carries the
        // three above it: four walls of 10 × 0.3 × 2.5 m at 1,900 kg/m³ and more.
        let tied = four_storeys_of_rubble(true);
        let (first, top) = (at(&tied, Level::Ground), at(&tied, Level::Fourth));
        assert_eq!(first.state(), GroupState::Sound, "{first:?}");
        assert!(top.strength > first.strength, "{top:?} {first:?}");
        let walls_kn = 4.0 * 10.0 * 0.3 * 2.5 * 1900.0 * G / 1000.0;
        let factor = 1.0 - (2.5 / 0.3 - 6.0) / 12.0;
        let capacity_kn = 1.5e6 * factor * 10.0 * 0.3 / 1000.0;
        assert!(
            first.strength < capacity_kn / walls_kn,
            "the walls' weight bears on it"
        );
    }

    #[test]
    fn storeyed_posts_above_carry_less_than_the_first_storeys() {
        let post = |level: Level, area: f64| Group {
            id: group_id(level, None, GroupKind::Posts, 0),
            kind: GroupKind::Posts,
            stage: Stage::Frame,
            material: Some(0),
            count: 5,
            section_cm: [20, 20],
            length_cm: 250,
            spacing_cm: 250,
            area_m2: area,
        };
        let covering = Group {
            id: group_id(Level::Roof, None, GroupKind::Covering, 0),
            kind: GroupKind::Covering,
            stage: Stage::Roof,
            material: Some(2),
            count: 1,
            section_cm: [30, 30],
            length_cm: 500,
            spacing_cm: 0,
            area_m2: 60.0,
        };
        let mut e = expansion_with(vec![
            post(Level::Ground, 60.0),
            post(Level::Upper, 30.0),
            covering,
        ]);
        e.version = 3;
        let loads = Loads {
            covering_pa: 30.0 * G,
            ..Loads::default()
        };
        let m = |i: usize| margin(&e.groups[i], &sound(1.0), &e, &loads, &oak()).strength;
        assert!(
            (m(1) / m(0) - 2.0).abs() < 1e-9,
            "half the load, the same span"
        );
    }

    #[test]
    fn a_truss_is_held_by_its_members_and_its_heel_joint() {
        let truss = Group {
            id: group_id(Level::Roof, None, GroupKind::Trusses, 0),
            kind: GroupKind::Trusses,
            stage: Stage::Frame,
            material: Some(0),
            count: 5,
            section_cm: [15, 15],
            length_cm: 354,
            spacing_cm: 250,
            area_m2: 60.0,
        };
        let mut e = expansion_with(vec![truss]);
        e.version = 3;
        // A covering pitched at 45° over the roof's plan.
        let slope = roof_plan_m2(&e) / (45.0_f64).to_radians().cos();
        e.groups.push(Group {
            id: group_id(Level::Roof, None, GroupKind::Covering, 0),
            kind: GroupKind::Covering,
            stage: Stage::Roof,
            material: Some(2),
            count: 1,
            section_cm: [30, 30],
            length_cm: 500,
            spacing_cm: 0,
            area_m2: slope,
        });
        let m = |covering_kg: f64| {
            let loads = Loads {
                covering_pa: covering_kg * G,
                ..Loads::default()
            };
            margin(&e.groups[0], &sound(1.0), &e, &loads, &oak()).strength
        };
        // Under thatch it stands; under twice tile's weight it carries less, its heel joint at most
        // what the joint holds against the thrust.
        // The joint against the thrust: half the truss's 12 m² of plan, its covering kept
        // over years (0.6), over tan 45°.
        let c = roof_cos(&e);
        assert!((c - (45.0_f64).to_radians().cos()).abs() < 1e-9);
        let thrust = |kg: f64| kg * G * 12.0 / c / 0.6 / 2.0 / ((1.0 - c * c).sqrt() / c);
        assert!(m(30.0) > 1.0);
        assert!(m(130.0) < m(30.0));
        assert!(m(130.0) <= TRUSS_JOINT_N / thrust(130.0) + 1e-9);
    }

    #[test]
    fn shaking_overturns_a_slender_wall_and_slides_a_cracked_one_before_a_sound_one() {
        let loads = Loads {
            covering_pa: 30.0 * G,
            ..Loads::default()
        };
        let wall = |e: &Expansion, level: Level| {
            *e.groups
                .iter()
                .find(|g| g.id == group_id(level, None, GroupKind::MassWall, 0))
                .expect("a wall")
        };
        // Tied, each storey's wall stands 2.5 m over 30 cm: it overturns past C_s = 0.12.
        let tied = four_storeys_of_rubble(true);
        let g = wall(&tied, Level::Ground);
        let m = |cs: f64, cracked: bool| {
            lateral_margin(&g, &sound(1.0), &tied, &loads, &rubble(), cs, cracked).strength
        };
        // Out of plane governs: sliding needs at least μ / C_s, nine times over. Cracked, the
        // wall only rocks, t/h over C_s; sound, its joints' bond holds it a little longer.
        assert!((m(0.06, true) - 2.0).abs() < 1e-9, "{}", m(0.06, true));
        assert!(m(0.06, false) > m(0.06, true), "{}", m(0.06, false));
        assert!(m(0.2, false) < 1.0, "{}", m(0.2, false));
        // Untied, it stands 10 m: it overturns at a quarter of that.
        let loose = four_storeys_of_rubble(false);
        let lg = wall(&loose, Level::Ground);
        let lm = lateral_margin(&lg, &sound(1.0), &loose, &loads, &rubble(), 0.06, false).strength;
        assert!(lm < m(0.06, false) && lm < 1.0, "{lm}");
        // A cracked wall slides sooner than a sound one, and nothing shakes it at C_s 0.
        // Two metres thick it no longer overturns first (t/h 0.8 > μ): cracked it slides at
        // μ / C_s, and sound its cohesion holds it longer.
        let squat = Group {
            section_cm: [g.section_cm[0], 200],
            ..g
        };
        let slide = |cracked: bool| {
            lateral_margin(&squat, &sound(1.0), &tied, &loads, &rubble(), 0.1, cracked).strength
        };
        assert!(
            (slide(true) - MASONRY_FRICTION / 0.1).abs() < 1e-9,
            "{}",
            slide(true)
        );
        assert!(slide(false) > slide(true), "{}", slide(false));
        assert_eq!(m(0.0, false), f64::INFINITY);
        // A covering carries nothing this way.
        let cover = Group {
            kind: GroupKind::Covering,
            ..g
        };
        assert_eq!(
            lateral_margin(&cover, &sound(1.0), &tied, &loads, &rubble(), 0.3, false),
            Margin::NONE
        );
    }

    /// Two storeys of 30 cm walls of masonry `t`, 2.5 m a storey, 10 m long on two lines, tied or
    /// not, under a light roof.
    fn two_storeys_of(tied: bool) -> Expansion {
        let mut e = four_storeys_of_rubble(tied);
        e.groups.push(thatch());
        e.groups
            .retain(|g| matches!(level_of(g), Some(Level::Ground | Level::Upper)));
        for g in &mut e.groups {
            if g.kind == GroupKind::MassWall {
                g.area_m2 = if level_of(g) == Some(Level::Ground) {
                    55.0
                } else {
                    30.0
                };
            }
        }
        e
    }

    /// A thatched roof over 55 m² of plan: what a light building carries.
    fn thatch() -> Group {
        Group {
            id: group_id(Level::Roof, None, GroupKind::Covering, 0),
            kind: GroupKind::Covering,
            stage: Stage::Roof,
            material: Some(2),
            count: 1,
            section_cm: [30, 30],
            length_cm: 500,
            spacing_cm: 0,
            area_m2: 70.0,
        }
    }

    /// The least share of their weight a building's walls or posts meet sideways before one
    /// gives way, all sound.
    fn capacity(e: &Expansion, t: &Timber) -> f64 {
        let loads = Loads {
            covering_pa: 30.0 * G,
            ..Loads::default()
        };
        e.groups
            .iter()
            .filter(|g| matches!(g.kind, GroupKind::MassWall | GroupKind::Posts))
            .map(|g| lateral_margin(g, &sound(1.0), e, &loads, t, 1.0, false).strength)
            .fold(f64::INFINITY, f64::min)
    }

    #[test]
    fn shaking_orders_frames_and_masonry_by_how_they_are_built() {
        // The core's masonry: rubble, mud brick and fired brick in lime, by their strength.
        let kind = |compression_pa: f64, density_kg_m3: f64| Timber {
            compression_pa,
            density_kg_m3,
            ..rubble()
        };
        let mud = kind(1.0e6, 1600.0);
        let stone = kind(1.5e6, 1900.0);
        let brick = kind(3.0e6, 1800.0);
        let walls = |tied: bool, t: &Timber| capacity(&two_storeys_of(tied), t);
        // A wattle frame: twelve 20 cm oak posts a storey high on each of two storeys.
        let frame = {
            let posts = |level: Level, area_m2: f64| Group {
                id: group_id(level, None, GroupKind::Posts, 0),
                kind: GroupKind::Posts,
                stage: Stage::Frame,
                material: Some(0),
                count: 12,
                section_cm: [20, 20],
                length_cm: 250,
                spacing_cm: 250,
                area_m2,
            };
            let mut e = expansion_with(vec![
                posts(Level::Ground, 55.0),
                posts(Level::Upper, 30.0),
                thatch(),
            ]);
            e.version = 3;
            capacity(&e, &oak())
        };
        eprintln!(
            "frame {frame:.3}; tied: mud {:.3} rubble {:.3} brick {:.3}; untied: mud {:.3} rubble {:.3} brick {:.3}",
            walls(true, &mud),
            walls(true, &stone),
            walls(true, &brick),
            walls(false, &mud),
            walls(false, &stone),
            walls(false, &brick),
        );
        for t in [&mud, &stone, &brick] {
            assert!(
                walls(true, t) > walls(false, t),
                "ties hold a wall at each floor"
            );
        }
        for tied in [true, false] {
            assert!(
                walls(tied, &brick) > walls(tied, &stone),
                "brick in lime binds best"
            );
            assert!(walls(tied, &stone) > walls(tied, &mud), "mud binds least");
        }
        // A light frame meets far less of its weight sideways than heavy masonry does.
        assert!(frame.is_finite() && frame > walls(true, &brick), "{frame}");
    }

    /// A frame of two storeys of twelve 20 cm posts each, of material slot `slot`, with ten 20 cm
    /// joists 5 m long under its upper floor of the same slot, under a light roof; with
    /// `infill`, a storey's wall of rubble 10 m long, 30 cm thick and 2.5 m high on each of its
    /// two long sides on each storey, carrying nothing (frame version 5's mass infill).
    fn framed(slot: u8, infill: bool) -> Expansion {
        let posts = |level: Level, area_m2: f64| Group {
            id: group_id(level, None, GroupKind::Posts, 0),
            kind: GroupKind::Posts,
            stage: Stage::Frame,
            material: Some(slot),
            count: 12,
            section_cm: [20, 20],
            length_cm: 250,
            spacing_cm: 250,
            area_m2,
        };
        let floor = Group {
            id: group_id(Level::Upper, Some(0), GroupKind::FloorJoists, 0),
            kind: GroupKind::FloorJoists,
            stage: Stage::Frame,
            material: Some(slot),
            count: 10,
            section_cm: [20, 20],
            length_cm: 500,
            spacing_cm: 60,
            area_m2: 25.0,
        };
        let mut groups = vec![
            posts(Level::Ground, 55.0),
            posts(Level::Upper, 30.0),
            floor,
            thatch(),
        ];
        if infill {
            for level in [Level::Ground, Level::Upper] {
                for side in 0..2 {
                    groups.push(Group {
                        id: group_id(level, None, GroupKind::MassWall, side),
                        kind: GroupKind::MassWall,
                        stage: Stage::Walls,
                        material: Some(1),
                        count: 1,
                        section_cm: [1000, 30],
                        length_cm: 250,
                        spacing_cm: 1,
                        area_m2: 0.0,
                    });
                }
            }
        }
        let mut e = expansion_with(groups);
        e.version = 5;
        e
    }

    /// A steel section smeared over its envelope (ADR-0037 §4's design prior).
    fn steel() -> Timber {
        Timber {
            bending_pa: 68e6,
            compression_pa: 33.5e6,
            stiffness_pa: 61e9,
            creep: 0.0,
            sustained: 1.0,
            density_kg_m3: 7850.0,
            burnt_keeps: Some(0.4),
            cast: None,
            protection_min: 0.0,
        }
    }

    #[test]
    fn a_cased_skeletons_members_weigh_their_casing_and_its_posts_carry_it() {
        use civ_grammar::frame_materials::FRAME;
        let e = framed(FRAME, false);
        let bare = Loads {
            covering_pa: 30.0 * G,
            ..Loads::default()
        };
        let cased = Loads {
            casing_kg_m3: 2250.0,
            ..bare
        };
        // What stands on the posts gains its casing: the floor's ten joists, over their envelope.
        let floor = *e
            .groups
            .iter()
            .find(|g| g.kind == GroupKind::FloorJoists)
            .expect("a floor");
        let (area, _, _) = section(&floor);
        let casing_n = area * 5.0 * 2250.0 * G * 10.0;
        let (held, passing) = weight_on_posts(&e, &bare);
        let (held_cased, passing_cased) = weight_on_posts(&e, &cased);
        assert!(
            (held_cased - held - casing_n).abs() < 1e-9 * casing_n,
            "{held_cased} against {held} and {casing_n}"
        );
        assert_eq!(passing, passing_cased);
        // Its posts' margin falls by as much, and its joists bend under their own casing.
        let check = |g: &Group, loads: &Loads| margin(g, &sound(1.0), &e, loads, &steel()).strength;
        let posts = e.groups[0];
        assert!(
            (check(&posts, &bare) / check(&posts, &cased) - held_cased / held).abs() < 1e-9,
            "{} against {}",
            check(&posts, &bare),
            check(&posts, &cased)
        );
        assert!(check(&floor, &cased) < check(&floor, &bare));
        // A timber or concrete frame's members carry no casing, whatever the figure.
        for slot in [0, civ_grammar::frame_materials::CONCRETE] {
            let other = framed(slot, false);
            assert_eq!(
                weight_on_posts(&other, &cased),
                weight_on_posts(&other, &bare)
            );
        }
    }

    #[test]
    fn a_skeletons_members_weigh_their_steel_and_its_posts_carry_it() {
        use civ_grammar::frame_materials::{CONCRETE, FRAME};
        let e = framed(FRAME, false);
        let unweighed = Loads {
            covering_pa: 30.0 * G,
            ..Loads::default()
        };
        let steel_kg_m3 = 1119.0;
        let weighed = Loads {
            frame_kg_m3: steel_kg_m3,
            ..unweighed
        };
        // Given no figure, a skeleton's members weigh timber's, as before; given its program's,
        // what stands on the posts weighs steel's: the floor's ten joists, over their envelope.
        let floor = *e
            .groups
            .iter()
            .find(|g| g.kind == GroupKind::FloorJoists)
            .expect("a floor");
        let (area, _, _) = section(&floor);
        let more_n = area * 5.0 * (steel_kg_m3 - TIMBER_KG_M3) * G * 10.0;
        assert!(more_n > 0.0);
        let (held, passing) = weight_on_posts(&e, &unweighed);
        let (held_steel, passing_steel) = weight_on_posts(&e, &weighed);
        assert!(
            (held_steel - held - more_n).abs() < 1e-9 * more_n,
            "{held_steel} against {held} and {more_n}"
        );
        assert_eq!(passing, passing_steel);
        // Its posts' margin falls by as much, and its joists bend more under their own steel.
        let check = |g: &Group, loads: &Loads| margin(g, &sound(1.0), &e, loads, &steel()).strength;
        let posts = e.groups[0];
        assert!(
            (check(&posts, &unweighed) / check(&posts, &weighed) - held_steel / held).abs() < 1e-9,
            "{} against {}",
            check(&posts, &unweighed),
            check(&posts, &weighed)
        );
        assert!(check(&floor, &weighed) < check(&floor, &unweighed));
        // A casing is weighed on the steel, not in place of it.
        let cased = Loads {
            casing_kg_m3: 2250.0,
            ..weighed
        };
        let casing_n = area * 5.0 * 2250.0 * G * 10.0;
        let (held_cased, _) = weight_on_posts(&e, &cased);
        assert!(
            (held_cased - held_steel - casing_n).abs() < 1e-9 * casing_n,
            "{held_cased} against {held_steel} and {casing_n}"
        );
        // A timber or concrete frame's members weigh their own, whatever the steel's figure.
        for slot in [0, CONCRETE] {
            let other = framed(slot, false);
            assert_eq!(
                weight_on_posts(&other, &weighed),
                weight_on_posts(&other, &unweighed)
            );
        }
    }

    #[test]
    fn a_frame_shaken_while_its_concrete_cures_is_weaker_and_a_timber_one_is_not() {
        let cast = Cast {
            strip_days: 7.0,
            a_days: 4.0,
            b: 0.85,
        };
        let concrete = Timber {
            bending_pa: 82e6,
            compression_pa: 51e6,
            stiffness_pa: 98e9,
            creep: 2.0,
            sustained: 0.85,
            density_kg_m3: 2400.0,
            burnt_keeps: Some(0.75),
            cast: Some(cast),
            protection_min: 60.0,
        };
        let loads = Loads {
            covering_pa: 30.0 * G,
            ..Loads::default()
        };
        let day = |d: i64| SimTime::from_minutes(d * civ_core::time::MINUTES_PER_DAY);
        let shaken = |slot: u8, t: &Timber, age: i64| {
            let e = framed(slot, false);
            let t = t.at_age(day(0), day(age));
            lateral_margin(&e.groups[0], &sound(1.0), &e, &loads, &t, 0.3, false).strength
        };
        let slot = civ_grammar::frame_materials::CONCRETE;
        let (week, year) = (shaken(slot, &concrete, 7), shaken(slot, &concrete, 365));
        assert!(week < year, "{week} against {year}");
        assert!((week / year - cast.share(7.0)).abs() < 1e-9);
        // In its forms it is carried; a timber frame is as strong at a week as at a year.
        assert_eq!(shaken(slot, &concrete, 3), year);
        assert_eq!(shaken(0, &oak(), 7), shaken(0, &oak(), 365));
    }

    #[test]
    fn a_concrete_frame_a_week_old_buckles_and_sags_as_its_younger_stiffness_lets_it() {
        // Young concrete is less stiff as well as weaker (research 11-15): by the square root of
        // its share of its strength, so a slender post buckles sooner and a joist sags further.
        let cast = Cast {
            strip_days: 7.0,
            a_days: 4.0,
            b: 0.85,
        };
        let concrete = Timber {
            bending_pa: 3.5e6,
            compression_pa: 25e6,
            stiffness_pa: 15e9,
            creep: 2.0,
            sustained: 0.85,
            density_kg_m3: 2400.0,
            burnt_keeps: Some(0.75),
            cast: Some(cast),
            protection_min: 60.0,
        };
        let loads = Loads {
            covering_pa: 30.0 * G,
            upper_pa: 100.0 * G,
            ..Loads::default()
        };
        let day = |d: i64| SimTime::from_minutes(d * civ_core::time::MINUTES_PER_DAY);
        let mut e = framed(civ_grammar::frame_materials::CONCRETE, false);
        // Slender posts, 6 cm square, so buckling, not crushing, is what they meet.
        for g in e.groups.iter_mut().filter(|g| g.kind == GroupKind::Posts) {
            g.section_cm = [6, 6];
        }
        let at = |kind: GroupKind, age: i64| {
            let g = e.groups.iter().find(|g| g.kind == kind).expect("a group");
            margin(
                g,
                &sound(1.0),
                &e,
                &loads,
                &concrete.at_age(day(0), day(age)),
            )
        };
        let stiff = cast.share(7.0).sqrt();
        let (week, year) = (at(GroupKind::Posts, 7), at(GroupKind::Posts, 365));
        assert!(week.strength < year.strength);
        assert!(
            (week.strength / year.strength - stiff).abs() < 1e-9,
            "{} against {}: buckling falls by the stiffness, not the strength",
            week.strength,
            year.strength
        );
        let (week, year) = (
            at(GroupKind::FloorJoists, 7),
            at(GroupKind::FloorJoists, 365),
        );
        assert!(year.sag > 0.0);
        // Everything on these joists is carried for years (their own weight and the goods on the
        // floor above), so all of it creeps as a load put on at a week does (research 11-15 §5).
        let creep = (1.0 + 2.0 * 4.0_f64.powf(CAST_CREEP_POWER)) / 3.0;
        assert!(
            (week.sag / year.sag - creep / stiff).abs() < 1e-9,
            "{} against {}",
            week.sag,
            year.sag
        );
        // In its forms, and fully cured, as ever.
        assert_eq!(at(GroupKind::FloorJoists, 3), year);
        assert_eq!(at(GroupKind::Posts, 3), at(GroupKind::Posts, 365));
    }

    #[test]
    fn a_concrete_floor_loaded_young_creeps_further_under_what_it_carries_for_years_only() {
        // A load put on young concrete creeps further than one put on at 28 days (ACI 209R-92's
        // age of loading; research 11-15 §5); a passing load does not creep at any age.
        let cast = Cast {
            strip_days: 7.0,
            a_days: 4.0,
            b: 0.85,
        };
        let concrete = Timber {
            bending_pa: 3.5e6,
            compression_pa: 25e6,
            stiffness_pa: 15e9,
            creep: 2.0,
            sustained: 0.85,
            density_kg_m3: 2400.0,
            burnt_keeps: Some(0.75),
            cast: Some(cast),
            protection_min: 60.0,
        };
        let day = |d: i64| SimTime::from_minutes(d * civ_core::time::MINUTES_PER_DAY);
        let e = framed(civ_grammar::frame_materials::CONCRETE, false);
        let joists = e
            .groups
            .iter()
            .find(|g| g.kind == GroupKind::FloorJoists)
            .expect("floor joists");
        let sag = |loads: &Loads, age: i64| {
            margin(
                joists,
                &sound(1.0),
                &e,
                loads,
                &concrete.at_age(day(0), day(age)),
            )
            .sag
        };
        let bare = Loads::default();
        let goods = Loads {
            upper_pa: 100.0 * G,
            ..bare
        };
        let people = Loads {
            live_pa: 100.0 * G,
            ..bare
        };
        // What the goods and the people add to the sag, at an age against at a year.
        let added = |loads: &Loads, age: i64| {
            (sag(loads, age) - sag(&bare, age)) / (sag(loads, 365) - sag(&bare, 365))
        };
        let stiff = cast.share(7.0).sqrt();
        let creep = |days: f64| 2.0 * (CAST_FULL_DAYS / days).powf(CAST_CREEP_POWER);
        // The goods, carried for years, creep 2.36 against 2.0 at a week, 2.17 at a fortnight.
        assert!((added(&goods, 7) - (1.0 + creep(7.0)) / 3.0 / stiff).abs() < 1e-9);
        let fortnight = cast.share(14.0).sqrt();
        assert!((added(&goods, 14) - (1.0 + creep(14.0)) / 3.0 / fortnight).abs() < 1e-9);
        assert!(added(&goods, 7) > added(&goods, 14));
        // The people, passing, only as its stiffness lets it.
        assert!((added(&people, 7) - 1.0 / stiff).abs() < 1e-9);
        // From 28 days on, as a year's; in its forms, carried.
        assert_eq!(sag(&goods, 28), sag(&goods, 365));
        assert_eq!(sag(&goods, 3), sag(&goods, 365));
        // A timber floor creeps alike at a week and a year.
        let timber_sag = |age: i64| {
            margin(
                joists,
                &sound(1.0),
                &e,
                &goods,
                &oak().at_age(day(0), day(age)),
            )
            .sag
        };
        assert_eq!(timber_sag(7), timber_sag(365));
    }

    #[test]
    fn a_frames_infill_shakes_with_it_and_is_held_at_each_floor() {
        let e = framed(0, true);
        let loads = Loads {
            covering_pa: 30.0 * G,
            ..Loads::default()
        };
        // Four storey walls of rubble at its 1,900 kg a cubic metre.
        let rules = civ_grammar::ProgramRules::Hut(crate::build::tests::hut_rules());
        let infill_n = infill_weight_n(&e, &rules);
        assert!((infill_n - 4.0 * 10.0 * 0.3 * 2.5 * 1900.0 * G).abs() < 1e-6);
        assert_eq!(infill_weight_n(&four_storeys_of_rubble(true), &rules), 0.0);
        let with = Loads { infill_n, ..loads };
        // Its posts meet the infill's mass sideways with the rest: their margin falls as the
        // weight shaken rises.
        let posts = e.groups[0];
        let m = |loads: &Loads| {
            lateral_margin(&posts, &sound(1.0), &e, loads, &oak(), 0.3, false).strength
        };
        let (held, _) = weight_on_posts(&e, &loads);
        let (held_with, _) = weight_on_posts(&e, &with);
        assert!(m(&with) < m(&loads));
        assert!((m(&loads) / m(&with) - held_with / held).abs() < 1e-9);
        // Each storey's infill is held at each floor and bears only itself, so the ground's
        // stands as the upper's does, and cracked it rocks over its storey's height alone.
        let wall = |level: Level| {
            *e.groups
                .iter()
                .find(|g| g.id == group_id(level, None, GroupKind::MassWall, 0))
                .expect("a wall")
        };
        let lm = |g: &Group, cracked: bool| {
            lateral_margin(g, &sound(1.0), &e, &with, &rubble(), 0.1, cracked).strength
        };
        let (ground, upper) = (wall(Level::Ground), wall(Level::Upper));
        assert_eq!(lm(&ground, false), lm(&upper, false));
        assert!(
            (lm(&ground, true) - 0.3 / 2.5 / 0.1).abs() < 1e-9,
            "{}",
            lm(&ground, true)
        );
    }
}
