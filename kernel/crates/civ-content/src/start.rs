//! Starts (`kind = "start"`): techniques a world's founders bring besides the people profile's,
//! and the skill some of them bring for that work (plan §2, core loop 1; brief
//! `docs/briefs/start-technology.md`; ADR-0008 §1 as amended), and crops they grow beside their
//! grain (slice B20c). A start is knowledge carried by people, never an era: it gives no buildings,
//! fields or institutions, and no goods but the tools and the seed that work needs, and gates
//! nothing.
//! One with an `[equipped]` table (content API 258, slice B10) is the exception the owner approved
//! on 2026-12-23: a labelled scenario, whose bands find a mill and homes standing on the first day.
//! It is never the default, its world carries a mark for good, and nothing is given after that day.
//! What follows from it (ore found or not, a kiln built when worth it, metal made) is decided by
//! people at run time.

use civ_agents::params::SecondCrop;
use serde::Deserialize;

/// The `kind` value of a start.
pub const KIND: &str = "start";
/// The id segment: `pack:start/name`.
pub const ID_KIND: &str = "start";
/// The most of the food they plan to grow that a start's people may grow as other crops than the
/// grain they live by, which is what their plans are reckoned in.
const MOST_SECOND: f64 = 0.5;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct StartFile {
    pub kind: String,
    pub id: String,
    pub name: String,
    pub description: String,
    /// Techniques founders bring besides the people profile's, each with the share of grown
    /// founders who know it, as the profile's `[knowledge] founders`; none by default, for a
    /// start that names a crop.
    #[serde(default)]
    pub founders: Vec<Founder>,
    /// Skills founders who know one of the start's techniques of that skill bring a level of;
    /// none by default.
    #[serde(default)]
    pub skills: Vec<Skill>,
    /// Crops its people grow beside the people profile's grain (content API 255, slice B20c); none
    /// by default.
    #[serde(default)]
    pub crops: Vec<Crop>,
    /// What stands and is held on the first day (content API 258, slice B10); without it the start
    /// is no scenario.
    #[serde(default)]
    pub equipped: Option<EquippedFile>,
}

