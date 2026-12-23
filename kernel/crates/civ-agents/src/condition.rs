//! The condition of buildings (ADR-0009 §4, §6; M3b slice P): each component group's quality,
//! drawn once from the skill of those who built it when the stage that puts it in place is
//! finished, and its loss, which grows month by month with the exposure of its kind. A group
//! shows once enough is lost and fails once all of it is: a covering then leaks, the goods under
//! it keeping as in the open in proportion; posts that fail leave a ruin. Upkeep renews a share of
//! the worst group showing, with that share of the group's labour and materials, and changes only
//! that group (research 11-08: a new roof protects a wall without restoring what it lost).
//!
//! Nothing here decides who builds or mends what, or when.

use civ_core::{PermanentId, Rng64, SimTime};
use civ_grammar::{Expansion, Group, GroupKind, Level, Stage, StageNeeds};
use civ_land::{Building, BuildingState, GroupCondition, GroupState, Repair};

use crate::params::{Upkeep, Wear};

/// Purpose tag of quality draws.
const PURPOSE_QUALITY: u64 = 0x7175_616c_6974_7931; // "quality1"

/// The building skill assumed where nobody's is known: work saved before buildings had a
/// condition, or a program that names no skill (a tuning value).
pub const MIDDLING_SKILL: f64 = 0.5;

/// The least quality a group is drawn at: a draw beyond it is a member that would not have been
/// used (a tuning value).
pub const MIN_QUALITY: f32 = 0.1;

/// The quality of group `group` of building `building`, made by builders of average building
/// skill `skill` (0 a novice, 1 a master): one less the spread at that skill (`spread`, a
/// novice's and a master's, interpolated) times the size of a normal draw. Skill buys fit and
/// consistency, an average nearer what sound members of the sizes carry and fewer bad ones,
/// never stronger wood (research 11-05 §1.3, 11-08 §1.2). Keyed by the world's seed, the building
/// and the group, so a draw is made once and never changes (11-05 §1.6).
pub fn draw_quality(
    seed: u64,
    building: PermanentId,
    group: u32,
    skill: f64,
    spread: [f64; 2],
) -> f32 {
    let s = skill.clamp(0.0, 1.0);
    let sigma = spread[0] + (spread[1] - spread[0]) * s;
    let mut rng = Rng64::from_key(&[seed, PURPOSE_QUALITY, building.get(), u64::from(group)]);
    // Box–Muller: the size of a standard normal draw.
    let u1 = rng.next_f64().max(f64::MIN_POSITIVE);
    let u2 = rng.next_f64();
    let z = ((-2.0 * u1.ln()).sqrt() * (std::f64::consts::TAU * u2).cos()).abs();
    ((1.0 - sigma * z) as f32).clamp(MIN_QUALITY, 1.0)
}

/// The quality builders of average building skill `skill` lay members at on average, before any
/// is drawn ([`draw_quality`]): one less the spread at that skill times the mean size of a normal
/// draw, `√(2/π)` (M5c slice AW, step two: what a household expects of a crossing it weighs).
pub fn expected_quality(skill: f64, spread: [f64; 2]) -> f64 {
    let s = skill.clamp(0.0, 1.0);
    let sigma = spread[0] + (spread[1] - spread[0]) * s;
    (1.0 - sigma * (2.0 / std::f64::consts::PI).sqrt()).clamp(f64::from(MIN_QUALITY), 1.0)
}

/// The quality of group `group` of building `building` rebuilt whole at `at` after it gave way,
/// by a builder of building skill `skill`: new members, so a new draw ([`draw_quality`]), keyed
/// also by when, so each rebuilding is its own draw and the first build's draw is untouched.
pub fn draw_rebuilt_quality(
    seed: u64,
    building: PermanentId,
    group: u32,
    at: SimTime,
    skill: f64,
    spread: [f64; 2],
) -> f32 {
    let s = skill.clamp(0.0, 1.0);
    let sigma = spread[0] + (spread[1] - spread[0]) * s;
    let mut rng = Rng64::from_key(&[
        seed,
        PURPOSE_QUALITY,
        building.get(),
        u64::from(group),
        at.minutes() as u64,
    ]);
    let u1 = rng.next_f64().max(f64::MIN_POSITIVE);
    let u2 = rng.next_f64();
    let z = ((-2.0 * u1.ln()).sqrt() * (std::f64::consts::TAU * u2).cos()).abs();
    ((1.0 - sigma * z) as f32).clamp(MIN_QUALITY, 1.0)
}

/// Puts in place the groups of `e` that stage `stage` builds, on building `b`, made at average
/// building skill `skill`, at `now` (ADR-0009 §4). A group already in place is left as it is.
pub fn install(
    b: &mut Building,
    e: &Expansion,
    stage: Stage,
    skill: f64,
    seed: u64,
    spread: [f64; 2],
    now: SimTime,
) {
    for g in e.groups.iter().filter(|g| g.stage == stage) {
        if b.group(g.id).is_some() {
            continue;
        }
        b.condition.push(GroupCondition {
            group: g.id,
            quality: draw_quality(seed, b.id, g.id, skill, spread),
            loss: 0.0,
            installed: now,
            repaired: now,
            state: GroupState::Sound,
        });
    }
}

/// Every group of `e` that the first `stages` stages build, in place on building `b` as if built
/// at `skill`: for a building that predates condition (a save from before slice P), sound as of
/// `now` (ADR-0009 §8).
pub fn install_through(
    b: &mut Building,
    e: &Expansion,
    stages: usize,
    skill: f64,
    seed: u64,
    spread: [f64; 2],
    now: SimTime,
) {
    for s in Stage::ALL.iter().take(stages) {
        install(b, e, *s, skill, seed, spread, now);
    }
}

/// Brings building `b`'s condition into line with its expansion `e` at `now` (on loading): a
/// group its expansion no longer has is dropped, with any repair of it, and every group of the
/// stages it has finished that has none is put in place sound, as if built at middling skill
/// ([`MIDDLING_SKILL`]), so a loaded world shows no false wave of decay (ADR-0009 §8). Whether
/// anything changed.
pub fn reconcile(
    b: &mut Building,
    e: &Expansion,
    seed: u64,
    spread: [f64; 2],
    now: SimTime,
) -> bool {
    let done = usize::from(b.stage).min(Stage::ALL.len());
    let before = b.condition.len();
    b.condition.retain(|c| {
        e.groups
            .iter()
            .any(|g| g.id == c.group && g.stage.index() < done)
    });
    let dropped = b.condition.len() != before;
    install_through(b, e, done, MIDDLING_SKILL, seed, spread, now);
    if b.repair.is_some_and(|r| b.group(r.group).is_none()) {
        b.repair = None;
    }
    let changed = dropped || b.condition.len() != before;
    if changed {
        settle_state(b);
    }
    changed
}

