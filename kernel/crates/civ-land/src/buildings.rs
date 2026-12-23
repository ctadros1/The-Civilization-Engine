//! Plots and buildings (ADR-0004 §3): ground a household has claimed for its home, and the
//! building it raises there. A building keeps its design (a [`BuildingSpec`], whose footprint is
//! authoritative) and how far its construction has gone: the stage under way and the work done on
//! it. Work on a stage uses its materials in proportion, and stops where they run out (research
//! 11-04 §5.2: progress is the least of labour, material and capacity). Nothing here decides who
//! builds what, or where.

use civ_core::{PermanentId, SimTime};
use civ_grammar::{BuildingSpec, Stage};

use crate::fields::RectCm;

/// What a plot is claimed for, and what the building on it is for (ADR-0009 §7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlotUse {
    /// A household's home.
    Dwelling,
    /// A store for goods.
    Store,
    /// A workshop.
    Work,
    /// A hall a polity's gatherings meet in (M8d slice DC).
    Hall,
    /// A tower a polity's watch looks out from (M8d slice DC).
    Tower,
    /// A sickhouse, where the sick of a polity's households may lie (M10c slice EE).
    Sickhouse,
}

impl PlotUse {
    /// Every use, in a fixed order.
    pub const ALL: [PlotUse; 6] = [
        PlotUse::Dwelling,
        PlotUse::Store,
        PlotUse::Work,
        PlotUse::Hall,
        PlotUse::Tower,
        PlotUse::Sickhouse,
    ];

    /// The authored name: `dwelling`, `store`, `work`, `hall`, `tower` or `sickhouse`.
    pub fn name(self) -> &'static str {
        match self {
            PlotUse::Dwelling => "dwelling",
            PlotUse::Store => "store",
            PlotUse::Work => "work",
            PlotUse::Hall => "hall",
            PlotUse::Tower => "tower",
            PlotUse::Sickhouse => "sickhouse",
        }
    }

    /// The use with an authored name.
    pub fn from_name(name: &str) -> Option<PlotUse> {
        PlotUse::ALL.into_iter().find(|u| u.name() == name)
    }
}

/// Ground a household has claimed (ADR-0004 §3). A plot outlives its building.
#[derive(Clone, Debug, PartialEq)]
pub struct Plot {
    /// Permanent id.
    pub id: PermanentId,
    /// The household that claimed it.
    pub household: PermanentId,
    /// Where it is.
    pub rect: RectCm,
    /// What it is for.
    pub use_: PlotUse,
    /// When it was claimed.
    pub since: SimTime,
    /// Why its household chose it, where it weighed others (M8c slice CS, ADR-0030 §1).
    pub receipt: Option<SiteReceipt>,
    /// The parcel of a plan it was given, if it was (M8c slice CU; ADR-0030 §4).
    pub allotted: Option<Allotment>,
}

/// A parcel of a plan given to a household (M8c slice CU; ADR-0030 §4): the plan's law, the
/// parcel's index in its layout, and the rule it was given under.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Allotment {
    pub law: PermanentId,
    pub parcel: u16,
    pub rule: AllotRule,
}

/// How a plan's keeper gives a parcel (ADR-0030 §4): codes are saved, append only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AllotRule {
    /// To a household short of a home, the free parcel nearest the hearth first.
    Need,
    /// To a household that asks, a free parcel drawn by lot.
    Lot,
    /// To a household that pays the plan's fee to the store, the free parcel nearest the hearth.
    Offer,
    /// To a household whose eldest the keeper regards, the free parcel nearest the hearth.
    Standing,
}

impl AllotRule {
    /// Every rule, by code.
    pub const ALL: [AllotRule; 4] = [
        AllotRule::Need,
        AllotRule::Lot,
        AllotRule::Offer,
        AllotRule::Standing,
    ];

    /// Its code in saves.
    pub fn code(self) -> u8 {
        match self {
            AllotRule::Need => 0,
            AllotRule::Lot => 1,
            AllotRule::Offer => 2,
            AllotRule::Standing => 3,
        }
    }

