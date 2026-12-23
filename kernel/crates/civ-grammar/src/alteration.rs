//! Compares a saved design with a proposed alteration without mutating either.
//! A quote covers added members only. It never authorizes work or transfers condition.

use std::collections::{BTreeMap, BTreeSet};

use crate::{
    BuildingSpec, Expansion, GrammarError, Level, Part, PartKind, ProgramRules, Stage, StageNeeds,
    expand, frame, frame_materials as fm, frame_params as fp, presentation,
};

/// A proposed floor inside an existing roof. Capacity applies only after completion.
#[derive(Clone, Debug, PartialEq)]
pub struct LoftAddition {
    pub proposed: BuildingSpec,
    pub delta: DesignDelta,
    pub stages: [StageNeeds; 2],
    pub storage_kg: f64,
}

/// Quote one bay chosen by the designer, keeping any existing joist section and ladder.
/// The new floor must be reachable from its ladder without crossing an unfloored bay.
pub fn quote_loft(
    before: &BuildingSpec,
    rules: &ProgramRules,
    bay: u8,
    first_joist_cm: i32,
) -> Result<LoftAddition, GrammarError> {
    let ProgramRules::Frame(r) = rules else {
        return Err(GrammarError::OutOfRange("only frames support lofts".into()));
    };
    let old = expand(before, rules)?;
    let mask = before.params[fp::LOFT_BAYS];
    if i32::from(bay) >= before.params[fp::BAYS] || mask & (1 << bay) != 0 {
        return Err(GrammarError::OutOfRange(
            "no free bay at that position".into(),
        ));
    }
    let mut proposed = before.clone();
    let next = mask | (1 << bay);
    let run = next >> next.trailing_zeros();
    if run & (run + 1) != 0 {
        return Err(GrammarError::OutOfRange("disconnected loft floor".into()));
    }
    proposed.params[fp::LOFT_BAYS] = next;
    if proposed.params[fp::JOIST_CM] == 0 {
        proposed.params[fp::JOIST_CM] = first_joist_cm;
    }
    let new = expand(&proposed, rules)?;
    let delta = compare_expanded(before, &old, &proposed, &new)?;
    if !delta.removed.is_empty() {
        return Err(GrammarError::OutOfRange(
            "loft requires moving installed parts".into(),
        ));
    }
    let mut joists = 0;
    let mut deck = None;
    let mut ladders = 0;
    for p in &delta.added {
        if (p.id >> 24) as u8 != Level::Loft.code() {
            return Err(GrammarError::OutOfRange(
                "unexpected addition outside loft".into(),
            ));
        }
        match (p.kind, p.stage, p.material) {
            (PartKind::Joist, Stage::Frame, Some(fm::TIMBER)) => joists += 1,
            (PartKind::Decking, Stage::Finish, Some(fm::BOARDS)) if deck.is_none() => {
                deck = Some(p.size)
            }
            (PartKind::Ladder, Stage::Finish, Some(fm::BOARDS)) => ladders += 1,
            _ => return Err(GrammarError::OutOfRange("unpriced loft member".into())),
        }
    }
    let Some([length, width, _]) = deck else {
        return Err(GrammarError::OutOfRange("missing loft deck".into()));
    };
    if joists == 0 || ladders != i32::from(mask == 0) {
        return Err(GrammarError::OutOfRange(
            "missing support or incorrect access".into(),
        ));
    }
    let area = f64::from(length) * f64::from(width) * 0.0001;
    let storage_kg = area * r.loft_kg_per_m2;
    let bill = frame::floor_bill(
        r,
        joists,
        f64::from(width),
        f64::from(proposed.params[fp::JOIST_CM]),
        area,
        f64::from(ladders),
    );
    let needs = |stage, labour_h, slot: u8, kg| {
        let mut materials_kg = vec![0.0; fm::COUNT];
        materials_kg[usize::from(slot)] = kg;
        StageNeeds {
            stage,
            labour_h,
            materials_kg,
        }
    };
    let stages = [
        needs(Stage::Frame, bill.joist_h, fm::TIMBER, bill.joist_kg),
        needs(
            Stage::Finish,
            bill.deck_h + bill.access_h,
            fm::BOARDS,
            bill.boards_kg,
        ),
    ];
    if ![
        storage_kg,
        bill.joist_kg,
        bill.boards_kg,
        stages[0].labour_h,
        stages[1].labour_h,
    ]
    .into_iter()
    .all(|v| v.is_finite() && v > 0.0)
    {
        return Err(GrammarError::OutOfRange(
            "invalid loft capacity or cost".into(),
        ));
    }
    Ok(LoftAddition {
        proposed,
        delta,
        stages,
        storage_kg,
    })
}

