//! Writing ties (ADR-0014 §2): the acts people see each other do, recorded where they happen.
//! Standing is worked out here from the ties once a month.

use super::*;
use crate::ties::Act;

/// Purpose tag for the draw of a session's company at the hearth.
pub const PURPOSE_HEARTH: u64 = 0x6865_6172_7468_3031; // "hearth01"
/// And at the hearth of another place, reached in a day lived by household.
pub const PURPOSE_ABROAD: u64 = 0x6865_6172_6162_7264; // "hearabrd"

impl Population {
    /// The member who stands for household `household` in what passes between households (a
    /// gift, wages, rent, a trade): its eldest of an age to keep a household, or else its
    /// eldest.
    pub(crate) fn elder_of(
        &self,
        household: PermanentId,
        now: SimTime,
        params: &PeopleParams,
    ) -> Option<PermanentId> {
        let x = self.household(household)?;
        let grown = x.members.iter().copied().find(|&m| {
            self.person(m)
                .is_some_and(|p| p.age_years(now) >= params.family.independent_age)
        });
        grown.or_else(|| {
            x.members
                .iter()
                .copied()
                .find(|&m| self.person(m).is_some())
        })
    }

    /// Records `units` of `act` by `to`, seen by `holder` now, with `help_h` hours of help
    /// received (negative: given).
    pub(crate) fn note_tie(
        &mut self,
        ctx: &Ctx,
        holder: PermanentId,
        to: PermanentId,
        act: Act,
        units: f64,
        help_h: f64,
    ) {
        self.ties.record(
            holder,
            to,
            act,
            units,
            help_h,
            ctx.now.day_index(),
            &ctx.params.ties,
        );
    }

    /// [`Population::note_tie`]: for tests.
    #[doc(hidden)]
    pub fn note_tie_for_tests(
        &mut self,
        ctx: &Ctx,
        holder: PermanentId,
        to: PermanentId,
        act: Act,
        units: f64,
    ) {
        self.note_tie(ctx, holder, to, act, units, 0.0);
    }

