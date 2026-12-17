//! Crossings wanted (the ferry brief, stage 1, `docs/briefs/ferry.md` §6): options a household
//! weighs and drops because no walk reaches them, where the straight line to them is cut by a
//! river too big to wade, each counted at the near bank of that river in the household's walking
//! field. A record only: nothing reads it to choose. What a household holds fades by the same
//! half-life as its wades ([`crate::fords`]), so a bank it no longer wants to cross at weighs
//! little.

use std::collections::BTreeMap;

use civ_core::PermanentId;

use crate::uses::fading;

/// What was wanted across the water: the five kinds of option the brief counts (§6.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WantKind {
    /// An errand to a known seller in another settlement, to buy for itself or to sell at home.
    Errand,
    /// A visit to a known settlement.
    Visit,
    /// A move a giving-up plan weighs to a known destination.
    Move,
    /// Paid work offered at a known place.
    Hire,
    /// Ground to dig or look over for a dug material the household is short of.
    Ground,
}

impl WantKind {
    /// Every kind, in code order.
    pub const ALL: [WantKind; 5] = [
        WantKind::Errand,
        WantKind::Visit,
        WantKind::Move,
        WantKind::Hire,
        WantKind::Ground,
    ];

    /// Its code in saves.
    pub fn code(self) -> u8 {
        match self {
            WantKind::Errand => 0,
            WantKind::Visit => 1,
            WantKind::Move => 2,
            WantKind::Hire => 3,
            WantKind::Ground => 4,
        }
    }

    /// The kind of code `code`, if any.
    pub fn from_code(code: u8) -> Option<WantKind> {
        WantKind::ALL.into_iter().find(|k| k.code() == code)
    }

    /// A word for it in reports.
    pub fn word(self) -> &'static str {
        match self {
            WantKind::Errand => "errands",
            WantKind::Visit => "visits",
            WantKind::Move => "moves",
            WantKind::Hire => "hired work",
            WantKind::Ground => "ground to dig",
        }
    }
}

/// What a household holds of one kind of option it wanted at one near bank.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Want {
    /// The near bank: a land cell in the household's walking field beside a river cell nobody
    /// can wade.
    pub bank: u32,
    pub kind: WantKind,
    /// Days it wanted to cross there, fading.
    pub wants: f32,
    /// The hours of its own work those options were worth to it, fading (none for visits and
    /// moves).
    pub hours: f32,
    /// The day it last wanted to cross there, to which the fading was reckoned.
    pub day: i64,
}

/// What households wanted across water no walk crosses, by household, each in bank and kind
/// order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wants {
    pub households: BTreeMap<PermanentId, Vec<Want>>,
}

impl Wants {
    /// `household` wanted, on `day`, an option of `kind` worth `hours` across the river at `bank`.
    /// Counted at most once a day for each bank and kind: the first such option that day, so the
    /// record is a count of days wanted, whether a decision is weighed once or many times. Gives
    /// whether it was counted.
    pub fn wanted(
        &mut self,
        household: PermanentId,
        bank: u32,
        kind: WantKind,
        day: i64,
        hours: f32,
        half_life_days: f64,
    ) -> bool {
        let hours = if hours.is_finite() {
            hours.max(0.0)
        } else {
            0.0
        };
        let list = self.households.entry(household).or_default();
        match list.binary_search_by_key(&(bank, kind), |w| (w.bank, w.kind)) {
            Ok(i) => {
                let w = &mut list[i];
                if day <= w.day {
                    return false;
                }
                let f = fading(day - w.day, half_life_days);
                w.wants = w.wants * f + 1.0;
                w.hours = w.hours * f + hours;
                w.day = day;
            }
            Err(i) => list.insert(
                i,
                Want {
                    bank,
                    kind,
                    wants: 1.0,
                    hours,
                    day,
                },
            ),
        }
        true
    }

