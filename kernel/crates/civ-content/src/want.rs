//! Wants (`kind = "want"`): what people want beyond food, fuel, tools and a roof, and what meeting
//! it is worth to them (slice B02; `docs/briefs/breadth-first.md` §5). The goods that meet it say so
//! by the effect `serve`, and a household weighs them by it (slice B05).

use civ_agents::effects::{Per, WantDef};
use serde::Deserialize;

/// The `kind` value of a want.
pub const KIND: &str = "want";
/// The id segment: `pack:want/name`.
pub const ID_KIND: &str = "want";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WantFile {
    pub kind: String,
    pub id: String,
    pub name: String,
    /// What meeting it whole is worth, hours a year of the holder's own work.
    pub hours_per_year: f64,
    /// Whose it is: `person` or `household`.
    pub per: String,
    /// Techniques one of the household must know, all of them, to have the want: technique ids.
    #[serde(default)]
    pub needs: Vec<String>,
}

fn per(name: &str) -> Option<Per> {
    match name {
        "person" => Some(Per::Person),
        "household" => Some(Per::Household),
        _ => None,
    }
}

impl WantFile {
    /// The compiled want, its techniques resolved (`None` if one is unknown or `per` is, which the
    /// checks report).
    pub fn def(&self, technique_index: &dyn Fn(&str) -> Option<usize>) -> Option<WantDef> {
        Some(WantDef {
            id: self.id.clone(),
            name: self.name.clone(),
            hours_per_year: self.hours_per_year,
            per: per(&self.per)?,
            needs: self
                .needs
                .iter()
                .map(|t| technique_index(t))
                .collect::<Option<Vec<_>>>()?,
        })
    }

    /// Range problems, as messages.
    pub fn problems(&self) -> Vec<String> {
        let mut p = Vec::new();
        if !(self.hours_per_year.is_finite()
            && self.hours_per_year > 0.0
            && self.hours_per_year <= 2_000.0)
        {
            p.push(format!(
                "`hours_per_year` must be above 0 and at most 2000 (got {})",
                self.hours_per_year
            ));
        }
        if per(&self.per).is_none() {
            p.push(format!(
                "unknown `per` `{}` (known: person, household)",
                self.per
            ));
        }
        p
    }
}