/// Brings the condition of every building in `buildings` into line with its program's
/// expansion in `catalog` ([`reconcile`]); a building whose program has left the content keeps
/// what it has.
pub fn reconcile_all(
    buildings: &mut [Building],
    catalog: &crate::params::Catalog,
    seed: u64,
    spread: [f64; 2],
    now: SimTime,
) {
    for b in buildings {
        let Some(def) = catalog
            .building_index(&b.spec.program)
            .and_then(|i| catalog.buildings.get(i))
        else {
            continue;
        };
        if let Ok(e) = civ_grammar::expand(&b.spec, &def.rules) {
            reconcile(b, &e, seed, spread, now);
        }
    }
}

/// How a group of kind `kind` wears, by `upkeep`: `None` for a kind that does not (a floor on the
/// ground).
pub fn wear_of(kind: GroupKind, upkeep: &Upkeep) -> Option<Wear> {
    match kind {
        // Ties lie in their wall and rot as posts do in the ground, by the wall's wetness.
        GroupKind::Posts | GroupKind::Ties => Some(upkeep.posts),
        GroupKind::Covering => Some(upkeep.covering),
        GroupKind::Infill | GroupKind::MassWall => Some(upkeep.infill),
        GroupKind::TieBeams
        | GroupKind::LoftJoists
        | GroupKind::FloorJoists
        | GroupKind::RaisedFloor
        | GroupKind::RoofFrame
        | GroupKind::Trusses
        | GroupKind::Purlins => Some(upkeep.under_leak),
        GroupKind::Floor => None,
    }
}

/// How near a loss must come to a threshold to have reached it: losses are kept to single
/// precision, and a month's steps summed there fall a hair short of the figure they add up to.
const REACHED: f64 = 1e-5;

/// The state a group of wear `w` is in at loss `loss`.
fn state_at(loss: f32, w: Wear) -> GroupState {
    let loss = f64::from(loss) + REACHED;
    if loss >= 1.0 {
        GroupState::Failed
    } else if loss >= w.shows_at {
        GroupState::Symptom
    } else {
        GroupState::Sound
    }
}

/// How group `c` stands by its wear alone, under `upkeep` (failed once it has failed by load
/// too, ADR-0009 §5).
pub fn wear_state(c: &GroupCondition, upkeep: &Upkeep) -> GroupState {
    if c.state == GroupState::Failed {
        return GroupState::Failed;
    }
    GroupKind::of_group(c.group)
        .and_then(|k| wear_of(k, upkeep))
        .map_or(GroupState::Sound, |w| state_at(c.loss, w))
}

/// How far a group of wear `w` has gone beyond the share at which it shows, over what was left to
/// lose then: 0 until it shows, 1 once all is lost.
fn beyond(loss: f32, w: Wear) -> f64 {
    ((f64::from(loss) - w.shows_at) / (1.0 - w.shows_at).max(1e-9)).clamp(0.0, 1.0)
}

/// How much of building `b`'s roof leaks, 0 to 1: each covering group's loss beyond the share
/// at which it leaks, over what is left to lose, averaged over its coverings (a frame's two
/// slopes each cover half its roof). A failed roof frame leaks fully; a ruin has no roof.
pub fn leak(b: &Building, upkeep: &Upkeep) -> f64 {
    if b.state == BuildingState::Ruin {
        return 1.0;
    }
    let roof_down = b.condition.iter().any(|c| {
        c.state == GroupState::Failed && GroupKind::of_group(c.group) == Some(GroupKind::RoofFrame)
    });
    if roof_down {
        return 1.0;
    }
    let (sum, n) = b
        .condition
        .iter()
        .filter(|c| GroupKind::of_group(c.group) == Some(GroupKind::Covering))
        .fold((0.0, 0usize), |(sum, n), c| {
            (sum + beyond(c.loss, upkeep.covering), n + 1)
        });
    if n == 0 { 0.0 } else { sum / n as f64 }
}

/// How much a month's rain and snow against its usual can speed or slow wear in the weather:
/// three times the usual wears three times as fast, and no faster; even a month without rain
/// wears a quarter as much, in sun and wind (tuning values; ADR-0012 §5).
pub const WET_WEAR: (f64, f64) = (0.25, 3.0);

/// A month of wear on building `b` by `upkeep`, its posts set in ground of wetness `wetness`, in
/// a month that brought `rain` times its usual rain and snow (ADR-0009 §4, ADR-0012 §5): posts
/// lose at their foot, coverings in the weather and infill at the wall's foot, each as wet as the
/// month was ([`WET_WEAR`]), and roofed timber only as much as the roof over it leaks. Its
/// groups' states and its own follow. Whether any group's state, the building's or how far its
/// roof leaks changed.
pub fn wear_month(b: &mut Building, upkeep: &Upkeep, wetness: f64, rain: f64) -> bool {
    if b.condition.is_empty() || b.state == BuildingState::Ruin {
        return false;
    }
    let rain = rain.clamp(WET_WEAR.0, WET_WEAR.1);
    let before = (leak(b, upkeep), b.state, states(b));
    let leaking = before.0;
    for c in &mut b.condition {
        let Some(kind) = GroupKind::of_group(c.group) else {
            continue;
        };
        let Some(w) = wear_of(kind, upkeep) else {
            continue;
        };
        if c.state == GroupState::Failed {
            continue;
        }
        let factor = match kind {
            GroupKind::Posts | GroupKind::MassWall | GroupKind::Ties => wetness.max(0.0) * rain,
            GroupKind::Covering | GroupKind::Infill => rain,
            _ => leaking,
        };
        let lost = w.per_year / 12.0 * factor;
        c.loss = (c.loss + lost as f32).min(1.0);
        // Its wear may make it worse than its load did, never better.
        c.state = worse(c.state, state_at(c.loss, w));
    }
    settle_state(b);
    let after = (leak(b, upkeep), b.state, states(b));
    after != before
}

