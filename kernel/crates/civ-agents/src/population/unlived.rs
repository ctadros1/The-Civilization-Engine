//! What a day lived by household had time for, or wanted, and did not live, and why (plan §9, "Time
//! past a once-a-day limit is counted"). Counters beside those of claims ([`super::Dealt`]): the day
//! writes them as it is lived, nothing people do reads them, and they are not saved.
//!
//! They close. Of the minutes a part of a day had to share, some were cut at a limit, some were in a
//! part with nothing to choose, and the rest were wanted; and what was wanted less what was lived is
//! what [`LOSSES`] took, one by one, the time rounding added being less than nothing.

use civ_land::FieldTask;

use crate::params::Behavior;

const BEHAVIORS: usize = Behavior::ALL.len();
const TASKS: usize = FieldTask::ALL.len();

/// The parts of a day lived by household, in the order [`Unlived`] keeps them.
pub const DAY_PARTS: [&str; 3] = ["morning", "afternoon", "evening"];

/// What comes between the minutes wanted and the minutes lived, in the order [`Unlived`] keeps them.
/// The second and the last are time lived beyond what was wanted, and are kept as less than nothing.
pub const LOSSES: [&str; 7] = [
    "fractions dropped",
    "fractions rounded up",
    "repetitions granted and taken back",
    "claims drawn otherwise than wanted",
    "gave way to another gathering",
    "tasks finished",
    "their time used by a later block",
];
/// A fraction of a repetition that was neither lived nor rounded up.
pub(super) const DROPPED: usize = 0;
/// What a repetition more adds to the fraction it was rounded up from.
pub(super) const ROUNDED_UP: usize = 1;
/// The same of a repetition granted to an option whose fraction was then lived instead: no loss to
/// that option, but time the rounding gave out and nobody had.
pub(super) const TAKEN_BACK: usize = 2;
/// A claim wanted, less one laid.
pub(super) const DRAWN: usize = 3;
/// A gathering that gave way to a petition of the same evening, or the other way about.
pub(super) const GAVE_WAY: usize = 4;
/// What was left of a block whose field task was finished, whoever finished it, or whose new ground
/// was built on.
pub(super) const FINISHED: usize = 5;
/// Repetitions a later block of the part lived in that time.
pub(super) const REUSED: usize = 6;

/// How preparing stood in a part's list before a block that finished its task, in the order
/// [`Unlived`] keeps them: what is left over goes only to later blocks. New ground marked out counts
/// as ground left to prepare, though a part marks out no more than one piece of it.
pub const PREPARING_EARLIER: [&str; 3] = [
    "no preparing earlier",
    "preparing earlier, its ground finished too",
    "preparing earlier, ground left to prepare",
];

/// The ground preparing was open on, in the order [`Unlived`] keeps them.
pub const PREPARING_ON: [&str; 2] = ["ground held", "new ground"];

/// What days lived by household did not live, each by the part of the day (counters, not saved; read
/// by no decision). Minutes are with the walks; behaviours are in [`Behavior::ALL`] order and tasks in
/// [`FieldTask::ALL`]'s.
#[derive(Clone, Debug, PartialEq)]
pub struct Unlived {
    /// Minutes there were to share.
    pub to_share: [f64; DAY_PARTS.len()],
    /// Of them, minutes of parts in which there was nothing to choose.
    pub no_choice: [f64; DAY_PARTS.len()],
    /// Minutes an option had once a day was chosen for past its one time in the part, and that were
    /// given to nobody, by its behaviour.
    pub cut: [[f64; BEHAVIORS]; DAY_PARTS.len()],
    /// Where the minutes past those limits are shared out among a part's other options, what each
    /// behaviour has of them. Reckoned the same whether or not the day does share them out.
    pub passed: [[f64; BEHAVIORS]; DAY_PARTS.len()],
    /// Minutes wanted and not lived, by what took them ([`LOSSES`]) and behaviour.
    pub lost: [[[f64; BEHAVIORS]; LOSSES.len()]; DAY_PARTS.len()],
    /// Blocks left before they were all lived as their field task was finished, by the task, and
    /// the minutes that left over. Minutes passed on to a later block whose own task was finished in
    /// its turn are left over again and told again here, but once in `unused`.
    pub ended: [[u32; TASKS]; DAY_PARTS.len()],
    pub freed: [[f64; TASKS]; DAY_PARTS.len()],
    /// Of those minutes, the ones no later block used, by how preparing stood
    /// ([`PREPARING_EARLIER`]). Time is used up in the order it was left.
    pub unused: [[[f64; PREPARING_EARLIER.len()]; TASKS]; DAY_PARTS.len()],
    /// Parts of somebody's day in which preparing was among the options, by its ground
    /// ([`PREPARING_ON`]), and of those the parts in which it was scored at or below nought.
    pub open: [[u32; PREPARING_ON.len()]; DAY_PARTS.len()],
    pub worthless: [[u32; PREPARING_ON.len()]; DAY_PARTS.len()],
}

