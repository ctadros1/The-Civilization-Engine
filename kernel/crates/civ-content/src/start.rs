//! Starts (`kind = "start"`): techniques a world's founders bring besides the people profile's,
//! and the skill some of them bring for that work (plan §2, core loop 1; brief
//! `docs/briefs/start-technology.md`; ADR-0008 §1 as amended), crops they grow beside their
//! grain (slice B20c), and beasts some of them bring (slice B20d). A start is what people know and
//! drive before them, never an era: it gives no buildings, fields or institutions, and no goods but
//! the beasts, tools and seed that work needs, and gates nothing.
//! What follows from it (ore found or not, a kiln built when worth it, metal made) is decided by
//! people at run time.

use civ_agents::params::{BroughtBeast, SecondCrop};
use serde::Deserialize;

/// The `kind` value of a start.
pub const KIND: &str = "start";
/// The id segment: `pack:start/name`.
pub const ID_KIND: &str = "start";
/// The most of the food they plan to grow that a start's people may grow as other crops than the
/// grain they live by, which is what their plans are reckoned in.
const MOST_SECOND: f64 = 0.5;
/// The most heads of one beast a start may have a family bring: a founding band brings few.
const MOST_BEASTS: u32 = 20;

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
    /// Beasts its founding families bring (content API 260, slice B20d); none by default.
    #[serde(default)]
    pub beasts: Vec<Beast>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Beast {
    /// The beast, by the content id of its good.
    pub beast: String,
    /// The share of founding families that bring any.
    pub share: f64,
    /// The most a family brings, in heads: one that brings any brings from one to this.
    pub most: u32,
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
        if self.founders.is_empty() && self.crops.is_empty() && self.beasts.is_empty() {
            p.push(
                "`founders` must name at least one technique, or `crops` a crop, or `beasts` a beast"
                    .to_owned(),
            );
        }
        for b in &self.beasts {
            if !(b.share.is_finite() && b.share > 0.0 && b.share <= 1.0) {
                p.push(format!(
                    "`beasts` share of `{}` must be above 0 and at most 1 (got {})",
                    b.beast, b.share
                ));
            }
            if !(1..=MOST_BEASTS).contains(&b.most) {
                p.push(format!(
                    "`beasts` most of `{}` must be between 1 and {MOST_BEASTS} (got {})",
                    b.beast, b.most
                ));
            }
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
    /// The beasts its founding families bring, few and uneven.
    pub beasts: Vec<BroughtBeast>,
}