/// The worse of two states.
pub fn worse(a: GroupState, b: GroupState) -> GroupState {
    let rank = |s: GroupState| match s {
        GroupState::Sound => 0,
        GroupState::Symptom => 1,
        GroupState::Failed => 2,
    };
    if rank(b) > rank(a) { b } else { a }
}

fn states(b: &Building) -> Vec<GroupState> {
    b.condition.iter().map(|c| c.state).collect()
}

/// A building's own state from its groups': a ruin once its posts fail, damaged once anything
/// else has failed, otherwise standing.
pub fn settle_state(b: &mut Building) {
    let failed = |k: GroupKind| {
        b.condition
            .iter()
            .any(|c| c.state == GroupState::Failed && GroupKind::of_group(c.group) == Some(k))
    };
    b.state = if failed(GroupKind::Posts) || failed(GroupKind::MassWall) {
        BuildingState::Ruin
    } else if b.condition.iter().any(|c| c.state == GroupState::Failed) {
        BuildingState::Damaged
    } else {
        BuildingState::Standing
    };
}

/// Whether a group of kind `kind` is roof timber, on which a covering is laid.
fn bears_covering(kind: GroupKind) -> bool {
    matches!(
        kind,
        GroupKind::RoofFrame | GroupKind::Trusses | GroupKind::Purlins
    )
}

/// Of building `b`'s groups that `among` admits, the one whose wear shows or that has failed and
/// has gone furthest ([`beyond`]; 1 for a failed group), and how far (ties: the lower group id).
fn worst_among(
    b: &Building,
    upkeep: &Upkeep,
    among: impl Fn(GroupKind) -> bool,
) -> Option<(u32, f64)> {
    let mut best: Option<(f64, u32)> = None;
    for c in &b.condition {
        // What its load alone shows (a sag, a lean) is not mended: only what is worn or broken.
        if wear_state(c, upkeep) == GroupState::Sound {
            continue;
        }
        let Some(kind) = GroupKind::of_group(c.group).filter(|&k| among(k)) else {
            continue;
        };
        let Some(w) = wear_of(kind, upkeep) else {
            continue;
        };
        let over = if c.state == GroupState::Failed {
            1.0
        } else {
            beyond(c.loss, w)
        };
        let better = best
            .is_none_or(|(o, id)| over > o + 1e-12 || ((over - o).abs() <= 1e-12 && c.group < id));
        if better {
            best = Some((over, c.group));
        }
    }
    best.map(|(over, id)| (id, over))
}

/// Whether a covering of building `b` is gone (failed: burnt away, torn off or worn through)
/// while roof timber it would be laid on shows its wear (rot, or char) or has failed.
fn bare_on_weak_timber(b: &Building, upkeep: &Upkeep) -> bool {
    let gone = b.condition.iter().any(|c| {
        c.state == GroupState::Failed && GroupKind::of_group(c.group) == Some(GroupKind::Covering)
    });
    gone && worst_among(b, upkeep, bears_covering).is_some()
}

/// The group upkeep would mend first on building `b`, and how far the worst of it has gone
/// ([`beyond`]; 1 for a failed group): of those its wear shows on or that have failed, the one
/// gone furthest (ties: the lower group id). A covering that is gone is laid again only on
/// roof timber that shows nothing, so while any shows, the worst of that timber is mended first
/// (research 11-06 §1.3: what threatens to fall comes first). `None` when nothing does, or for a
/// ruin, which is not mended.
pub fn worst(b: &Building, upkeep: &Upkeep) -> Option<(u32, f64)> {
    if b.state == BuildingState::Ruin {
        return None;
    }
    let (group, over) = worst_among(b, upkeep, |_| true)?;
    if bare_on_weak_timber(b, upkeep) {
        let (timber, _) = worst_among(b, upkeep, bears_covering)?;
        return Some((timber, over));
    }
    Some((group, over))
}

/// The repair building `b` would have under way: the one begun, or else renewing all that is
/// lost of the worst group showing ([`worst`]), or all of it once it has failed. A repair begun
/// renews all of its group once the group has failed since; and one begun on a covering that
/// has since gone while the roof timber under it shows gives way to that timber's ([`worst`]).
/// `None` when nothing shows, or for a ruin.
pub fn repair_of(b: &Building, upkeep: &Upkeep) -> Option<Repair> {
    if !b.standing() {
        return None;
    }
    if let Some(r) = b.repair {
        let failed = b
            .group(r.group)
            .is_some_and(|c| c.state == GroupState::Failed);
        let covering = GroupKind::of_group(r.group) == Some(GroupKind::Covering);
        if !(covering && failed && bare_on_weak_timber(b, upkeep)) {
            return Some(Repair {
                share: if failed { 1.0 } else { r.share },
                ..r
            });
        }
    }
    let (group, _) = worst(b, upkeep)?;
    let c = b.group(group)?;
    Some(Repair {
        group,
        share: if c.state == GroupState::Failed {
            1.0
        } else {
            c.loss
        },
        work_h: 0.0,
    })
}

/// Whether a group's members are timber, costed by their volume (otherwise by the area it covers).
fn timber(g: &Group) -> bool {
    !matches!(
        g.kind,
        GroupKind::Covering | GroupKind::Infill | GroupKind::Floor | GroupKind::MassWall
    )
}

/// A group's size, to share out its stage's labour and materials: the volume of its members for
/// timber, the area it covers otherwise.
fn size(g: &Group) -> f64 {
    if timber(g) {
        let [w, d] = g.section_cm.map(f64::from);
        f64::from(g.count) * w.max(0.0) * d.max(0.0) * f64::from(g.length_cm).max(0.0)
    } else {
        g.area_m2.max(0.0)
    }
}

/// What renewing `share` of group `group` of expansion `e` needs: that share of the group's
/// part of its stage's labour and materials, the group's part being its size over that of every
/// group of like measure its stage puts in place. `None` if `e` has no such group.
pub fn mend_needs(e: &Expansion, group: u32, share: f64) -> Option<StageNeeds> {
    let g = e.groups.iter().find(|g| g.id == group)?;
    let stage = e.stages.get(g.stage.index())?;
    let total: f64 = e
        .groups
        .iter()
        .filter(|o| o.stage == g.stage && timber(o) == timber(g))
        .map(size)
        .sum();
    let part = if total > 0.0 { size(g) / total } else { 0.0 };
    let f = part * share.clamp(0.0, 1.0);
    Some(StageNeeds {
        stage: g.stage,
        labour_h: stage.labour_h * f,
        materials_kg: stage.materials_kg.iter().map(|kg| kg * f).collect(),
    })
}