    /// Its name in content.
    pub fn name(self) -> &'static str {
        match self {
            AllotRule::Need => "need",
            AllotRule::Lot => "lot",
            AllotRule::Offer => "offer",
            AllotRule::Standing => "standing",
        }
    }

    /// The rule named `name` in content.
    pub fn from_name(name: &str) -> Option<AllotRule> {
        AllotRule::ALL.into_iter().find(|r| r.name() == name)
    }

    /// Its name in words: "by need".
    pub fn words(self) -> &'static str {
        match self {
            AllotRule::Need => "by need",
            AllotRule::Lot => "by lot",
            AllotRule::Offer => "by offer",
            AllotRule::Standing => "by the keeper's choice",
        }
    }
}

/// What a household reckoned when it chose a plot for a home among others (ADR-0030 §1): how many
/// it weighed, and the hours over its reckoning's years the chosen and the next best would cost
/// it, its members' walks to where they go and the levelling. The difference is what the plot is
/// worth to that household; nobody else reads it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SiteReceipt {
    pub weighed: u16,
    pub hours: f32,
    /// The next best's hours; the chosen's own when it was the only one.
    pub next_hours: f32,
}

/// How a component group of a building stands (ADR-0009 §4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupState {
    /// Nothing shows.
    Sound,
    /// It shows its condition: a leak, a sag, rot at a post's foot, worn daub.
    Symptom,
    /// It has failed.
    Failed,
}

/// The condition of one component group of a building (ADR-0009 §4), kept from when the stage
/// that puts it in place is finished.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GroupCondition {
    /// The group's semantic id in its building's expansion (`civ_grammar::Group::id`).
    pub group: u32,
    /// Its quality: how well its members were fitted, as a share of what sound members of its
    /// sizes carry, drawn once from its builders' skill (ADR-0009 §6).
    pub quality: f32,
    /// Its loss: the share of its members' effective section lost, or of a covering worn.
    pub loss: f32,
    /// When it was put in place.
    pub installed: SimTime,
    /// When it was last repaired (when it was put in place, until then).
    pub repaired: SimTime,
    /// How it stands.
    pub state: GroupState,
}

/// How a building stands as a whole (ADR-0009 §4).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BuildingState {
    /// Standing.
    #[default]
    Standing,
    /// A part of it has failed, and the rest stands.
    Damaged,
    /// What held it up has failed: it shelters nobody and nothing.
    Ruin,
}

/// A building and how far its construction has gone.
#[derive(Clone, Debug, PartialEq)]
pub struct Building {
    /// Permanent id.
    pub id: PermanentId,
    /// The household it belongs to.
    pub household: PermanentId,
    /// The plot it stands on.
    pub plot: PermanentId,
    /// Its design.
    pub spec: BuildingSpec,
    /// The stage under way, an index into [`Stage::ALL`]; the number of stages once finished.
    pub stage: u8,
    /// Person-hours of a capable adult done on the stage under way.
    pub work_h: f32,
    /// When work began.
    pub started: SimTime,
    /// When the stage under way began (when it was finished, once finished).
    pub stage_since: SimTime,
    /// The firm it is the workshop of, if any (ADR-0009 §7): where the firm's work is done and
    /// its hired hands come once its roof is on (its stock is still kept, and sold, at its
    /// owners' home). A closed firm's building keeps the link until another open firm of its
    /// household that has none takes it.
    pub firm: Option<PermanentId>,
    /// Hours of the stage under way, each times the building skill of who did it: with
    /// `work_h`, how skilled its builders were on average when it is finished (ADR-0009 §6).
    pub skill_h: f32,
    /// The condition of each of its component groups put in place so far (ADR-0009 §4).
    pub condition: Vec<GroupCondition>,
    /// How it stands as a whole.
    pub state: BuildingState,
    /// Upkeep under way, if any.
    pub repair: Option<Repair>,
    /// The building its builders' taste followed when it was begun: the one that had moved
    /// their taste most (M3b slice R). `None` for one begun before any had, or before style.
    pub style_from: Option<PermanentId>,
    /// Peak water depth inside or at the building during the most recent flood, in centimetres.
    pub last_flood_depth_cm: u16,
    /// Days the building's floor or walls have remained wet from flooding.
    pub days_wet: u16,
    /// Work on emergency demolition; its last minute guards concurrent crew completions.
    pub demolition: Option<Demolition>,
    /// The polity that raised and owns it, if any (M8d slice DC, ADR-0031 §6): its work is the
    /// polity's households', given by choice, and `household` is only the one that keeps it.
    pub polity: Option<PermanentId>,
}

