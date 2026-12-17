//! Cultures (`kind = "culture"`): optional priors on how a founding group's founders are drawn
//! (the owner's decisions of 2026-12-10, item 10; brief `docs/briefs/culture-priors.md`, option
//! (a), built as a candidate held until measured). A culture moves the mean about which founders
//! draw each value it names and their endorsement of each norm it names, and the share of founders
//! who bring each ideology it names, each by at most half the spread within a group, so groups
//! always overlap (research 04-03 §3.3). It is a prior on founding, never a state: no one carries
//! it, and those born later draw about the content's own priors, pulled toward their parents'.
//! It gives no goods, skills, knowledge, buildings or abilities, and no biological difference.

use std::collections::BTreeMap;

use serde::Deserialize;

/// The `kind` value of a culture.
pub const KIND: &str = "culture";
/// The id segment: `pack:culture/name`.
pub const ID_KIND: &str = "culture";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CultureFile {
    pub kind: String,
    pub id: String,
    pub name: String,
    pub description: String,
    /// Value id to the offset of its mean, before it is squashed into −1 to 1.
    #[serde(default)]
    pub values: BTreeMap<String, f64>,
    /// Norm id to the offset of its endorsement's mean, in log-odds.
    #[serde(default)]
    pub norms: BTreeMap<String, f64>,
    /// Ideology id to the share of founders (with no parents among them) who bring it.
    #[serde(default)]
    pub ideologies: BTreeMap<String, f64>,
}

impl CultureFile {
    /// Range problems, as messages.
    pub fn problems(&self) -> Vec<String> {
        let mut p = Vec::new();
        if self.values.is_empty() && self.norms.is_empty() && self.ideologies.is_empty() {
            p.push("a culture must name at least one value, norm or ideology".to_owned());
        }
        for (field, map) in [("values", &self.values), ("norms", &self.norms)] {
            for (id, &offset) in map {
                if !offset.is_finite() || offset == 0.0 {
                    p.push(format!(
                        "`{field}` offset of `{id}` must be a number other than 0 (got {offset})"
                    ));
                }
            }
        }
        for (id, &share) in &self.ideologies {
            if !(share.is_finite() && share > 0.0 && share < 1.0) {
                p.push(format!(
                    "`ideologies` share of `{id}` must be above 0 and below 1, so a group's \
                     founders may both bring it and not (got {share})"
                ));
            }
        }
        p
    }
}

/// A compiled culture.
#[derive(Clone, Debug, PartialEq)]
pub struct CultureDef {
    /// Content id, for example `core:culture/households_first`.
    pub id: String,
    /// Display name.
    pub name: String,
    /// What it shifts, in a sentence or two.
    pub description: String,
    /// How its founders are drawn, by catalog index.
    pub prior: civ_agents::culture::Prior,
}