/// Group `group` of building `b` is mended at `now`: `share` of its section or covering is
/// renewed, its state and the building's follow, and the repair under way is done. A worn group
/// keeps its quality, the new members fitted among the old; a group rebuilt whole after it gave
/// way takes `rebuilt`, the quality of its new members ([`draw_rebuilt_quality`]).
pub fn mend(
    b: &mut Building,
    group: u32,
    share: f32,
    upkeep: &Upkeep,
    now: SimTime,
    rebuilt: Option<f32>,
) {
    b.repair = None;
    let Some(c) = b.condition.iter_mut().find(|c| c.group == group) else {
        return;
    };
    if let Some(q) = rebuilt {
        c.quality = q;
    }
    c.loss = (c.loss - share).max(0.0);
    c.repaired = now;
    // Renewed, it stands by its wear until its load is next weighed.
    c.state = GroupKind::of_group(group)
        .and_then(|k| wear_of(k, upkeep))
        .map_or(GroupState::Sound, |w| state_at(c.loss, w));
    settle_state(b);
}

/// The room building `b` gives its household's goods, `room` kilograms by kind as its design
/// gives them, as its condition leaves it: none in a ruin, and of the rest what the roof keeps
/// dry; a loft whose joists failed holds nothing.
pub fn room_left(b: &Building, upkeep: &Upkeep, e: &Expansion, room: [f64; 3]) -> [f64; 3] {
    use civ_grammar::storage;
    if b.state == BuildingState::Ruin {
        return [0.0; 3];
    }
    let dry = 1.0 - leak(b, upkeep);
    let lofts: Vec<&Group> = e
        .groups
        .iter()
        .filter(|g| g.kind == GroupKind::LoftJoists)
        .collect();
    let fallen = lofts
        .iter()
        .filter(|g| b.group(g.id).is_some_and(|c| c.state == GroupState::Failed))
        .count();
    let mut out = room.map(|r| r * dry);
    if !lofts.is_empty() {
        out[storage::LOFT] *= 1.0 - fallen as f64 / lofts.len() as f64;
    }
    // A raised floor or an upper storey's floor that gave way holds nothing on its bays.
    let share_down = |kind: GroupKind| {
        let decks: Vec<&Group> = e.groups.iter().filter(|g| g.kind == kind).collect();
        let down = decks
            .iter()
            .filter(|g| b.group(g.id).is_some_and(|c| c.state == GroupState::Failed))
            .count();
        if decks.is_empty() {
            0.0
        } else {
            down as f64 / decks.len() as f64
        }
    };
    out[storage::RAISED] *= 1.0 - share_down(GroupKind::RaisedFloor);
    let upper: f64 = e
        .spaces
        .iter()
        .filter(|s| s.level.above_ground())
        .map(|s| s.area_m2)
        .sum();
    let floors: f64 = e
        .spaces
        .iter()
        .filter(|s| s.level == civ_grammar::Level::Ground || s.level.above_ground())
        .map(|s| s.area_m2)
        .sum();
    if upper > 0.0 && floors > 0.0 {
        out[storage::FLOOR] *= 1.0 - share_down(GroupKind::FloorJoists) * upper / floors;
    }
    out
}

/// Words for what building `b` shows, worst first: "the thatch leaks; rot at the posts' foot".
/// Empty when nothing shows. Its fires are not read: [`symptoms_charred`] tells char apart.
pub fn symptoms(b: &Building, upkeep: &Upkeep) -> String {
    symptoms_charred(b, upkeep, &[])
}

/// Why a group that gave way was weak, in the chronicle's words ("; they were poorly made and
/// had rotted"), from its `quality`, its `loss` and the share of that loss fire charred
/// (`charred`, as [`crate::fire::charred_share`] reckons it; the rest is rot): poorly made below
/// 0.6 of quality; and, once a quarter or more of its section is lost, what took it, the larger
/// first, the smaller named too where it alone took a quarter. Empty when neither.
pub fn weakness_words(quality: f32, loss: f32, charred: f32) -> &'static str {
    const POOR: f32 = 0.6;
    const LOST: f32 = 0.25;
    let poor = quality < POOR;
    let charred = charred.clamp(0.0, loss.max(0.0));
    let rot = loss - charred;
    // What took the section: (fire first, rot named, fire named).
    let (fire_first, rotted, burnt) = if loss < LOST {
        (false, false, false)
    } else if charred > 0.0 && charred >= rot {
        (true, rot >= LOST, true)
    } else {
        (false, true, charred >= LOST)
    };
    match (poor, fire_first, rotted, burnt) {
        (false, _, false, false) => "",
        (true, _, false, false) => "; they were poorly made",
        (false, _, true, false) => "; they had rotted",
        (true, _, true, false) => "; they were poorly made and had rotted",
        (false, _, false, true) => "; a fire had charred them",
        (true, _, false, true) => "; they were poorly made and a fire had charred them",
        (false, true, true, true) => "; a fire had charred them and they had rotted",
        (false, false, true, true) => "; they had rotted and a fire had charred them",
        (true, true, true, true) => {
            "; they were poorly made, a fire had charred them and they had rotted"
        }
        (true, false, true, true) => {
            "; they were poorly made, had rotted and a fire had charred them"
        }
    }
}

