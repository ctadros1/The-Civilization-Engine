//! Culture priors for founding groups (the owner's decisions of 2026-12-10, item 10; brief
//! `docs/briefs/culture-priors.md`, option (a), built as a candidate held until measured).
//!
//! A prior is how a founding group's founders are drawn, never a state of the group: it shifts
//! the mean about which each founder's value and norm endorsement is drawn, and the share of
//! founders who bring an ideology, each by no more than half the spread within a group, so that
//! groups always overlap (research 04-03 §3.3: more variation within populations than between).
//! Each founder still draws by their own key, so one seed with and without a prior gives the same
//! people with shifted holdings. Nothing else differs: no personality, skill, knowledge, good,
//! building, expectation or objection to taking (04-03 §2.3's table; 04-09 §3.1; 06-05 §1.7).
//!
//! The prior is read only for the founders' first draws, on the world's first midnight, and is
//! then let go: those born later draw about the content's mean, pulled toward their parents' as
//! everyone's children are, and from then on life and contact move what people hold as they always
//! do. No one carries a culture, and nothing after founding asks which one a group came with
//! (04-03 §5.2; 06-05 §3; 04-05 §5.1).

use civ_core::PermanentId;

use crate::ideology::IdeologyDef;
use crate::norm::NormDef;
use crate::values::ValueDef;

/// How a founding group's founders are drawn, by catalog index. Every number is an authoring
/// prior, not an estimate (no report gives how far founding groups differ).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Prior {
    /// `(value index, offset)`: added to the value's mean before it is squashed into −1 to 1, so
    /// a founder holds `tanh(atanh(v) + offset)` where the content's mean gives `v`.
    pub values: Vec<(u16, f64)>,
    /// `(norm index, offset)`: added to the endorsement's mean in log-odds.
    pub norms: Vec<(u16, f64)>,
    /// `(ideology index, share)`: the share of founders with no parents among them who bring it,
    /// in place of the ideology's `founders`.
    pub ideologies: Vec<(u16, f64)>,
}

impl Prior {
    /// `def` as a founder under this prior draws it: its mean moved by the prior's offset.
    pub fn value(&self, k: u16, def: &ValueDef) -> Option<ValueDef> {
        let &(_, offset) = self.values.iter().find(|&&(x, _)| x == k)?;
        let mut def = def.clone();
        def.mean += offset;
        Some(def)
    }

    /// `def` as a founder under this prior draws their endorsement of it.
    pub fn norm(&self, k: u16, def: &NormDef) -> Option<NormDef> {
        let &(_, offset) = self.norms.iter().find(|&&(x, _)| x == k)?;
        let mut def = def.clone();
        def.endorse_mean += offset;
        Some(def)
    }

    /// The share of founders under this prior who bring ideology `k`.
    pub fn founders(&self, k: u16, def: &IdeologyDef) -> f64 {
        self.ideologies
            .iter()
            .find(|&&(x, _)| x == k)
            .map_or(def.founders, |&(_, share)| share)
    }
}

/// The most a prior may move a mean: half the spread within a group, so that two groups under
/// opposite priors differ by at most one spread and every pair of groups overlaps.
pub fn largest_offset(sd: f64) -> f64 {
    0.5 * sd
}

/// The most a prior's founder share may differ from the content's `founders`: half the spread
/// of holding it among founders, `sqrt(p (1 − p))`.
pub fn largest_share_change(founders: f64) -> f64 {
    0.5 * (founders * (1.0 - founders)).max(0.0).sqrt()
}

/// A founding group's prior, until its founders have drawn: the settlement they founded, those
/// founders in id order, and the prior.
#[derive(Clone, Debug, PartialEq)]
pub struct FoundingPrior {
    pub settlement: PermanentId,
    pub founders: Vec<PermanentId>,
    pub prior: Prior,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::draw;
    use civ_core::rng::Rng64;

    fn autonomy() -> ValueDef {
        ValueDef {
            id: "core:value/autonomy".to_owned(),
            name: "autonomy".to_owned(),
            description: String::new(),
            high: String::new(),
            low: String::new(),
            mean: 0.0,
            sd: 0.8,
            heritability: 0.5,
            weight: 1.0,
        }
    }

    #[test]
    fn a_prior_moves_a_founders_draw_by_its_offset_and_groups_overlap() {
        let d = autonomy();
        let prior = Prior {
            values: vec![(0, 0.4)],
            ..Prior::default()
        };
        let shifted = prior.value(0, &d).expect("the prior names it");
        assert!(prior.value(1, &d).is_none());
        let n: u64 = 4000;
        let (mut plain, mut under) = (Vec::new(), Vec::new());
        for i in 0..n {
            let a = draw(None, None, &d, &mut Rng64::from_key(&[i]));
            let b = draw(None, None, &shifted, &mut Rng64::from_key(&[i]));
            // The same draw, moved by the offset before it is squashed.
            let want = (f64::from(a).atanh() + 0.4).tanh();
            assert!((f64::from(b) - want).abs() < 1e-5, "{a} {b}");
            // A founding child of founders under it is drawn about the moved mean too.
            let c = draw(Some(a), Some(a), &d, &mut Rng64::from_key(&[i, 1]));
            let e = draw(Some(b), Some(b), &shifted, &mut Rng64::from_key(&[i, 1]));
            let want = (f64::from(c).atanh() + 0.4).tanh();
            assert!((f64::from(e) - want).abs() < 1e-4, "{c} {e}");
            plain.push(f64::from(a));
            under.push(f64::from(b));
        }
        // The two groups overlap: a quarter of the prior's group holds less than the default
        // group's median.
        plain.sort_by(f64::total_cmp);
        let median = plain[n as usize / 2];
        let below = under.iter().filter(|&&v| v < median).count() as f64 / n as f64;
        assert!((0.2..0.4).contains(&below), "{below}");
        assert!((largest_offset(d.sd) - 0.4).abs() < 1e-12);
        assert!((largest_share_change(0.1) - 0.15).abs() < 1e-12);
    }
}