/// The `[equipped]` table of a labelled scenario.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct EquippedFile {
    /// The founding bands it is meant for, which the Create page fills in.
    pub bands: u32,
    /// Days of ready food its people bring in place of the people profile's `provisions_days`;
    /// left out, as many as any founders.
    #[serde(default)]
    pub provisions_days: Option<f64>,
    /// Homes standing on the first day, by program.
    #[serde(default)]
    pub buildings: Vec<EquippedBuilding>,
    /// Machines set and ready to turn, one of each to a band.
    #[serde(default)]
    pub machines: Vec<EquippedMachine>,
    /// Food in store beside the ready food.
    #[serde(default)]
    pub stores: Vec<EquippedStore>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct EquippedBuilding {
    pub program: String,
    /// The bands that have it, the first band 1; none named, all.
    #[serde(default)]
    pub bands: Vec<u32>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct EquippedMachine {
    pub good: String,
    #[serde(default)]
    pub bands: Vec<u32>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct EquippedStore {
    pub good: String,
    /// Days of its people's food it holds.
    pub days: f64,
    #[serde(default)]
    pub bands: Vec<u32>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Crop {
    pub crop: String,
    /// The share of the food a household plans to grow that it means to grow of this crop.
    pub share: f64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Founder {
    pub technique: String,
    pub share: f64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Skill {
    pub skill: String,
    /// Levels a grown founder who knows the work brings: from, to.
    pub founder_level: [f64; 2],
}

impl StartFile {
    /// Range problems, as messages.
    pub fn problems(&self) -> Vec<String> {
        let mut p = Vec::new();
        if let Some(e) = &self.equipped {
            p.extend(e.problems());
        }
        if self.founders.is_empty() && self.crops.is_empty() {
            p.push("`founders` must name at least one technique, or `crops` a crop".to_owned());
        }
        for c in &self.crops {
            if !(c.share.is_finite() && c.share > 0.0) {
                p.push(format!(
                    "`crops` share of `{}` must be above 0 (got {})",
                    c.crop, c.share
                ));
            }
        }
        if self.crops.iter().map(|c| c.share).sum::<f64>() > MOST_SECOND {
            p.push(format!(
                "`crops` shares must come to at most {MOST_SECOND}: people plan by their grain"
            ));
        }
        for f in &self.founders {
            if !(f.share.is_finite() && f.share > 0.0 && f.share <= 1.0) {
                p.push(format!(
                    "`founders` share of `{}` must be above 0 and at most 1 (got {})",
                    f.technique, f.share
                ));
            }
        }
        for s in &self.skills {
            let [lo, hi] = s.founder_level;
            if !(lo.is_finite() && hi.is_finite() && 0.0 <= lo && lo <= hi && hi <= 1.0 && hi > 0.0)
            {
                p.push(format!(
                    "`skills` founder level of `{}` must satisfy 0 <= from <= to <= 1, to above 0",
                    s.skill
                ));
            }
        }
        p
    }
}

impl EquippedFile {
    /// Range problems, as messages.
    fn problems(&self) -> Vec<String> {
        let mut p = Vec::new();
        let most = civ_agents::found::MAX_FOUNDING_GROUPS as u32;
        if !(1..=most).contains(&self.bands) {
            p.push(format!(
                "`equipped.bands` must be 1 to {most} (got {})",
                self.bands
            ));
        }
        if self.buildings.is_empty() && self.machines.is_empty() && self.stores.is_empty() {
            p.push("`equipped` must give a building, a machine or a store".to_owned());
        }
        if let Some(d) = self.provisions_days
            && !(d.is_finite() && d >= 0.0)
        {
            p.push(format!(
                "`equipped.provisions_days` must be 0 or more (got {d})"
            ));
        }
        for s in &self.stores {
            if !(s.days.is_finite() && s.days > 0.0) {
                p.push(format!(
                    "`equipped.stores` days of `{}` must be above 0 (got {})",
                    s.good, s.days
                ));
            }
        }
        let named = (self.buildings.iter().map(|b| (&b.program, &b.bands)))
            .chain(self.machines.iter().map(|m| (&m.good, &m.bands)))
            .chain(self.stores.iter().map(|s| (&s.good, &s.bands)));
        for (what, bands) in named {
            if bands.iter().any(|b| !(1..=self.bands).contains(b)) {
                p.push(format!(
                    "`equipped` gives `{what}` to a band past its {}: bands are counted from 1",
                    self.bands
                ));
            }
        }
        p
    }
}

/// A compiled start.
#[derive(Clone, Debug, PartialEq)]
pub struct StartDef {
    /// Content id, for example `core:start/kilns_and_copper`.
    pub id: String,
    /// Display name.
    pub name: String,
    /// What the start adds, in a sentence or two.
    pub description: String,
    /// `(technique index, share 0-1)`, appended after the people profile's founders.
    pub founders: Vec<(usize, f64)>,
    /// `(skill index, [from, to])`: the level a grown founder who knows one of the start's
    /// techniques of that skill brings.
    pub skills: Vec<(usize, [f64; 2])>,
    /// The crops its people grow beside their grain, each with the share of their food it is meant
    /// to be.
    pub crops: Vec<SecondCrop>,
    /// What stands and is held on the first day; only a labelled scenario has any.
    pub equipped: Option<Equipped>,
}

/// What a labelled scenario's bands find on the first day (slice B10).
#[derive(Clone, Debug, PartialEq)]
pub struct Equipped {
    /// The founding bands it is meant for.
    pub bands: u32,
    /// Days of ready food its people bring, if other than any founders'.
    pub provisions_days: Option<f64>,
    /// Programs of homes, by building index: a household stands the home its people would lay out,
    /// where that is one of them.
    pub buildings: Vec<(usize, Bands)>,
    /// Machines, by good index, one to a band.
    pub machines: Vec<(usize, Bands)>,
    /// Food, by good index, and the days of its people's food each holds.
    pub stores: Vec<(usize, f64, Bands)>,
}

/// The bands that have something: those named, the first being 1, or all when none is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Bands(pub Vec<u32>);

impl Bands {
    /// Whether the band founded `n` bands after the first has it.
    pub fn has(&self, n: usize) -> bool {
        self.0.is_empty() || self.0.iter().any(|&b| b as usize == n + 1)
    }
}