    /// Records an act between households `a` and `b`: `who` (or else the member who stands for
    /// `a`, [`Population::elder_of`]) sees `b`'s elder do `seen_by_a`, and `b`'s elder sees them
    /// do `seen_by_b`; `help_h` hours of help pass from `b` to `a` (negative: from `a` to `b`).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn note_between(
        &mut self,
        ctx: &Ctx,
        who: Option<PermanentId>,
        a: PermanentId,
        b: PermanentId,
        seen_by_a: Act,
        seen_by_b: Act,
        help_h: f64,
    ) {
        let (now, params) = (ctx.now, ctx.params);
        let Some(mine) = who.or_else(|| self.elder_of(a, now, params)) else {
            return;
        };
        let Some(theirs) = self.elder_of(b, now, params) else {
            return;
        };
        self.note_tie(ctx, mine, theirs, seen_by_a, 1.0, help_h);
        self.note_tie(ctx, theirs, mine, seen_by_b, 1.0, -help_h);
    }

    /// Those keeping company at `hearth` now other than `me`, in id order. Each settlement's
    /// hearth is its own (the target names it), and company there is whoever is present
    /// (ADR-0018 §2). Only those who set to it since the last look, or were there then, are
    /// looked at: nobody comes to be there without setting to it (M5a slice AL).
    pub(crate) fn hearth_company(
        &mut self,
        ctx: &Ctx,
        me: PermanentId,
        hearth: Target,
    ) -> Vec<PermanentId> {
        let Target::Hearth(s) = hearth else {
            return Vec::new();
        };
        let present = |q: &Person| {
            q.trip.is_none()
                && matches!(
                    q.act.steps.get(q.act.step as usize),
                    Some(Step::Work { .. })
                )
                && ctx
                    .catalog
                    .activities
                    .get(q.act.def as usize)
                    .is_some_and(|a| is_company(a.behavior))
        };
        let at = self.at_hearth.get_or_insert_with(|| {
            let mut at: FastMap<PermanentId, AtHearth> = FastMap::default();
            for (h, q) in self.people.iter() {
                if let Target::Hearth(t) = q.act.target
                    && present(q)
                {
                    at.entry(t).or_default().push((q.id, h));
                }
            }
            for there in at.values_mut() {
                there.sort_unstable_by_key(|&(q, _)| q);
            }
            at
        });
        // A hearth the list has no entry for has nobody present, but is still met below: whether
        // it has an entry is the list's history (a world loaded has none for a hearth nobody has
        // come to since), never saved state (ADR-0011 §1; plan §8 36, thirty-third).
        let mut out: Vec<PermanentId> = match at.get_mut(&s) {
            Some(there) => {
                let people = &self.people;
                there.retain(|&(_, h)| {
                    people
                        .get(h)
                        .is_some_and(|q| q.act.target == hearth && present(q))
                });
                there.iter().map(|&(q, _)| q).filter(|&q| q != me).collect()
            }
            None => Vec::new(),
        };
        // At a household-resolved settlement's hearth its people are met as they stand parked
        // (ADR-0032 §4), but for those away on a journey today (slice B12).
        if self.resolved_settlement(s) {
            let there = self.parked_residents(s).into_iter();
            out.extend(there.filter(|&q| q != me && !self.away_today(q)));
            out.sort_unstable();
            out.dedup();
        }
        out
    }

    /// [`Self::hearth_company`] at the hearth of `settlement`: for tests.
    #[doc(hidden)]
    pub fn hearth_company_for_tests(
        &mut self,
        ctx: &Ctx,
        me: PermanentId,
        settlement: PermanentId,
    ) -> Vec<PermanentId> {
        self.hearth_company(ctx, me, Target::Hearth(settlement))
    }

    /// `me` keeps company at the hearth for `minutes` with `present` there: a few of them, drawn
    /// with known faces the likelier, become ties or warmer ones, each for a session's hours
    /// (ADR-0014 §2). Nobody's own household is company at the hearth: they keep company at
    /// home. A block of `sessions` sessions (Accelerated mode's, ADR-0011 §4) draws for each.
    pub(crate) fn keep_company(
        &mut self,
        ctx: &Ctx,
        me: PermanentId,
        present: &[PermanentId],
        minutes: u32,
        sessions: u32,
    ) {
        self.keep_company_at(ctx, me, present, minutes, sessions, None);
    }

    /// [`Self::keep_company`], at the hearth of `abroad` where it is given: a day lived by
    /// household is all of one minute, so whoever sat at their own hearth and at another's in it
    /// would draw both by one key.
    pub(super) fn keep_company_at(
        &mut self,
        ctx: &Ctx,
        me: PermanentId,
        present: &[PermanentId],
        minutes: u32,
        sessions: u32,
        abroad: Option<PermanentId>,
    ) {
        let tp = &ctx.params.ties;
        let Some(household) = self.person(me).map(|p| p.household) else {
            return;
        };
        let day = ctx.now.day_index();
        // Those present are in id order. Who is company is everyone there but the household's
        // own; who of them is known comes from `me`'s ties, and who is new is the rest, kept as
        // the places it leaves out (M8a slice CI): a crowd costs its few draws, not its size.
        debug_assert!(present.windows(2).all(|w| w[0] < w[1]));
        let mut out: Vec<usize> = self
            .household(household)
            .map(|x| {
                x.members
                    .iter()
                    .filter_map(|m| present.binary_search(m).ok())
                    .collect()
            })
            .unwrap_or_default();
        out.sort_unstable();
        let others = present.len() - out.len();
        let sessions = sessions.max(1);
        let want = (tp.companions * sessions as usize).min(others);
        if want == 0 || minutes == 0 {
            return;
        }
        // Each companion is someone new with the content's share, if anyone new is there, and
        // otherwise someone known, the better known the likelier (research 04-04 §1.5: people
        // keep up the ties that matter to them). The draw is keyed by person and minute, so it
        // touches no other draw.
        let minute = ctx.now.minutes() as u64;
        let mut rng = match abroad {
            None => Rng64::from_key(&[ctx.seed, PURPOSE_HEARTH, me.get(), minute]),
            Some(s) => Rng64::from_key(&[ctx.seed, PURPOSE_ABROAD, me.get(), minute, s.get()]),
        };
        let mut known: Vec<(f64, PermanentId)> = Vec::new();
        let mut skip = out.clone();
        for t in self.ties.of(me) {
            let Ok(i) = present.binary_search(&t.to) else {
                continue;
            };
            if out.binary_search(&i).is_ok() {
                continue;
            }
            let k = t.known_at(day, tp);
            if k > 0.0 {
                known.push((k, t.to));
                skip.push(i);
            }
        }
        skip.sort_unstable();
        let mut new = NewAtHearth {
            present,
            skip: &skip,
            len: others - known.len(),
            moved: Vec::new(),
        };
        #[cfg(debug_assertions)]
        {
            let others: Vec<PermanentId> = present
                .iter()
                .copied()
                .filter(|&q| self.person(q).is_some_and(|p| p.household != household))
                .collect();
            let (mut k, mut n) = (Vec::new(), Vec::new());
            for &q in &others {
                match self.ties.known(me, q, day, tp) {
                    x if x > 0.0 => k.push((x, q)),
                    _ => n.push(q),
                }
            }
            assert_eq!(k, known, "those {me} knows at the hearth are out of step");
            assert_eq!(
                (0..new.len).map(|i| new.get(i)).collect::<Vec<_>>(),
                n,
                "those new to {me} at the hearth are out of step"
            );
        }
        let hours = f64::from(minutes) / 60.0 / f64::from(sessions);
        let home_of = |p: &Population, q: PermanentId| {
            p.person(q)
                .and_then(|x| p.household(x.household))
                .and_then(|x| x.settlement)
        };
        let my_home = home_of(self, me);
        // While a disease passing by company runs, who met whom is kept for midnight (M10c
        // slice ED).
        let exposing = self.company_running(ctx);
        for _ in 0..want {
            let pick_new = new.len > 0 && (known.is_empty() || rng.next_f64() < tp.new_share);
            let q = if pick_new {
                new.swap_remove((rng.next_u64() % new.len as u64) as usize)
            } else {
                let total: f64 = known.iter().map(|k| k.0).sum();
                let mut at = rng.next_f64() * total;
                let mut k = known.len() - 1;
                for (i, (w, _)) in known.iter().enumerate() {
                    if at < *w {
                        k = i;
                        break;
                    }
                    at -= w;
                }
                known.remove(k).1
            };
            self.note_tie(ctx, me, q, Act::Hearth, hours, 0.0);
            if exposing {
                self.met.push((me, q, hours as f32));
            }
            // Word of the laws in force goes round at the hearth among those they bind
            // (ADR-0013 §3, stage 4); with someone from elsewhere, it is talk of another
            // settlement's laws, which nothing here carries yet (M5c).
            let neighbours = my_home.is_some() && home_of(self, q) == my_home;
            if neighbours {
                self.share_laws(me, q, day);
            }
            // So does word of who took from whom (ADR-0015 §1).
            self.share_takings(ctx, me, q);
            // And of gatherings called (M4c slice AE, ADR-0016 §3).
            self.share_word(ctx, me, q);
            // And where they stand on the questions of the day (M4c slice AG, ADR-0016 §4).
            self.share_opinion(ctx, me, q);
            // And whether their household paid its last levy (M4c slice AG, ADR-0016 §4): what
            // households of their own settlement do.
            if neighbours {
                self.share_norms(ctx, me, q);
            }
            // And of the ideologies they hold (M4c slice AG, ADR-0016 §4).
            self.share_ideologies(ctx, me, q);
            // And of the other settlements they know (M5a slice AM, ADR-0018 §4).
            self.share_places(ctx, me, q);
            // And of crafts the other has never heard of (slice B19).
            self.share_crafts(ctx, me, q);
            // And of what is offered elsewhere (M5b slice AP, ADR-0019 §1).
            self.share_reports(ctx, me, q);
            // And of the places a polity's law claims (M5c slice AU, ADR-0020 §2).
            self.share_claims(ctx, me, q);
            // And of what a gathering decided on an agreement between their polities (M5c slice
            // AU, ADR-0020 §6).
            self.share_agreement_word(ctx, me, q);
        }
    }

    /// Works out every settlement's standing as of `now` from its adults' ties (ADR-0014 §3),
    /// the notables before keeping their place within the keep factor (§4).
    pub fn derive_standing(&mut self, now: SimTime, params: &PeopleParams) {
        let adults: Vec<(PermanentId, PermanentId)> = self
            .people
            .iter()
            .filter(|(_, p)| p.age_years(now) >= params.family.independent_age)
            .filter_map(|(_, p)| Some((self.household(p.household)?.settlement?, p.id)))
            .collect();
        self.standing = crate::standing::derive(
            &self.ties,
            &adults,
            now.day_index(),
            &params.ties,
            &params.standing,
            &self.standing,
        );
    }

    /// Lets go of every tie to someone no longer here (dead or gone), and of the ties those
    /// people held.
    pub(crate) fn prune_ties(&mut self) {
        let here: civ_core::FastSet<PermanentId> = self.people.iter().map(|(_, p)| p.id).collect();
        for holder in self.ties.holders() {
            if !here.contains(&holder) {
                self.ties.forget_holder(holder);
            }
        }
        self.ties.prune(|to| here.contains(&to));
        // And of failed searches for a partner by those no longer here (M5a slice AM).
        self.unmatched.retain(|id, _| here.contains(id));
        // And of the buildings they saw elsewhere (M5b slice AR).
        self.seen_away.retain(|id, _| here.contains(id));
    }
}