impl Default for Unlived {
    fn default() -> Self {
        const PARTS: usize = DAY_PARTS.len();
        Unlived {
            to_share: [0.0; PARTS],
            no_choice: [0.0; PARTS],
            cut: [[0.0; BEHAVIORS]; PARTS],
            passed: [[0.0; BEHAVIORS]; PARTS],
            lost: [[[0.0; BEHAVIORS]; LOSSES.len()]; PARTS],
            ended: [[0; TASKS]; PARTS],
            freed: [[0.0; TASKS]; PARTS],
            unused: [[[0.0; PREPARING_EARLIER.len()]; TASKS]; PARTS],
            open: [[0; PREPARING_ON.len()]; PARTS],
            worthless: [[0; PREPARING_ON.len()]; PARTS],
        }
    }
}

impl Unlived {
    /// Counts `minutes` wanted of behaviour `by` in `part` of a day and taken by loss `how`.
    pub(super) fn lose(&mut self, part: usize, by: Option<usize>, how: usize, minutes: f64) {
        if let Some(by) = by {
            self.lost[part][how][by] += minutes;
        }
    }

    /// Counts what rounding made of an option wanted `want` times of `length` minutes each. It was
    /// rounded to `rounded` whole repetitions; where its fraction is `shortened`, the fraction is
    /// lived, and a repetition granted for it is taken back.
    pub(super) fn round(
        &mut self,
        part: usize,
        by: Option<usize>,
        (want, length): (f64, f64),
        rounded: u32,
        shortened: bool,
    ) {
        let left = (want - f64::from(rounded)) * length;
        if left < 0.0 {
            self.lose(part, by, ROUNDED_UP, left);
            if shortened {
                self.lose(part, by, TAKEN_BACK, -left);
            }
        } else if !shortened {
            self.lose(part, by, DROPPED, left);
        }
    }

    /// Counts a block of field work `task` left in `part` with `minutes` of it unlived.
    pub(super) fn end(&mut self, part: usize, task: usize, minutes: f64) {
        self.ended[part][task] += 1;
        self.freed[part][task] += minutes;
    }

    /// Counts what no block of `part` used of the time finished tasks left it.
    pub(super) fn leave_unused(&mut self, part: usize, freed: &Freed) {
        for &(task, earlier, minutes) in &freed.left {
            self.unused[part][task][earlier] += minutes;
        }
    }

    /// Adds what `o` counted.
    pub fn add(&mut self, o: &Unlived) {
        self.with(o, |a, b| *a += b, |a, b| *a += b);
    }

    /// What was counted since `before`, an earlier count of the same days.
    pub fn since(&self, before: &Unlived) -> Unlived {
        let mut d = self.clone();
        d.with(before, |a, b| *a -= b, |a, b| *a -= b);
        d
    }

