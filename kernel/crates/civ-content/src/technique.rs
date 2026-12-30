//! Techniques (`kind = "technique"`): practical capabilities people know, learn and can lose
//! (ADR-0008 §1). What a technique gates is named by the work: recipes, activities and building
//! programs name the technique they need. Who knows what, and how it spreads, is decided by
//! people at run time.

use civ_agents::better::LEAST_HOURS;
use civ_agents::params::{self, Hazard, TechniqueDef};
use serde::Deserialize;

/// The `kind` value of a technique.
pub const KIND: &str = "technique";
/// The id segment: `pack:technique/name`.
pub const ID_KIND: &str = "technique";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TechniqueFile {
    pub kind: String,
    pub id: String,
    pub name: String,
    /// What a competent person can do, completing "A competent person can …".
    pub can: String,
    /// The skill whose practice it is: a skill id, or "" for none.
    pub domain: String,
    /// Prerequisites: alternative routes, each a list of technique ids; empty for none.
    pub requires: Vec<Vec<String>>,
    /// Activities whose practice counts toward finding it: activity ids.
    pub tried_in: Vec<String>,
    /// Goods a household must hold to try it: good ids.
    pub needs: Vec<String>,
    /// Content API 162 (M10a slice DS): goods its settlement must know a deposit of, with some
    /// left, to try it: good ids. Empty by default.
    #[serde(default)]
    pub needs_known: Vec<String>,
    /// Qualified hours of experiment to a median find.
    pub e50_h: f64,
    /// Hours of work beside someone who knows it that teach it.
    pub learn_h: f64,
    /// Children brought up in a household that knows it learn it at the work's age.
    pub upbringing: bool,
    /// The household problem it answers, which draws people to try toward it.
    pub answers: Answers,
    /// Content API 179 (M10c slice EA): the share of each complication's deaths in childbirth an
    /// attendant who knows it prevents; none by default.
    #[serde(default)]
    pub birth: Option<BirthEffect>,
    /// Content API 180 (M10c slice EB, second part): how many learners one teacher's session
    /// serves whole; 3 by default (research 06-08 §5.3: 1-3 for crafts).
    #[serde(default = "default_group")]
    pub group: u16,
    /// Content API 182 (M10c slice EC): how many times its `learn_h` learning it from a record
    /// alone takes; 0 by default, heard of from the page but not learnt there.
    #[serde(default)]
    pub codified: f64,
    /// Content API 252 (slice B13a): the share of its chances of a child a couple who know it
    /// escape while wholly minded to wait; 0 by default.
    #[serde(default)]
    pub spares_births: f64,
    /// Content API 257 (slice B14a): how its recipes' work gets better with a place's practice;
    /// not at all by default.
    #[serde(default)]
    pub better: Option<Better>,
}

/// How a technique's work gets better with a place's practice (slice B14a).
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Better {
    /// Hours of practice in one place that bring it half of the way to `least_hours`.
    pub half_h: f64,
    /// The share of the first hours that endless practice would leave.
    pub least_hours: f64,
}

fn default_group() -> u16 {
    3
}

/// What a technique of birth care prevents (M10c slice EA): the share of each complication's
/// deaths, 0-1.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct BirthEffect {
    #[serde(default)]
    pub bleeding: f64,
    #[serde(default)]
    pub infection: f64,
    #[serde(default)]
    pub obstructed: f64,
}

/// The household troubles a technique might ease (ADR-0008 §3).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Answers {
    /// Goods lost to spoilage: good ids.
    pub spoilage: Vec<String>,
    /// Content API 250 (slice B06): works that eat a household's hours: activity ids.
    #[serde(default)]
    pub activities: Vec<String>,
    /// Goods a household needs and goes without: good ids.
    #[serde(default)]
    pub goods: Vec<String>,
    /// Harms that come on it: `fire`, `flood`, `illness` or `hunger`.
    #[serde(default)]
    pub hazards: Vec<String>,
    /// Content API 251 (slice B05): wants of theirs that go unmet: want ids.
    #[serde(default)]
    pub wants: Vec<String>,
}

fn hazard(name: &str) -> Option<Hazard> {
    Hazard::ALL.into_iter().find(|h| h.name() == name)
}