    /// What `household` holds, faded to `day`, in bank and kind order.
    pub fn held(
        &self,
        household: PermanentId,
        day: i64,
        half_life_days: f64,
    ) -> impl Iterator<Item = Want> + '_ {
        self.households
            .get(&household)
            .into_iter()
            .flatten()
            .map(move |w| faded(w, day, half_life_days))
    }

    /// Every household's holding, faded to `day`, by household, bank and kind.
    pub fn all_held(
        &self,
        day: i64,
        half_life_days: f64,
    ) -> impl Iterator<Item = (PermanentId, Want)> + '_ {
        self.households.iter().flat_map(move |(&h, list)| {
            list.iter().map(move |w| (h, faded(w, day, half_life_days)))
        })
    }

    /// Lets go of what households hold below `least` wants once faded to `day`, and of the
    /// households `keep` says are no more.
    pub fn forget(
        &mut self,
        day: i64,
        half_life_days: f64,
        least: f32,
        keep: impl Fn(PermanentId) -> bool,
    ) {
        self.households.retain(|&h, list| {
            list.retain(|w| w.wants * fading(day - w.day, half_life_days) >= least);
            keep(h) && !list.is_empty()
        });
    }

    /// Whether nobody holds any want.
    pub fn is_empty(&self) -> bool {
        self.households.is_empty()
    }

    /// What is wrong with the record, if anything: entries out of order or repeated, or counts
    /// or hours that are not counts or hours.
    pub fn problems(&self) -> Vec<String> {
        self.households
            .iter()
            .filter(|(_, list)| {
                list.is_empty()
                    || list
                        .windows(2)
                        .any(|w| (w[0].bank, w[0].kind) >= (w[1].bank, w[1].kind))
                    || list.iter().any(|w| {
                        !(w.wants.is_finite()
                            && w.wants >= 0.0
                            && w.hours.is_finite()
                            && w.hours >= 0.0)
                    })
            })
            .map(|(h, _)| format!("household {h}'s crossings wanted are out of order or malformed"))
            .collect()
    }
}

fn faded(w: &Want, day: i64, half_life_days: f64) -> Want {
    let f = fading(day - w.day, half_life_days);
    Want {
        wants: w.wants * f,
        hours: w.hours * f,
        day: day.max(w.day),
        ..*w
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(n: u64) -> PermanentId {
        PermanentId::from_raw(n).expect("non-zero")
    }

    #[test]
    fn wants_count_once_a_day_by_bank_and_kind_fade_and_are_let_go() {
        let mut w = Wants::default();
        assert!(w.wanted(id(2), 40, WantKind::Errand, 10, 3.0, 180.0));
        // The same bank and kind the same day: not counted again.
        assert!(!w.wanted(id(2), 40, WantKind::Errand, 10, 9.0, 180.0));
        assert!(w.wanted(id(2), 40, WantKind::Visit, 10, 0.0, 180.0));
        assert!(w.wanted(id(2), 30, WantKind::Errand, 10, 1.0, 180.0));
        assert!(w.wanted(id(3), 40, WantKind::Move, 10, 0.0, 180.0));
        let held: Vec<Want> = w.held(id(2), 10, 180.0).collect();
        assert_eq!(
            held.iter().map(|x| (x.bank, x.kind)).collect::<Vec<_>>(),
            vec![
                (30, WantKind::Errand),
                (40, WantKind::Errand),
                (40, WantKind::Visit)
            ]
        );
        assert_eq!((held[1].wants, held[1].hours), (1.0, 3.0));
        // A half-life on, what was held counts half; another day's want adds to it.
        assert!(w.wanted(id(2), 40, WantKind::Errand, 190, 2.0, 180.0));
        let e = w.held(id(2), 190, 180.0).nth(1).expect("held");
        assert!((e.wants - 1.5).abs() < 1e-6 && (e.hours - 3.5).abs() < 1e-6);
        assert!(w.problems().is_empty());
        // Below the least, let go of; and a household that is no more.
        w.forget(190, 180.0, 1.0, |h| h != id(3));
        assert_eq!(w.households.len(), 1);
        assert_eq!(w.held(id(2), 190, 180.0).count(), 1);
        // Hours that are not hours are counted as none.
        let mut v = Wants::default();
        v.wanted(id(5), 1, WantKind::Hire, 0, f32::NAN, 180.0);
        assert_eq!(v.held(id(5), 0, 180.0).next().map(|x| x.hours), Some(0.0));
    }

    #[test]
    fn a_malformed_record_is_a_problem() {
        let mut w = Wants::default();
        w.wanted(id(2), 40, WantKind::Errand, 10, 3.0, 180.0);
        w.wanted(id(2), 30, WantKind::Errand, 10, 1.0, 180.0);
        assert!(w.problems().is_empty());
        w.households.get_mut(&id(2)).expect("held").swap(0, 1);
        assert_eq!(w.problems().len(), 1);
        let mut v = Wants::default();
        v.wanted(id(2), 40, WantKind::Errand, 10, 3.0, 180.0);
        v.households.get_mut(&id(2)).expect("held")[0].wants = -1.0;
        assert_eq!(v.problems().len(), 1);
    }

    #[test]
    fn kinds_have_codes() {
        for k in WantKind::ALL {
            assert_eq!(WantKind::from_code(k.code()), Some(k));
        }
        assert_eq!(WantKind::from_code(5), None);
    }
}