/// Words for what building `b` shows, worst first, as [`symptoms`] gives them, telling timber
/// charred apart from rotted: `charred` holds each group its fires have charred since it was last
/// renewed and the share charred ([`crate::fire::charred_groups`]); a group whose loss is more
/// char than rot shows char ("char in the roofed timber", "char on the posts").
pub fn symptoms_charred(b: &Building, upkeep: &Upkeep, charred: &[(u32, f32)]) -> String {
    if b.state == BuildingState::Ruin {
        let what = if b.condition.iter().any(|c| {
            c.state == GroupState::Failed
                && GroupKind::of_group(c.group) == Some(GroupKind::MassWall)
        }) {
            "a ruin: its walls gave way"
        } else {
            "a ruin: its posts gave way"
        };
        return what.to_owned();
    }
    // A building of three storeys or more says which storey a wall, its posts or a floor is on.
    let tall = b.condition.iter().any(|c| {
        Level::from_code((c.group >> 24) as u8)
            .and_then(Level::storey_index)
            .is_some_and(|t| t >= 2)
    });
    // A roof laid in tile is told as one (slice B27).
    let tile =
        b.spec.params[civ_grammar::frame_params::NAMED] == 1 && crate::rules::roof_unburnt(&b.spec);
    let mut shown: Vec<(f64, String)> = Vec::new();
    for c in &b.condition {
        let Some(kind) = GroupKind::of_group(c.group) else {
            continue;
        };
        let Some(w) = wear_of(kind, upkeep) else {
            continue;
        };
        // What its load alone shows: it sags, or leans.
        let loaded = c.state == GroupState::Symptom && state_at(c.loss, w) == GroupState::Sound;
        // Its loss more char than rot: a fire's, not the weather's.
        let burnt = charred
            .iter()
            .find(|&&(g, _)| g == c.group)
            .is_some_and(|&(_, share)| share > 0.0 && share >= c.loss - share);
        let words = match (kind, c.state) {
            (_, GroupState::Sound) => continue,
            (GroupKind::LoftJoists, _) if loaded => "the loft sags",
            (GroupKind::RoofFrame, _) if loaded => "the roof sags",
            (GroupKind::Posts, _) if loaded => "the posts lean",
            (GroupKind::MassWall, _) if loaded => "the walls lean",
            (GroupKind::FloorJoists | GroupKind::RaisedFloor, _) if loaded => "the floor sags",
            (_, _) if loaded => "a beam sags",
            (GroupKind::RaisedFloor | GroupKind::FloorJoists, GroupState::Failed) => {
                "a floor gave way"
            }
            (GroupKind::TieBeams, GroupState::Failed) => "a beam broke",
            (GroupKind::Covering, GroupState::Failed) if tile => "the roof tiles are gone",
            (GroupKind::Covering, _) if tile => "the tiled roof leaks",
            (GroupKind::Covering, GroupState::Failed) => "the thatch is gone",
            (GroupKind::Covering, _) => "the thatch leaks",
            (GroupKind::Posts, GroupState::Failed) => "the posts gave way",
            (GroupKind::Posts, _) if burnt => "char on the posts",
            (GroupKind::Posts, _) => "rot at the posts' foot",
            (GroupKind::MassWall, GroupState::Failed) => "a wall gave way",
            (GroupKind::MassWall, _) => "wear at the wall's foot",
            (GroupKind::Infill, GroupState::Failed) => "the walls are open",
            (GroupKind::Infill, _) => "the daub is worn",
            (GroupKind::RoofFrame, GroupState::Failed) => "the roof fell in",
            (GroupKind::LoftJoists, GroupState::Failed) => "a loft fell",
            (GroupKind::Trusses, GroupState::Failed) => "a truss broke",
            (GroupKind::Purlins, GroupState::Failed) => "a purlin broke",
            (GroupKind::Ties, GroupState::Failed) if burnt => "a wall tie burnt through",
            (GroupKind::Ties, GroupState::Failed) => "a wall tie rotted through",
            (GroupKind::Ties, _) if burnt => "char in the wall ties",
            (GroupKind::Ties, _) => "rot in the wall ties",
            (_, GroupState::Failed) => "timber gave way",
            (_, _) if burnt => "char in the roofed timber",
            (_, _) => "rot in the roofed timber",
        };
        let words = match storey_of(c.group, kind, tall) {
            Some(storey) => format!("{words} on the {storey} storey"),
            None => words.to_owned(),
        };
        let over = if loaded { 0.0 } else { beyond(c.loss, w) };
        match shown.iter_mut().find(|(_, s)| *s == words) {
            Some(seen) => seen.0 = seen.0.max(over),
            None => shown.push((over, words)),
        }
    }
    shown.sort_by(|a, b| b.0.total_cmp(&a.0));
    shown
        .into_iter()
        .map(|(_, s)| s)
        .collect::<Vec<_>>()
        .join("; ")
}