/// Exact geometric changes within one program and grammar version, ordered by semantic id.
/// A replacement appears in both `removed` and `added`, even when its id is unchanged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DesignDelta {
    /// Parts identical in geometry, stage, material slot and resolved material good.
    pub unchanged: Vec<Part>,
    /// Old parts absent or changed in the proposal. Their removal still needs physical work.
    pub removed: Vec<Part>,
    /// Proposed parts absent or changed in the old design. None is installed by comparison.
    pub added: Vec<Part>,
    /// Groups with identical measures, material, membership and member geometry.
    /// Condition still belongs to the existing building, not this derived comparison.
    pub unchanged_groups: Vec<u32>,
}

fn material(spec: &BuildingSpec, slot: Option<u8>) -> Result<Option<&str>, GrammarError> {
    slot.map(|slot| {
        spec.materials
            .get(usize::from(slot))
            .map(String::as_str)
            .ok_or_else(|| GrammarError::OutOfRange("alteration material slot is absent".into()))
    })
    .transpose()
}

/// Expand and compare two designs in the same semantic-id namespace.
/// Both rules are explicit so changed content cannot silently count as unchanged construction.
pub fn compare(
    before: &BuildingSpec,
    before_rules: &ProgramRules,
    after: &BuildingSpec,
    after_rules: &ProgramRules,
) -> Result<DesignDelta, GrammarError> {
    let old = expand(before, before_rules)?;
    let new = expand(after, after_rules)?;
    compare_expanded(before, &old, after, &new)
}

fn compare_expanded(
    before: &BuildingSpec,
    old: &Expansion,
    after: &BuildingSpec,
    new: &Expansion,
) -> Result<DesignDelta, GrammarError> {
    if before.program != after.program || old.grammar != new.grammar || old.version != new.version {
        return Err(GrammarError::OutOfRange(
            "alteration comparison requires the same program and grammar version".into(),
        ));
    }
    let indexed = |e: &Expansion| -> Result<BTreeMap<u32, Part>, GrammarError> {
        let mut result = BTreeMap::new();
        for part in &e.parts {
            if result.insert(part.id, *part).is_some() {
                return Err(GrammarError::OutOfRange(
                    "alteration comparison requires unique part ids".into(),
                ));
            }
        }
        Ok(result)
    };
    let old_parts = indexed(old)?;
    let new_parts = indexed(new)?;
    // Validate every used slot, including parts which have no counterpart.
    for (spec, e) in [(before, old), (after, new)] {
        for slot in e
            .parts
            .iter()
            .map(|p| p.material)
            .chain(e.groups.iter().map(|g| g.material))
        {
            material(spec, slot)?;
        }
    }
    let mut unchanged = BTreeSet::new();
    for (id, part) in &old_parts {
        if let Some(next) = new_parts.get(id)
            && part == next
            && material(before, part.material)? == material(after, next.material)?
        {
            unchanged.insert(*id);
        }
    }
    let members = |e: &Expansion| {
        let mut groups: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
        for part in &e.parts {
            if let Some(group) = presentation::part_group(e, part) {
                groups.entry(group).or_default().insert(part.id);
            }
        }
        groups
    };
    let old_members = members(old);
    let new_members = members(new);
    let mut unchanged_groups = Vec::new();
    for group in &old.groups {
        if new.groups.iter().any(|next| next == group)
            && material(before, group.material)? == material(after, group.material)?
            && old_members.get(&group.id) == new_members.get(&group.id)
            && old_members
                .get(&group.id)
                .is_none_or(|ids| ids.is_subset(&unchanged))
        {
            unchanged_groups.push(group.id);
        }
    }
    unchanged_groups.sort_unstable();
    Ok(DesignDelta {
        unchanged: old_parts
            .values()
            .filter(|p| unchanged.contains(&p.id))
            .copied()
            .collect(),
        removed: old_parts
            .values()
            .filter(|p| !unchanged.contains(&p.id))
            .copied()
            .collect(),
        added: new_parts
            .values()
            .filter(|p| !unchanged.contains(&p.id))
            .copied()
            .collect(),
        unchanged_groups,
    })
}
