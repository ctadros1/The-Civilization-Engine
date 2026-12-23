//! Assess a storage addition without starting work or changing what the household keeps.

use super::*;
use crate::structure;
use civ_grammar::{GroupKind, ProgramRules, alteration, frame_params as fp};
use civ_land::{BuildingState, GroupCondition, GroupState};

/// A household's option at the current instant. A shortage is in actual goods, across stages.
#[derive(Clone, Debug, PartialEq)]
pub struct LoftAssessment {
    pub quote: alteration::LoftAddition,
    pub bay: u8,
    pub newly_sheltered_kg: f64,
    /// Hours of the household's own work saved by reduced spoilage.
    pub saved_h: f64,
    /// Work to fit the new members plus hauling them, as for a new store.
    pub cost_h: f64,
    pub short_kg: Vec<(usize, f64)>,
    /// Lowest strength ratio under a full store, before transient storm or snow loads.
    pub margin: f64,
}

impl LoftAssessment {
    /// Screen proposals before comparing spare labour, deadlines and other uses of stock.
    pub fn worth_considering(&self) -> bool {
        self.newly_sheltered_kg > 0.0
            && self.short_kg.is_empty()
            && self.margin >= 1.0
            && self.saved_h > self.cost_h
    }
}

impl Population {
    /// Consider the next contiguous bay of a finished timber frame. No resources are reserved.
    pub fn assess_loft(
        &self,
        now: SimTime,
        params: &PeopleParams,
        catalog: &Catalog,
        land_params: &LandParams,
        land: &Land,
        b: &Building,
    ) -> Option<LoftAssessment> {
        if !b.finished()
            || b.state != BuildingState::Standing
            || b.polity.is_some()
            || b.repair.is_some()
            || b.demolition.is_some()
            || b.condition.iter().any(|c| c.state != GroupState::Sound)
        {
            return None;
        }
        let index = catalog.building_index(&b.spec.program)?;
        let def = catalog.buildings.get(index)?;
        let ProgramRules::Frame(frame) = &def.rules else {
            return None;
        };
        let mask = b.spec.params[fp::LOFT_BAYS];
        let bay = (i32::BITS - mask.leading_zeros()) as u8;
        if !frame.lofts
            || i32::from(bay) >= b.spec.params[fp::BAYS]
            || !params.build.programs.contains(&index)
        {
            return None;
        }
        let hh = self.household(b.household)?;
        if !self.can_build(catalog, &hh.members, b) {
            return None;
        }
        let goods = &catalog.goods;
        let stores = stores_now(hh, now, params, goods);
        let tools = household_tools(&stores, goods);
        let skill = hh
            .members
            .iter()
            .filter_map(|id| self.person(*id))
            .filter(|p| {
                let age = p.age_years(now);
                catalog.activities.iter().any(|a| {
                    a.behavior == Behavior::Build
                        && age >= a.min_age_years
                        && age <= a.max_age_years
                        && a.technique.is_none_or(|t| p.knows(t))
                        && a.tools
                            .iter()
                            .all(|&t| tools.get(t).copied().unwrap_or(0.0) >= decide::MIN_TOOL)
                })
            })
            .map(|p| def.skill.map_or(0.5, |k| p.skill(k)))
            .max_by(f64::total_cmp)?;
        let caution = self.caution(hh.settlement, def.technique, now, &params.build.caution);
        let joist = build::cautious_section(def.design?.joist_cm, 3.0, frame.joist_cm.1, caution);
        let quote = alteration::quote_loft(&b.spec, &def.rules, bay, joist).ok()?;
        // Joists and boards often draw from one timber pile. Deduct that pile only once.
        let mut required = BTreeMap::<usize, f64>::new();
        for stage in &quote.stages {
            for (slot, &kg) in stage
                .materials_kg
                .iter()
                .enumerate()
                .filter(|(_, kg)| **kg > 0.0)
            {
                let good = catalog.good_index(quote.proposed.materials.get(slot)?)?;
                *required.entry(good).or_default() += kg;
            }
        }
        let kg: f64 = required.values().sum();
        let cost_h = quote.stages.iter().map(|s| s.labour_h).sum::<f64>()
            + kg / params.household.carry_kg.max(1e-6) * build::HAUL_H_PER_LOAD;
        let mut short_kg = Vec::new();
        let mut remaining = stores;
        for (good, kg) in required {
            let held = remaining.get_mut(good)?;
            if *held < kg {
                short_kg.push((good, kg - *held));
            }
            *held = (*held - kg).max(0.0);
        }
        let overflow = storage_overflow(hh, &remaining, goods);
        let newly_sheltered_kg = overflow.iter().sum::<f64>().min(quote.storage_kg);
        let saved_h = if newly_sheltered_kg > 0.0 {
            let costs: Vec<_> = self
                .own_costs_with(catalog, params, land_params, land, hh, now)
                .into_iter()
                .map(Option::unwrap_or_default)
                .collect();
            build::store_saves_h(
                &overflow,
                goods,
                &costs,
                [0.0, quote.storage_kg, 0.0],
                params.household.raised_store_factor,
                params.build.store_horizon_days,
            )
        } else {
            0.0
        };
        let quality = condition::expected_quality(skill, params.build.quality_spread) as f32;
        let e = civ_grammar::expand(&quote.proposed, &def.rules).ok()?;
        let margin = full_store_margin(b, &e, catalog, now, quality)?;
        Some(LoftAssessment {
            quote,
            bay,
            newly_sheltered_kg,
            cost_h,
            saved_h,
            short_kg,
            margin,
        })
    }
}

/// Weigh the proposed geometry with the *installed* members' quality and section loss.
/// Only the one new joist group receives an estimate. Masonry needs a separate wall check.
fn full_store_margin(
    b: &Building,
    e: &Expansion,
    catalog: &Catalog,
    now: SimTime,
    quality: f32,
) -> Option<f64> {
    let full = e.storage_kg.map(|kg| vec![kg]);
    let loads = loads::loads_on(b, e, &full);
    let mut added = 0;
    let mut margin = f64::INFINITY;
    for g in &e.groups {
        if g.kind == GroupKind::MassWall {
            return None;
        }
        let c = match b.group(g.id) {
            Some(old) => *old,
            None if g.kind == GroupKind::LoftJoists => {
                added += 1;
                GroupCondition {
                    group: g.id,
                    quality,
                    loss: 0.0,
                    installed: now,
                    repaired: now,
                    state: GroupState::Sound,
                }
            }
            None => return None,
        };
        if matches!(
            g.kind,
            GroupKind::Covering | GroupKind::Infill | GroupKind::Floor
        ) {
            continue;
        }
        let good = catalog.good_index(b.spec.materials.get(usize::from(g.material?))?)?;
        let timber = catalog.goods.get(good)?.timber?;
        let strength = structure::margin(g, &c, e, &loads, &timber).strength;
        if strength.is_nan() {
            return None;
        }
        margin = margin.min(strength);
    }
    (added == 1 && margin.is_finite()).then_some(margin)
}