/// Which storey group `group` of kind `kind` stands on, in words, where its building is `tall`
/// (three storeys or more) and the kind is one a storey has: its walls, posts and floor.
fn storey_of(group: u32, kind: GroupKind, tall: bool) -> Option<&'static str> {
    if !tall {
        return None;
    }
    let level = Level::from_code((group >> 24) as u8)?;
    match kind {
        GroupKind::MassWall | GroupKind::Posts | GroupKind::Ties => level.ordinal(),
        // A floor is the storey it carries.
        GroupKind::FloorJoists | GroupKind::TieBeams => {
            level.above_ground().then(|| level.ordinal()).flatten()
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use civ_grammar::{BuildingSpec, Footprint, HUT_VERSION, PARAMS, hut_params};

    fn id(n: u64) -> PermanentId {
        PermanentId::from_raw(n).expect("nonzero")
    }

    fn upkeep() -> Upkeep {
        Upkeep {
            covering: Wear {
                per_year: 0.06,
                shows_at: 0.15,
            },
            posts: Wear {
                per_year: 0.02,
                shows_at: 0.3,
            },
            infill: Wear {
                per_year: 0.05,
                shows_at: 0.2,
            },
            under_leak: Wear {
                per_year: 0.1,
                shows_at: 0.3,
            },
        }
    }

    fn hut() -> (Building, Expansion) {
        let rules = crate::build::tests::hut_rules();
        let mut params = [0; PARAMS];
        params[hut_params::EAVE_CM] = 180;
        params[hut_params::PITCH_CENTIDEG] = 4500;
        let spec = BuildingSpec {
            program: "core:building/hut".into(),
            version: HUT_VERSION,
            footprint: Footprint::Round {
                x: 10_000,
                y: 10_000,
                radius: 300,
            },
            storeys: 1,
            params,
            materials: vec!["t".into(), "t".into(), "h".into()],
            style_seed: 0,
        };
        let e = civ_grammar::expand(&spec, &civ_grammar::ProgramRules::Hut(rules)).expect("a hut");
        let mut b = Building::new(id(5), id(2), id(3), spec, SimTime::ZERO);
        b.stage = Stage::ALL.len() as u8;
        install_through(
            &mut b,
            &e,
            Stage::ALL.len(),
            0.5,
            7,
            [0.3, 0.1],
            SimTime::ZERO,
        );
        (b, e)
    }

    #[test]
    fn a_failure_is_told_by_what_took_its_section_char_or_rot() {
        // As before for a member no fire reached.
        assert_eq!(weakness_words(0.8, 0.1, 0.0), "");
        assert_eq!(weakness_words(0.5, 0.1, 0.0), "; they were poorly made");
        assert_eq!(weakness_words(0.8, 0.3, 0.0), "; they had rotted");
        assert_eq!(
            weakness_words(0.5, 0.3, 0.0),
            "; they were poorly made and had rotted"
        );
        // Mostly charred: the fire's, not rot.
        assert_eq!(weakness_words(0.8, 0.42, 0.42), "; a fire had charred them");
        assert_eq!(weakness_words(0.8, 0.3, 0.15), "; a fire had charred them");
        assert_eq!(
            weakness_words(0.5, 0.42, 0.3),
            "; they were poorly made and a fire had charred them"
        );
        // Mostly rot: told as rot, with char only where it alone took a quarter.
        assert_eq!(weakness_words(0.8, 0.42, 0.2), "; they had rotted");
        assert_eq!(
            weakness_words(0.8, 0.6, 0.25),
            "; they had rotted and a fire had charred them"
        );
        assert_eq!(
            weakness_words(0.8, 0.6, 0.35),
            "; a fire had charred them and they had rotted"
        );
        assert_eq!(
            weakness_words(0.5, 0.6, 0.35),
            "; they were poorly made, a fire had charred them and they had rotted"
        );
        assert_eq!(
            weakness_words(0.5, 0.6, 0.25),
            "; they were poorly made, had rotted and a fire had charred them"
        );
        // Too little lost to tell, however it was lost; char beyond the loss is the loss.
        assert_eq!(weakness_words(0.8, 0.2, 0.2), "");
        assert_eq!(weakness_words(0.8, 0.3, 0.9), "; a fire had charred them");
    }

    #[test]
    fn a_failure_s_words_turn_at_their_thresholds_exactly() {
        // Exactly a quarter of the section lost is told; a hair less is not.
        assert_eq!(weakness_words(0.8, 0.25, 0.0), "; they had rotted");
        assert_eq!(weakness_words(0.8, 0.25, 0.25), "; a fire had charred them");
        assert_eq!(weakness_words(0.8, 0.249, 0.0), "");
        // Exactly 0.6 of quality is made well enough; a hair less is poorly made.
        assert_eq!(weakness_words(0.6, 0.1, 0.0), "");
        assert_eq!(weakness_words(0.599, 0.1, 0.0), "; they were poorly made");
        // Half char and half rot is told as the fire's first, and rot that alone took exactly a
        // quarter is named too.
        assert_eq!(
            weakness_words(0.8, 0.5, 0.25),
            "; a fire had charred them and they had rotted"
        );
        assert_eq!(
            weakness_words(0.8, 0.375, 0.1875),
            "; a fire had charred them"
        );
    }

    #[test]
    fn a_tall_building_says_which_storey_shows_its_wear() {
        let (mut b, _) = hut();
        let u = upkeep();
        let worn = |group: u32, from: &GroupCondition| {
            let mut c = *from;
            c.group = group;
            c.loss = 0.5;
            c.state = GroupState::Symptom;
            c
        };
        let first = b.condition[0];
        let wall = |level: Level| civ_grammar::group_id(level, None, GroupKind::MassWall, 0);
        let ties = civ_grammar::group_id(Level::Upper, None, GroupKind::Ties, 0);
        // Two storeys: the words of version 2, whatever storey.
        b.condition = vec![
            worn(wall(Level::Ground), &first),
            worn(wall(Level::Upper), &first),
        ];
        assert_eq!(symptoms(&b, &u), "wear at the wall's foot");
        // Three: each storey's wall by name, and the ties in their own words.
        b.condition.push(worn(wall(Level::Third), &first));
        b.condition.push(worn(ties, &first));
        let words = symptoms(&b, &u);
        for storey in ["first", "second", "third"] {
            assert!(
                words.contains(&format!("wear at the wall's foot on the {storey} storey")),
                "{words}"
            );
        }
        assert!(
            words.contains("rot in the wall ties on the second storey"),
            "{words}"
        );
    }

    fn group_of(e: &Expansion, kind: GroupKind) -> u32 {
        e.groups
            .iter()
            .find(|g| g.kind == kind)
            .map(|g| g.id)
            .expect("a group of the kind")
    }

    #[test]
    fn skill_buys_consistency_not_strength() {
        let draws = |skill: f64| -> Vec<f32> {
            (0..2000)
                .map(|g| draw_quality(11, id(3), g, skill, [0.3, 0.1]))
                .collect()
        };
        let (novice, master) = (draws(0.0), draws(1.0));
        let mean = |v: &[f32]| v.iter().map(|&q| f64::from(q)).sum::<f64>() / v.len() as f64;
        let worst = |v: &[f32]| v.iter().copied().fold(1.0f32, f32::min);
        assert!(
            novice
                .iter()
                .chain(&master)
                .all(|&q| (MIN_QUALITY..=1.0).contains(&q))
        );
        // A half-normal's mean is 0.8 of its sigma: about 0.76 for a novice, 0.92 for a master.
        assert!((mean(&novice) - 0.76).abs() < 0.02, "{}", mean(&novice));
        assert!((mean(&master) - 0.92).abs() < 0.01, "{}", mean(&master));
        // What builders expect before any draw is that mean.
        assert!((expected_quality(0.0, [0.3, 0.1]) - mean(&novice)).abs() < 0.02);
        assert!((expected_quality(1.0, [0.3, 0.1]) - mean(&master)).abs() < 0.01);
        assert!(worst(&master) > 0.55 && worst(&novice) < 0.2);
        // A draw is made once: the same group of the same building draws the same.
        assert_eq!(
            draw_quality(11, id(3), 4, 0.5, [0.3, 0.1]),
            draw_quality(11, id(3), 4, 0.5, [0.3, 0.1])
        );
    }

    #[test]
    fn a_part_rebuilt_after_it_gave_way_is_a_new_draw_and_a_worn_one_keeps_its_quality() {
        let spread = [0.3, 0.1];
        let first = draw_quality(7, id(9), 3, 0.2, spread);
        let at = SimTime::from_minutes(1_000);
        let again = draw_rebuilt_quality(7, id(9), 3, at, 0.2, spread);
        assert_eq!(again, draw_rebuilt_quality(7, id(9), 3, at, 0.2, spread));
        assert_ne!(again, first, "a new draw");
        let later = SimTime::from_minutes(2_000);
        assert_ne!(again, draw_rebuilt_quality(7, id(9), 3, later, 0.2, spread));
        // Over many rebuildings a novice's parts are as uneven as their first ones.
        let mean = (0..2_000)
            .map(|t| {
                f64::from(draw_rebuilt_quality(
                    7,
                    id(9),
                    3,
                    SimTime::from_minutes(t),
                    0.0,
                    spread,
                ))
            })
            .sum::<f64>()
            / 2_000.0;
        assert!(
            (mean - (1.0 - 0.3 * (2.0 / std::f64::consts::PI).sqrt())).abs() < 0.02,
            "{mean}"
        );
        // Mending sets a rebuilt part's quality and leaves a worn one's.
        let (mut b, e) = hut();
        let u = upkeep();
        let covering = group_of(&e, GroupKind::Covering);
        let q = b.group(covering).expect("in place").quality;
        mend(&mut b, covering, 0.1, &u, SimTime::from_minutes(1), None);
        assert_eq!(b.group(covering).expect("in place").quality, q);
        mend(
            &mut b,
            covering,
            1.0,
            &u,
            SimTime::from_minutes(2),
            Some(0.42),
        );
        assert_eq!(b.group(covering).expect("in place").quality, 0.42);
    }

    #[test]
    fn a_finished_hut_has_its_five_groups_in_place_and_sound() {
        let (b, e) = hut();
        assert_eq!(e.groups.len(), 5);
        assert_eq!(b.condition.len(), e.groups.len());
        assert!(
            b.condition
                .iter()
                .all(|c| c.state == GroupState::Sound && c.loss == 0.0)
        );
        assert_eq!(leak(&b, &upkeep()), 0.0);
        assert_eq!(worst(&b, &upkeep()), None);
        assert_eq!(symptoms(&b, &upkeep()), "");
    }

    #[test]
    fn thatch_leaks_after_about_two_and_a_half_years_and_rots_the_roof_beneath_untended() {
        let (mut b, e) = hut();
        let u = upkeep();
        let covering = group_of(&e, GroupKind::Covering);
        let mut months = 0;
        while b.group(covering).expect("in place").state == GroupState::Sound {
            wear_month(&mut b, &u, 1.0, 1.0);
            months += 1;
        }
        // 0.15 at 0.06 a year: 30 months (11-08 §2.4: significant mending every 2–3 years).
        assert_eq!(months, 30);
        assert!(leak(&b, &u) < 1e-6, "just showing, barely leaking");
        assert_eq!(worst(&b, &u).map(|(g, _)| g), Some(covering));
        assert!(symptoms(&b, &u).contains("the thatch leaks"));
        // Untended for years more, the leak grows and the rafters beneath it begin to rot.
        for _ in 0..60 {
            wear_month(&mut b, &u, 1.0, 1.0);
        }
        let l = leak(&b, &u);
        assert!(l > 0.2 && l < 0.6, "{l}");
        let rafters = group_of(&e, GroupKind::RoofFrame);
        assert!(b.group(rafters).expect("in place").loss > 0.0);
        // The room under it shrinks with the leak.
        let room = room_left(&b, &u, &e, [0.0, 0.0, 3000.0]);
        assert!((room[2] - 3000.0 * (1.0 - l)).abs() < 1e-6);
        // Mending renews the thatch: dry again, and the rafters keep what they lost.
        let lost = b.group(covering).expect("in place").loss;
        mend(&mut b, covering, lost, &u, SimTime::from_minutes(1), None);
        assert_eq!(leak(&b, &u), 0.0);
        assert!(
            b.group(rafters).expect("in place").loss > 0.0,
            "upkeep changes only what it touches"
        );
    }

    #[test]
    fn posts_rot_faster_in_wet_ground_and_a_ruin_shelters_nothing() {
        let (mut wet, e) = hut();
        let (mut dry, _) = hut();
        let u = upkeep();
        let posts = group_of(&e, GroupKind::Posts);
        for _ in 0..12 * 10 {
            wear_month(&mut wet, &u, 2.0, 1.0);
            wear_month(&mut dry, &u, 0.7, 1.0);
        }
        let (w, d) = (
            wet.group(posts).expect("posts").loss,
            dry.group(posts).expect("posts").loss,
        );
        assert!((w - 0.4).abs() < 1e-3 && (d - 0.14).abs() < 1e-3, "{w} {d}");
        assert_eq!(wet.group(posts).expect("posts").state, GroupState::Symptom);
        assert!(symptoms(&wet, &u).contains("rot at the posts' foot"));
        // Untended, wet posts give way in their twenty-fifth year: a ruin.
        for _ in 0..12 * 15 {
            wear_month(&mut wet, &u, 2.0, 1.0);
        }
        assert_eq!(wet.state, BuildingState::Ruin);
        assert_eq!(room_left(&wet, &u, &e, [0.0, 0.0, 3000.0]), [0.0; 3]);
        assert_eq!(worst(&wet, &u), None, "a ruin is not mended");
    }

    #[test]
    fn timber_whose_loss_is_more_char_than_rot_shows_char() {
        let (mut b, e) = hut();
        let u = upkeep();
        let (posts, rafters) = (
            group_of(&e, GroupKind::Posts),
            group_of(&e, GroupKind::RoofFrame),
        );
        for c in &mut b.condition {
            if c.group == posts || c.group == rafters {
                c.loss = 0.42;
                c.state = GroupState::Symptom;
            }
        }
        settle_state(&mut b);
        let rot = symptoms(&b, &u);
        assert!(rot.contains("rot at the posts' foot"), "{rot}");
        assert!(rot.contains("rot in the roofed timber"), "{rot}");
        // Read with its fires: the rafters all char, the posts half: char on the rafters, and
        // the posts' rot as much as their char, so char.
        let charred = [(rafters, 0.42), (posts, 0.21)];
        let words = symptoms_charred(&b, &u, &charred);
        assert!(words.contains("char on the posts"), "{words}");
        assert!(words.contains("char in the roofed timber"), "{words}");
        assert!(!words.contains("rot"), "{words}");
        // Posts a fifth charred are more rot than char.
        let words = symptoms_charred(&b, &u, &[(rafters, 0.42), (posts, 0.2)]);
        assert!(words.contains("rot at the posts' foot"), "{words}");
        assert!(words.contains("char in the roofed timber"), "{words}");
        // The order is the wear's, worst first, whatever the cause.
        assert_eq!(
            words.split("; ").count(),
            rot.split("; ").count(),
            "{words} against {rot}"
        );
    }

    #[test]
    fn wall_ties_whose_loss_is_more_char_than_rot_show_char() {
        // A storey's wall ties worn: rot, read alone; char, read with fires that took more of
        // them than rot did; and, failed, burnt through rather than rotted through.
        let (mut b, _) = hut();
        let u = upkeep();
        let ties = civ_grammar::group_id(Level::Ground, None, GroupKind::Ties, 0);
        let mut c = b.condition[0];
        c.group = ties;
        c.loss = 0.4;
        c.state = GroupState::Symptom;
        b.condition = vec![c];
        assert_eq!(symptoms(&b, &u), "rot in the wall ties");
        assert_eq!(
            symptoms_charred(&b, &u, &[(ties, 0.2)]),
            "char in the wall ties"
        );
        assert_eq!(
            symptoms_charred(&b, &u, &[(ties, 0.19)]),
            "rot in the wall ties"
        );
        b.condition[0].loss = 1.0;
        b.condition[0].state = GroupState::Failed;
        assert_eq!(symptoms(&b, &u), "a wall tie rotted through");
        assert_eq!(
            symptoms_charred(&b, &u, &[(ties, 0.6)]),
            "a wall tie burnt through"
        );
    }

    #[test]
    fn thatch_daub_and_posts_wear_as_wet_as_the_month_was() {
        let (mut wet, e) = hut();
        let (mut dry, _) = hut();
        let (mut usual, _) = hut();
        let u = upkeep();
        let covering = group_of(&e, GroupKind::Covering);
        let posts = group_of(&e, GroupKind::Posts);
        // A year of months with twice their usual rain, half of it, and the usual.
        for _ in 0..12 {
            wear_month(&mut wet, &u, 1.0, 2.0);
            wear_month(&mut dry, &u, 1.0, 0.5);
            wear_month(&mut usual, &u, 1.0, 1.0);
        }
        let loss = |b: &Building, g: u32| f64::from(b.group(g).expect("in place").loss);
        let base = loss(&usual, covering);
        assert!((loss(&wet, covering) - 2.0 * base).abs() < 1e-5);
        assert!((loss(&dry, covering) - 0.5 * base).abs() < 1e-5);
        assert!((loss(&wet, posts) - 2.0 * loss(&usual, posts)).abs() < 1e-5);
        // A deluge wears no more than three months' worth; a month without rain still wears.
        let (mut deluge, _) = hut();
        let (mut drought, _) = hut();
        wear_month(&mut deluge, &u, 1.0, 10.0);
        wear_month(&mut drought, &u, 1.0, 0.0);
        let month = base / 12.0;
        assert!((loss(&deluge, covering) - WET_WEAR.1 * month).abs() < 1e-5);
        assert!((loss(&drought, covering) - WET_WEAR.0 * month).abs() < 1e-5);
    }

    #[test]
    fn a_covering_gone_is_laid_again_only_on_roof_timber_that_shows_nothing() {
        let (mut b, e) = hut();
        let u = upkeep();
        let covering = group_of(&e, GroupKind::Covering);
        let rafters = group_of(&e, GroupKind::RoofFrame);
        let set = |b: &mut Building, group: u32, loss: f32, state: GroupState| {
            let c = b
                .condition
                .iter_mut()
                .find(|c| c.group == group)
                .expect("in place");
            c.loss = loss;
            c.state = state;
        };
        // A third of the thatch is being renewed when a fire burns it away and chars the rafters.
        set(&mut b, covering, 0.3, GroupState::Symptom);
        b.repair = Some(Repair {
            group: covering,
            share: 0.3,
            work_h: 5.0,
        });
        set(&mut b, covering, 1.0, GroupState::Failed);
        set(&mut b, rafters, 0.42, GroupState::Symptom);
        settle_state(&mut b);
        // The charred rafters come first, the building ranked by its roof that is gone.
        assert_eq!(worst(&b, &u), Some((rafters, 1.0)));
        let r = repair_of(&b, &u).expect("a repair");
        assert_eq!((r.group, r.share, r.work_h), (rafters, 0.42, 0.0));
        // Once they show nothing the thatching begun goes on, renewing all of the thatch now.
        set(&mut b, rafters, 0.0, GroupState::Sound);
        let r = repair_of(&b, &u).expect("a repair");
        assert_eq!((r.group, r.share, r.work_h), (covering, 1.0, 5.0));
        assert_eq!(worst(&b, &u), Some((covering, 1.0)));
        // Thatch only worn is mended before rafters less far gone, as before.
        b.repair = None;
        set(&mut b, covering, 0.6, GroupState::Symptom);
        set(&mut b, rafters, 0.35, GroupState::Symptom);
        assert_eq!(worst(&b, &u).map(|(g, _)| g), Some(covering));
    }

    #[test]
    fn mending_a_group_takes_its_share_of_its_stage() {
        let (_, e) = hut();
        let covering = group_of(&e, GroupKind::Covering);
        let roof = &e.stages[Stage::Roof.index()];
        let half = mend_needs(&e, covering, 0.5).expect("needs");
        assert!((half.labour_h - roof.labour_h / 2.0).abs() < 1e-9);
        for (a, b) in half.materials_kg.iter().zip(&roof.materials_kg) {
            assert!((a - b / 2.0).abs() < 1e-9);
        }
        // Posts are a share of the frame's timber, with the rafters.
        let posts = group_of(&e, GroupKind::Posts);
        let frame = &e.stages[Stage::Frame.index()];
        let all = mend_needs(&e, posts, 1.0).expect("needs");
        assert!(all.labour_h > 0.0 && all.labour_h < frame.labour_h);
    }
}