    fn with(&mut self, o: &Unlived, minutes: fn(&mut f64, f64), times: fn(&mut u32, u32)) {
        let each = |a: &mut [f64], b: &[f64]| {
            a.iter_mut().zip(b).for_each(|(a, &b)| minutes(a, b));
        };
        each(&mut self.to_share, &o.to_share);
        each(&mut self.no_choice, &o.no_choice);
        each(self.cut.as_flattened_mut(), o.cut.as_flattened());
        each(self.passed.as_flattened_mut(), o.passed.as_flattened());
        each(self.freed.as_flattened_mut(), o.freed.as_flattened());
        each(
            self.lost.as_flattened_mut().as_flattened_mut(),
            o.lost.as_flattened().as_flattened(),
        );
        each(
            self.unused.as_flattened_mut().as_flattened_mut(),
            o.unused.as_flattened().as_flattened(),
        );
        let each = |a: &mut [u32], b: &[u32]| {
            a.iter_mut().zip(b).for_each(|(a, &b)| times(a, b));
        };
        each(self.ended.as_flattened_mut(), o.ended.as_flattened());
        each(self.open.as_flattened_mut(), o.open.as_flattened());
        each(
            self.worthless.as_flattened_mut(),
            o.worthless.as_flattened(),
        );
    }
}

/// The time finished field tasks have left over in the part of a day being lived.
#[derive(Debug, Default)]
pub(super) struct Freed {
    /// By the block that left it, the first first: its task, how preparing stood before it (an index
    /// into [`PREPARING_EARLIER`]), and its minutes not used yet.
    left: Vec<(usize, usize, f64)>,
    earlier: usize,
}

impl Freed {
    /// A block of preparing was lived, its ground `finished` before its time was up or not.
    pub(super) fn prepared(&mut self, finished: bool) {
        self.earlier = self.earlier.max(if finished { 1 } else { 2 });
    }

    /// A block of `task` left `minutes` over.
    pub(super) fn leave(&mut self, task: usize, minutes: f64) {
        self.left.push((task, self.earlier, minutes));
    }

    /// A later block used `minutes` of them.
    pub(super) fn reuse(&mut self, mut minutes: f64) {
        for (_, _, left) in &mut self.left {
            let used = left.min(minutes);
            *left -= used;
            minutes -= used;
        }
    }
}