/// Those at a hearth new to someone keeping company there, as the list a scan would make of
/// them (everyone present but `skip`, in order) and `Vec::swap_remove` would leave: only the
/// places a draw has filled from the end are kept.
struct NewAtHearth<'a> {
    present: &'a [PermanentId],
    /// Places in `present` left out (their household's own, and those known), in order.
    skip: &'a [usize],
    len: usize,
    /// Places refilled by a removal, with whom they now hold.
    moved: Vec<(usize, PermanentId)>,
}

impl NewAtHearth<'_> {
    /// The one at place `i` of the list.
    fn get(&self, i: usize) -> PermanentId {
        if let Some(&(_, q)) = self.moved.iter().find(|m| m.0 == i) {
            return q;
        }
        // The `i`th of `present` not skipped.
        let mut at = i;
        for &k in self.skip {
            if k <= at {
                at += 1;
            } else {
                break;
            }
        }
        self.present[at]
    }

    /// Takes the one at place `i` out, the last moving into its place.
    fn swap_remove(&mut self, i: usize) -> PermanentId {
        let q = self.get(i);
        let last = self.len - 1;
        if i != last {
            let filler = self.get(last);
            match self.moved.iter_mut().find(|m| m.0 == i) {
                Some(m) => m.1 = filler,
                None => self.moved.push((i, filler)),
            }
        }
        self.moved.retain(|m| m.0 != last);
        self.len = last;
        q
    }
}
