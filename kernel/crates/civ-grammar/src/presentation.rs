//! Associates existing geometry with the component groups that own its condition.
//! This does not alter a design, its geometry, costs, or frozen expansion hashes.

use crate::{Expansion, Grammar, GroupKind as G, Level as L, Part, PartKind as P, group_id};

/// The condition group for a rendered member, or none for ground work and unmodelled fittings.
pub fn part_group(e: &Expansion, p: &Part) -> Option<u32> {
    let id = if e.grammar == Grammar::Hut {
        let (level, kind) = match p.kind {
            P::Post => (L::Ground, G::Posts),
            P::Rafter => (L::Roof, G::RoofFrame),
            P::Wattle | P::Daub => (L::Ground, G::Infill),
            P::Thatch => (L::Roof, G::Covering),
            P::Floor => (L::Ground, G::Floor),
            _ => return None,
        };
        group_id(level, None, kind, 0)
    } else {
        let level = L::from_code((p.id >> 24) as u8)?;
        let slot = ((p.id >> 16) & 255) as u8;
        let bay = slot.checked_sub(1);
        let index = (p.id & 255) as u8;
        let floor = match level {
            L::Loft => G::LoftJoists,
            L::Ground => G::RaisedFloor,
            _ => G::FloorJoists,
        };
        match p.kind {
            P::Post => group_id(level, None, G::Posts, index),
            P::FloorPost => group_id(L::Ground, None, G::Posts, 2),
            P::TieBeam | P::WallPlate => group_id(level, None, G::TieBeams, 0),
            P::Joist | P::Decking => group_id(level, bay, floor, 0),
            P::Rafter | P::Ridge => {
                // The end frame's rafters belong to the final bay, not a nonexistent next bay.
                let last = e
                    .groups
                    .iter()
                    .filter(|g| g.kind == G::RoofFrame)
                    .map(|g| ((g.id >> 16) & 255) as u8)
                    .max()?;
                group_id(L::Roof, slot.min(last).checked_sub(1), G::RoofFrame, 0)
            }
            P::Thatch | P::Tile => group_id(L::Roof, None, G::Covering, index),
            P::Wattle | P::Daub => group_id(L::Ground, None, G::Infill, index / 2),
            P::GableInfill => group_id(L::Ground, None, G::Infill, index),
            P::MassWall if level == L::Roof || index >= 4 => return None,
            P::MassWall => group_id(
                if e.version >= 3 { level } else { L::Ground },
                None,
                G::MassWall,
                index / 2,
            ),
            P::Floor => group_id(L::Ground, None, G::Floor, 0),
            P::Truss => group_id(L::Roof, None, G::Trusses, 0),
            P::Purlin => group_id(L::Roof, None, G::Purlins, index),
            P::WallTie => group_id(level, None, G::Ties, 0),
            _ => return None,
        }
    };
    e.groups.iter().any(|g| g.id == id).then_some(id)
}