/// Physical work on a threatened building, separate from its eventual historical record.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Demolition {
    pub fire: u32,
    pub needed_h: f32,
    pub work_h: f32,
    pub last_minute: i64,
}

/// Upkeep under way on one of a building's groups (ADR-0009 §4): renewing a share of it, with
/// that share of its labour and materials.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Repair {
    /// The group's semantic id.
    pub group: u32,
    /// The share of it renewed.
    pub share: f32,
    /// Hours of a capable adult's work done on it.
    pub work_h: f32,
}

impl Building {
    /// A building begun at `now` to `spec` on `plot` by `household`: nothing done yet.
    pub fn new(
        id: PermanentId,
        household: PermanentId,
        plot: PermanentId,
        spec: BuildingSpec,
        now: SimTime,
    ) -> Building {
        Building {
            id,
            household,
            plot,
            spec,
            stage: 0,
            work_h: 0.0,
            started: now,
            stage_since: now,
            firm: None,
            skill_h: 0.0,
            condition: Vec::new(),
            state: BuildingState::Standing,
            repair: None,
            style_from: None,
            last_flood_depth_cm: 0,
            days_wet: 0,
            demolition: None,
            polity: None,
        }
    }

    /// The condition of group `group`, once it is in place.
    pub fn group(&self, group: u32) -> Option<&GroupCondition> {
        self.condition.iter().find(|c| c.group == group)
    }
}

/// Work left on a stage below which it counts as done, hours (about four seconds): work is kept
/// as `f32`, which cannot tell a stage of a few hundred hours from one a few millionths of an
/// hour short of it.
pub const STAGE_DONE_SLACK_H: f64 = 1e-3;

/// What a piece of building work did.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BuildWork {
    /// Hours of work counted.
    pub hours: f64,
    /// Kilograms of each material slot used.
    pub used_kg: Vec<f64>,
    /// The stage it finished, if it did.
    pub finished: Option<Stage>,
}

/// What a piece of upkeep did.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MendWork {
    /// Hours of work counted.
    pub hours: f64,
    /// Kilograms of each material slot used.
    pub used_kg: Vec<f64>,
    /// The repair is done.
    pub done: bool,
}

/// Material a stage can be short of without its work being held up, kilograms per slot: the last
/// scraps are found about the site (a tuning value). Without it, stores that spoil a little
/// between cutting and use could leave a stage forever a few hundred grams short.
pub const MATERIAL_SLACK_KG: f64 = 0.5;

/// Hours of a stage needing `labour_h` and `materials_kg` (per slot) that can still be done,
/// `done_h` already done, with `held_kg` of each slot's material at hand.
pub fn workable_h(labour_h: f64, done_h: f64, materials_kg: &[f64], held_kg: &[f64]) -> f64 {
    let left = (labour_h - done_h).max(0.0);
    let mut hours = left;
    if labour_h <= 0.0 {
        return hours;
    }
    for (need, held) in materials_kg.iter().zip(held_kg) {
        if *need > 0.0 {
            let per_h = need / labour_h;
            let held = held.max(0.0);
            if per_h * left > held + MATERIAL_SLACK_KG {
                hours = hours.min(held / per_h);
            }
        }
    }
    hours
}

impl Building {
    /// The stage under way, `None` once finished.
    pub fn stage(&self) -> Option<Stage> {
        Stage::from_index(usize::from(self.stage))
    }