impl TechniqueFile {
    /// The compiled technique, with its references resolved (`None` if one is unknown, which
    /// the cross-file check reports).
    pub fn def(
        &self,
        skill_index: &dyn Fn(&str) -> Option<usize>,
        technique_index: &dyn Fn(&str) -> Option<usize>,
        activity_index: &dyn Fn(&str) -> Option<usize>,
        good_index: &dyn Fn(&str) -> Option<usize>,
        want_index: &dyn Fn(&str) -> Option<usize>,
    ) -> Option<TechniqueDef> {
        let domain = if self.domain.is_empty() {
            None
        } else {
            Some(skill_index(&self.domain)?)
        };
        Some(TechniqueDef {
            id: self.id.clone(),
            name: self.name.clone(),
            can: self.can.clone(),
            domain,
            requires: self
                .requires
                .iter()
                .map(|route| route.iter().map(|t| technique_index(t)).collect())
                .collect::<Option<Vec<Vec<usize>>>>()?,
            tried_in: self
                .tried_in
                .iter()
                .map(|a| activity_index(a))
                .collect::<Option<Vec<_>>>()?,
            needs: self
                .needs
                .iter()
                .map(|g| good_index(g))
                .collect::<Option<Vec<_>>>()?,
            needs_known: self
                .needs_known
                .iter()
                .map(|g| good_index(g))
                .collect::<Option<Vec<_>>>()?,
            e50_h: self.e50_h,
            learn_h: self.learn_h,
            upbringing: self.upbringing,
            answers_spoilage: self
                .answers
                .spoilage
                .iter()
                .map(|g| good_index(g))
                .collect::<Option<Vec<_>>>()?,
            answers: params::Answers {
                activities: self
                    .answers
                    .activities
                    .iter()
                    .map(|a| activity_index(a))
                    .collect::<Option<Vec<_>>>()?,
                goods: self
                    .answers
                    .goods
                    .iter()
                    .map(|g| good_index(g))
                    .collect::<Option<Vec<_>>>()?,
                hazards: self
                    .answers
                    .hazards
                    .iter()
                    .filter_map(|h| hazard(h))
                    .collect(),
                wants: self
                    .answers
                    .wants
                    .iter()
                    .map(|w| want_index(w))
                    .collect::<Option<Vec<_>>>()?,
            },
            birth: self
                .birth
                .as_ref()
                .map_or([0.0; 3], |b| [b.bleeding, b.infection, b.obstructed]),
            group: self.group,
            codified: self.codified,
            spares_births: self.spares_births,
            better: self.better.map(|b| params::Better {
                half_h: b.half_h,
                least_hours: b.least_hours,
            }),
        })
    }

    /// Range problems, as messages.
    pub fn problems(&self) -> Vec<String> {
        let mut p = Vec::new();
        if self.can.trim().is_empty() {
            p.push("`can` says what a competent person can do; it must not be empty".to_owned());
        }
        if !(self.e50_h.is_finite() && self.e50_h > 0.0) {
            p.push(format!("`e50_h` must be positive (got {})", self.e50_h));
        }
        if !(self.learn_h.is_finite() && self.learn_h > 0.0) {
            p.push(format!("`learn_h` must be positive (got {})", self.learn_h));
        }
        if self.requires.iter().any(Vec::is_empty) {
            p.push(
                "every route in `requires` names at least one technique (leave `requires` empty \
                 for none)"
                    .to_owned(),
            );
        }
        if self.requires.iter().flatten().any(|t| *t == self.id) {
            p.push("a technique cannot require itself".to_owned());
        }
        for h in &self.answers.hazards {
            if hazard(h).is_none() {
                p.push(format!(
                    "`answers.hazards` names `{h}`; hazards are `{}`",
                    Hazard::ALL.map(Hazard::name).join("`, `")
                ));
            }
        }
        if self.group == 0 {
            p.push("`group` must be at least 1".to_owned());
        }
        if !(self.codified.is_finite() && (self.codified == 0.0 || self.codified >= 1.0))
            || self.codified > 100.0
        {
            p.push(format!(
                "`codified` must be 0 or between 1 and 100 (got {})",
                self.codified
            ));
        }
        if !(self.spares_births.is_finite() && (0.0..=1.0).contains(&self.spares_births)) {
            p.push(format!(
                "`spares_births` must be between 0 and 1 (got {})",
                self.spares_births
            ));
        }
        if let Some(b) = &self.better {
            if !(b.half_h.is_finite() && b.half_h > 0.0) {
                p.push(format!(
                    "`better.half_h` must be positive (got {})",
                    b.half_h
                ));
            }
            if !(LEAST_HOURS..1.0).contains(&b.least_hours) {
                p.push(format!(
                    "`better.least_hours` must be at least {LEAST_HOURS} and under 1 (got {})",
                    b.least_hours
                ));
            }
        }
        if let Some(b) = &self.birth {
            for (name, v) in [
                ("bleeding", b.bleeding),
                ("infection", b.infection),
                ("obstructed", b.obstructed),
            ] {
                if !(v.is_finite() && (0.0..=1.0).contains(&v)) {
                    p.push(format!("`birth.{name}` must be between 0 and 1 (got {v})"));
                }
            }
        }
        p
    }
}