/// Of `waking` minutes shared among options chosen with probability `probs`, of `lengths` minutes
/// each and had at most `caps` times: for each option, its minutes past its limit that nobody had,
/// and the minutes it has more of where those past every limit are shared out. `want` is how often
/// each is given and `shared` how often it is where they are shared out, so the first is nothing once
/// the two are one, but for a part whose every option is at its limit. Empty where none is chosen
/// past its limit; some option must take time.
pub(super) fn past_limits(
    probs: &[f64],
    lengths: &[f64],
    caps: &[f64],
    waking: f64,
    want: &[f64],
    shared: &[f64],
) -> Vec<(f64, f64)> {
    let per: f64 = probs.iter().zip(lengths).map(|(p, t)| p * t).sum();
    let alone = |k: usize| waking * probs[k] / per;
    let past = |k: usize| ((alone(k) - caps[k]) * lengths[k]).max(0.0);
    let all: f64 = (0..probs.len()).map(past).sum();
    if all <= 0.0 {
        return Vec::new();
    }
    let given: f64 = want.iter().zip(lengths).map(|(n, t)| n * t).sum();
    let nobodys = (waking - given).max(0.0);
    (0..probs.len())
        .map(|k| {
            let more = (shared[k] - alone(k).min(caps[k])) * lengths[k];
            (nobodys * past(k) / all, more)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    /// An hour chosen eight times in ten and had once, beside two others: what it is chosen for past
    /// its one time is counted as cut while nobody has it, and as nothing once the others do; what
    /// they have of it is told the same either way.
    #[test]
    fn time_past_a_limit_is_told_as_cut_until_it_is_shared_out() {
        let many = f64::INFINITY;
        let (probs, lengths, caps) = ([0.8, 0.1, 0.1], [60.0, 30.0, 90.0], [1.0, many, many]);
        let (held, shared) = ([1.0, 0.6, 0.6], [1.0, 2.5, 2.5]);
        let cut = past_limits(&probs, &lengths, &caps, 360.0, &held, &shared);
        let given = past_limits(&probs, &lengths, &caps, 360.0, &shared, &shared);
        for (told, nobodys) in [(&cut, 228.0), (&given, 0.0)] {
            assert!(close(told[0].0, nobodys), "{told:?}");
            assert!(close(told[1].0, 0.0) && close(told[2].0, 0.0));
            let more: Vec<f64> = told.iter().map(|t| t.1).collect();
            assert!(close(more[0], 0.0) && close(more[1], 57.0) && close(more[2], 171.0));
        }
        // With nothing but what is had once, the rest is nobody's either way.
        let alone = past_limits(&[1.0], &[60.0], &[1.0], 360.0, &[1.0], &[1.0]);
        assert_eq!(alone, vec![(300.0, 0.0)]);
        // And none past its limit, nothing is told.
        let want = [0.8, 2.4];
        assert!(
            past_limits(&[0.25, 0.75], &[60.0; 2], &[1.0, many], 192.0, &want, &want).is_empty()
        );
    }

    /// What rounding takes and gives adds up to what was wanted less what is lived, whichever way an
    /// option's fraction goes.
    #[test]
    fn what_rounding_takes_and_gives_adds_up() {
        let mut u = Unlived::default();
        // Dropped, rounded up, and lived as a shortened repetition with one granted and without.
        u.round(0, Some(7), (1.25, 60.0), 1, false);
        u.round(0, Some(7), (0.75, 40.0), 1, false);
        u.round(1, Some(7), (0.75, 40.0), 1, true);
        u.round(1, Some(7), (0.25, 40.0), 0, true);
        u.round(1, None, (0.25, 40.0), 0, false);
        let of = |part: usize, how: usize| u.lost[part][how][7];
        assert_eq!((of(0, DROPPED), of(0, ROUNDED_UP)), (15.0, -10.0));
        assert_eq!((of(1, ROUNDED_UP), of(1, TAKEN_BACK)), (-10.0, 10.0));
        let all = |part: usize| u.lost[part].as_flattened().iter().sum::<f64>();
        assert_eq!((all(0), all(1)), (15.0 - 10.0, 0.0));
    }

    /// Time left over is used up in the order it was left, and what remains is told by the task that
    /// left it and by whether preparing stood before it.
    #[test]
    fn time_left_over_is_told_by_its_task_and_by_the_preparing_before_it() {
        let (reap, thresh) = (3, 4);
        let mut u = Unlived::default();
        let mut freed = Freed::default();
        freed.leave(reap, 30.0);
        freed.prepared(true);
        freed.leave(reap, 20.0);
        freed.prepared(false);
        freed.prepared(true);
        freed.leave(thresh, 50.0);
        freed.reuse(40.0);
        u.leave_unused(1, &freed);
        assert_eq!(u.unused[1][reap], [0.0, 10.0, 0.0]);
        assert_eq!(u.unused[1][thresh], [0.0, 0.0, 50.0]);
        freed.reuse(1_000.0);
        let mut none = Unlived::default();
        none.leave_unused(1, &freed);
        assert_eq!(none, Unlived::default());
    }

    #[test]
    fn counts_are_added_up_and_told_since_an_earlier_count() {
        let mut u = Unlived::default();
        u.lose(2, Some(48), REUSED, -5.0);
        u.end(1, 3, 25.0);
        u.end(1, 3, 5.0);
        u.to_share[0] = 100.0;
        (u.open[0][1], u.worthless[0][1]) = (4, 3);
        assert_eq!((u.ended[1][3], u.freed[1][3]), (2, 30.0));
        let mut twice = u.clone();
        twice.add(&u);
        assert_eq!(twice.freed[1][3], 60.0);
        assert_eq!((twice.open[0][1], twice.worthless[0][1]), (8, 6));
        assert_eq!(twice.since(&u), u);
        assert_eq!(u.since(&u), Unlived::default());
    }
}