    /// It still stands: it is not a ruin.
    pub fn standing(&self) -> bool {
        self.state != BuildingState::Ruin
    }

    /// The roof is on, and it stands: its sleepers and stores are sheltered.
    pub fn roofed(&self) -> bool {
        usize::from(self.stage) > Stage::Roof.index() && self.standing()
    }

    /// Every stage is done.
    pub fn finished(&self) -> bool {
        usize::from(self.stage) >= Stage::ALL.len()
    }

    /// Does up to `hours` of a capable adult's work on the stage under way, which needs
    /// `labour_h` and `materials_kg` per slot, with `held_kg` of each at hand. Work beyond what
    /// the stage needs or the materials allow is not counted. A ruin accepts no work,
    /// including work scheduled before it fell.
    pub fn work(
        &mut self,
        hours: f64,
        labour_h: f64,
        materials_kg: &[f64],
        held_kg: &[f64],
        now: SimTime,
    ) -> BuildWork {
        let mut done = BuildWork {
            used_kg: vec![0.0; materials_kg.len()],
            ..BuildWork::default()
        };
        if !self.standing() {
            return done;
        }
        let Some(stage) = self.stage() else {
            return done;
        };
        let before = f64::from(self.work_h);
        let h = hours
            .min(workable_h(labour_h, before, materials_kg, held_kg))
            .max(0.0);
        if labour_h > 0.0 {
            for (used, need) in done.used_kg.iter_mut().zip(materials_kg) {
                *used = need * h / labour_h;
            }
        }
        done.hours = h;
        let after = before + h;
        // Work is kept as `f32`: the stage is done once what is left is below what that can tell
        // apart at these sizes (a few seconds), not only when it is exactly nothing.
        if after + STAGE_DONE_SLACK_H >= labour_h {
            self.stage += 1;
            self.work_h = 0.0;
            self.stage_since = now;
            done.finished = Some(stage);
        } else {
            self.work_h = after as f32;
        }
        done
    }

