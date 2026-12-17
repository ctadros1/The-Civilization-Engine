//! Starts (`kind = "start"`): techniques a world's founders bring besides the people profile's,
//! and the skill some of them bring for that work (plan §2, core loop 1; brief
//! `docs/briefs/start-technology.md`; ADR-0008 §1 as amended). A start is knowledge carried by
//! people, never an era: it gives no goods, buildings, fields or institutions, and gates nothing.
//! What follows from it (ore found or not, a kiln built when worth it, metal made) is decided by
//! people at run time.

use serde::Deserialize;

/// The `kind` value of a start.
pub const KIND: &str = "start";
/// The id segment: `pack:start/name`.
pub const ID_KIND: &str = "start";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct StartFile {
    pub kind: String,
    pub id: String,
    pub name: String,
    pub description: String,
    /// Techniques founders bring besides the people profile's, each with the share of grown
    /// founders who know it, as the profile's `[knowledge] founders`.
    pub founders: Vec<Founder>,
    /// Skills founders who know one of the start's techniques of that skill bring a level of;
    /// none by default.
    #[serde(default)]
    pub skills: Vec<Skill>,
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
        if self.founders.is_empty() {
            p.push("`founders` must name at least one technique".to_owned());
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
}