    /// Does up to `hours` of a capable adult's work on the repair under way, which needs
    /// `labour_h` and `materials_kg` per slot, with `held_kg` of each at hand, as [`Building::work`]
    /// does on a stage. Nothing without a repair under way.
    pub fn mend_work(
        &mut self,
        hours: f64,
        labour_h: f64,
        materials_kg: &[f64],
        held_kg: &[f64],
    ) -> MendWork {
        let mut done = MendWork {
            used_kg: vec![0.0; materials_kg.len()],
            ..MendWork::default()
        };
        let Some(r) = self.repair.as_mut() else {
            return done;
        };
        let before = f64::from(r.work_h);
        let h = hours
            .min(workable_h(labour_h, before, materials_kg, held_kg))
            .max(0.0);
        if labour_h > 0.0 {
            for (used, need) in done.used_kg.iter_mut().zip(materials_kg) {
                *used = need * h / labour_h;
            }
        }
        done.hours = h;
        let after = before + h;
        done.done = after + STAGE_DONE_SLACK_H >= labour_h;
        r.work_h = if done.done { labour_h } else { after } as f32;
        done
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use civ_grammar::{Footprint, HUT_VERSION};

    fn building() -> Building {
        Building::new(
            PermanentId::from_raw(9).expect("non-zero"),
            PermanentId::from_raw(2).expect("non-zero"),
            PermanentId::from_raw(8).expect("non-zero"),
            BuildingSpec {
                program: "core:building/hut".into(),
                version: HUT_VERSION,
                footprint: Footprint::Round {
                    x: 1000,
                    y: 1000,
                    radius: 300,
                },
                storeys: 1,
                params: [0; civ_grammar::PARAMS],
                materials: Vec::new(),
                style_seed: 0,
            },
            SimTime::ZERO,
        )
    }

    #[test]
    fn work_uses_materials_in_proportion_and_stops_where_they_run_out() {
        let mut b = building();
        b.stage = Stage::Frame.index() as u8;
        // 40 h of frame work needing 800 kg of timber: 20 kg an hour. 100 kg at hand: 5 h.
        assert_eq!(workable_h(40.0, 0.0, &[800.0, 0.0], &[100.0, 0.0]), 5.0);
        let done = b.work(8.0, 40.0, &[800.0, 0.0], &[100.0, 0.0], SimTime::ZERO);
        assert_eq!(done.hours, 5.0);
        assert_eq!(done.used_kg, vec![100.0, 0.0]);
        assert_eq!(done.finished, None);
        // With timber enough, the stage finishes and the next begins.
        let done = b.work(50.0, 40.0, &[800.0, 0.0], &[1000.0, 0.0], SimTime::ZERO);
        assert_eq!(done.hours, 35.0);
        assert_eq!(done.finished, Some(Stage::Frame));
        assert_eq!(b.stage(), Some(Stage::Walls));
        assert!(!b.roofed());
    }

    #[test]
    fn a_building_is_roofed_before_it_is_finished() {
        let mut b = building();
        b.stage = Stage::Roof.index() as u8;
        assert!(!b.roofed());
        b.work(10.0, 10.0, &[], &[], SimTime::ZERO);
        assert!(b.roofed() && !b.finished());
        b.work(10.0, 10.0, &[], &[], SimTime::ZERO);
        assert!(b.finished() && b.stage().is_none());
        // Finished, it takes no more work.
        assert_eq!(b.work(10.0, 10.0, &[], &[], SimTime::ZERO).hours, 0.0);
    }

    #[test]
    fn queued_work_cannot_spend_materials_on_an_unfinished_ruin() {
        let mut b = building();
        b.stage = Stage::Roof.index() as u8;
        b.work_h = 2.0;
        b.state = BuildingState::Ruin;
        let before = b.clone();
        let done = b.work(10.0, 10.0, &[300.0], &[300.0], SimTime::ZERO);
        assert_eq!(done.hours, 0.0);
        assert_eq!(done.used_kg, vec![0.0]);
        assert_eq!(done.finished, None);
        assert_eq!(b, before);
    }

    #[test]
    fn a_stage_is_not_held_up_by_its_last_scraps_of_material() {
        let mut b = building();
        b.stage = Stage::Walls.index() as u8;
        // 93 h of walls needing 186 kg of rods: 2 kg an hour. With 92.9 h done, 0.2 kg is left
        // to put in and none is at hand: the scraps about the site do.
        b.work_h = 92.9;
        assert!((workable_h(93.0, 92.9, &[0.0, 186.0], &[0.0, 0.0]) - 0.1).abs() < 1e-4);
        let done = b.work(1.0, 93.0, &[0.0, 186.0], &[0.0, 0.0], SimTime::ZERO);
        assert_eq!(done.finished, Some(Stage::Walls));
        // More than the slack short, the work waits for the material.
        assert_eq!(workable_h(93.0, 90.0, &[0.0, 186.0], &[0.0, 0.0]), 0.0);
    }

    #[test]
    fn a_stage_finishes_although_its_hours_do_not_fit_an_f32() {
        // 100.1 h is 100.09999847 h as an f32: work done in pieces up to it still ends the stage.
        let mut b = building();
        b.work(66.6, 100.1, &[], &[], SimTime::ZERO);
        let done = b.work(50.0, 100.1, &[], &[], SimTime::ZERO);
        assert_eq!(done.finished, Some(Stage::Foundation));
        assert_eq!(b.stage(), Some(Stage::Frame));
        // And a stage saved a hair short of done finishes with the next minute of work.
        b.work_h = (100.1f64 - 2e-6) as f32;
        b.stage = 0;
        assert!(workable_h(100.1, f64::from(b.work_h), &[], &[]) < STAGE_DONE_SLACK_H);
        assert_eq!(
            b.work(1.0 / 60.0, 100.1, &[], &[], SimTime::ZERO).finished,
            Some(Stage::Foundation)
        );
    }
}
