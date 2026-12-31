//! Word of mouth (M4c slice AE, ADR-0016 §3): a gathering is heard of by contact, never
//! broadcast. Its sponsor, or whoever brought its case, knows first; each midnight a household's
//! members tell one another what they heard, and companions at the hearth tell each other, each
//! by a keyed chance; only those who heard may come (research 09-16 §1.3: attendance and timing
//! decide who hears). A household's sickness travels the same way while it is news (M6a slice
//! BA, ADR-0021 §6). What anyone has heard is their own record; nothing here reads another's
//! except to pass on what they could tell.

use super::*;
use crate::polity::{LawStatus, PolicyKind};
use crate::ties::Act;
use crate::word::{Blamed, Claim, ClaimKind, Grievance, Grieved, Wrong};

/// Purpose tag for a household member telling another at midnight.
pub const PURPOSE_WORD_HOME: u64 = 0x776f_7264_686f_6d65; // "wordhome"
/// Purpose tag for a companion at the hearth telling another.
pub const PURPOSE_WORD_HEARTH: u64 = 0x776f_7264_6865_6172; // "wordhear"

/// One telling: who hears it, the claim, who tells it, where their account began, and the draw it
/// was told by.
type Told = (PermanentId, u32, PermanentId, Option<PermanentId>, f64);

/// What a draw about word of claim `c` is keyed by: for a gathering or petition its settlement,
/// for a household's sickness the household, for a suspicion its holder and source; the day and
/// its kind; so that other claims made or let go never move it (ADR-0016 §6).
fn claim_key(c: &Claim) -> u64 {
    let whose = match c.kind {
        ClaimKind::Sickness
        | ClaimKind::Suspicion
        | ClaimKind::Fire
        | ClaimKind::Raid
        | ClaimKind::BandSeen
        | ClaimKind::Candidacy
        | ClaimKind::Defaulted
        | ClaimKind::Repaid
        | ClaimKind::GuarantorPaid
        | ClaimKind::GuarantorFailed
        | ClaimKind::Going => c.subject.map_or(0, PermanentId::get),
        _ => c.settlement.get(),
    };
    let event = c.event.map_or(0, |e| u64::from(e).rotate_left(8));
    let source = c.suspected.map_or(0, |(place, _)| {
        let (kind, id) = place.code();
        id.rotate_left(20) ^ u64::from(kind)
    });
    whose ^ source ^ event ^ (c.day as u64).rotate_left(40) ^ (u64::from(c.kind.code()) << 56)
}

/// Whether claim `c` is told as news on `day`, and how likely a companion at the hearth is to tell
/// it: a call still ahead, or a household's sickness or a suspicion still held (pruning lets
/// either go when it is no longer news).
pub(super) fn hearth_chance(c: &Claim, day: i64, wp: &crate::word::WordParams) -> Option<f64> {
    if call_ahead(c, day) {
        Some(wp.share_urgent)
    } else if c.kind == ClaimKind::Going {
        Some(wp.share_going)
    } else if matches!(
        c.kind,
        ClaimKind::Fire | ClaimKind::Raid | ClaimKind::BandSeen
    ) || c.kind.of_a_debt()
        || fresh_finding(c, day, wp)
    {
        Some(wp.share_routine)
    } else if c.kind.held_news() {
        Some(wp.share_sickness)
    } else {
        None
    }
}

/// Whether claim `c` is a finding still news on `day` (M7b slice BS): told for `news_days`, held
/// for longer.
fn fresh_finding(c: &Claim, day: i64, wp: &crate::word::WordParams) -> bool {
    c.kind == ClaimKind::Finding && c.day + i64::from(wp.news_days) >= day
}

/// Whether claim `c` is a call still ahead on `day`: a gathering, a petition or a refusal.
fn call_ahead(c: &Claim, day: i64) -> bool {
    matches!(
        c.kind,
        ClaimKind::Gathering
            | ClaimKind::Petition
            | ClaimKind::Refusal
            | ClaimKind::Revolt
            | ClaimKind::Election
            | ClaimKind::Candidacy
    ) && c.day >= day
}

impl Population {
    /// Runs the ordinary household-contact routine in a controlled test context.
    #[doc(hidden)]
    pub fn household_word_for_tests(&mut self, ctx: &Ctx) {
        self.word_day(ctx);
    }

    /// `a` and `b` keep company at the hearth and tell each other what they heard, in a
    /// controlled test context.
    #[doc(hidden)]
    pub fn share_word_for_tests(&mut self, ctx: &Ctx, a: PermanentId, b: PermanentId) {
        self.share_word(ctx, a, b);
    }

    /// Word that the debtor of claim `loan` in the credit book failed it on `day` (backlog D;
    /// research 08-07 §5.3): `elder` is the elder of the household that owed, the one others think
    /// the worse of. The creditor's people hold it at first hand, as they noted it; it concerns
    /// the debtor's settlement (or, for a workshop, the creditor's), where it is told as news.
    pub(super) fn default_word(&mut self, ctx: &Ctx, loan: u32, elder: PermanentId, day: i64) {
        self.debt_word(ctx, ClaimKind::Defaulted, loan, elder, day);
    }

    /// Word of claim `loan` in the credit book on `day`, of kind `kind` (a default, a repayment,
    /// a guarantor's payment or its failing to pay; backlog D): `elder` is the elder of the
    /// household whose word it was. The creditor's people hold it at first hand, as they saw it;
    /// it concerns `elder`'s settlement (else the creditor's), where it is told as news. A claim of
    /// the common store is held at first hand by the store's keeper of the day, who carries its
    /// loans (ADR-0027 §4) and sees what comes into it and what does not, and who learns of it as
    /// one who heard it would; a store with no keeper has nobody to see it, and it is not told.
    pub(super) fn debt_word(
        &mut self,
        ctx: &Ctx,
        kind: ClaimKind,
        loan: u32,
        elder: PermanentId,
        day: i64,
    ) {
        let Some(c) = self.order.credit.claims.iter().find(|c| c.id == loan) else {
            return;
        };
        let creditor = c.creditor;
        let store = self.polities.iter().find(|p| p.id == creditor);
        let Some(settlement) = self
            .person(elder)
            .and_then(|p| self.household(p.household))
            .and_then(|x| x.settlement)
            .or_else(|| self.household(creditor).and_then(|x| x.settlement))
            .or_else(|| store.map(|p| p.settlement))
        else {
            return;
        };
        let first: Vec<PermanentId> = match store {
            Some(p) => p
                .keeper()
                .map(|(k, _)| k)
                .filter(|&k| self.person(k).is_some())
                .into_iter()
                .collect(),
            None => self
                .household(creditor)
                .map(|x| x.members.clone())
                .unwrap_or_default(),
        };
        if first.is_empty() {
            return;
        }
        let of_store = store.is_some();
        let claim = self.word.make(Claim {
            fire: None,
            event: Some(loan),
            id: 0,
            kind,
            settlement,
            day,
            subject: Some(elder),
            grievance: None,
            suspected: None,
        });
        for p in first {
            if self.word.hear(p, claim, day, None, Some(p)) && of_store {
                self.learn_of_claim(ctx, p, claim);
            }
        }
    }

    /// Whether word claim `claim` names a claim of a polity's common store in the credit book.
    fn of_the_store(&self, claim: &Claim) -> bool {
        claim
            .event
            .and_then(|id| self.order.credit.claims.iter().find(|c| c.id == id))
            .is_some_and(|c| self.polities.iter().any(|p| p.id == c.creditor))
    }

    /// What hearing claim `claim` for the first time teaches `listener`: of a default, or a
    /// guarantor called on that could pay nothing, they think the worse of the elder of the
    /// household whose word failed; of a debt repaid, or a guarantor's promise kept, the better
    /// of the elder whose word was kept; unless that is their own household (nobody learns of their own household's word from hearsay, as of a taking). A
    /// debt to the common store teaches by acts of its own (backlog D).
    pub(super) fn learn_of_claim(&mut self, ctx: &Ctx, listener: PermanentId, claim: u32) {
        let Some((act, elder)) = self.word.claim(claim).and_then(|c| {
            let store = self.of_the_store(c);
            let act = match c.kind {
                ClaimKind::Defaulted if store => Act::DefaultedStore,
                ClaimKind::Repaid if store => Act::RepaidStore,
                ClaimKind::Defaulted | ClaimKind::GuarantorFailed => Act::DefaultedOthers,
                ClaimKind::Repaid | ClaimKind::GuarantorPaid => Act::RepaidOthers,
                _ => return None,
            };
            Some((act, c.subject?))
        }) else {
            return;
        };
        let own = |q: PermanentId| self.person(q).map(|p| p.household);
        if elder == listener || own(elder).is_some_and(|h| own(listener) == Some(h)) {
            return;
        }
        self.note_tie(ctx, listener, elder, act, 1.0, 0.0);
    }

    /// Word that a gathering meets at `settlement` on `meets` (about law `law`, if called on one):
    /// the claim, made if it is new, and each of `first` hears it on `today` at first hand.
    pub(super) fn call_word(
        &mut self,
        settlement: PermanentId,
        meets: i64,
        law: Option<PermanentId>,
        first: &[PermanentId],
        today: i64,
    ) {
        let claim = match self.word.gathering(settlement, meets) {
            Some(c) => c,
            None => self.word.make(Claim {
                fire: None,
                event: None,
                id: 0,
                kind: ClaimKind::Gathering,
                settlement,
                day: meets,
                subject: law,
                grievance: None,
                suspected: None,
            }),
        };
        for &p in first {
            self.word.hear(p, claim, today, None, Some(p));
        }
    }

    /// A save from before word of mouth (schema 34 and older): every adult had heard of a gathering
    /// called, so each gathering still to sit is heard of by every adult of its settlement, as of
    /// `now`.
    pub fn hear_of_gatherings_called(&mut self, now: SimTime, params: &PeopleParams) {
        let day = now.day_index();
        let called: Vec<(PermanentId, i64, Option<PermanentId>)> = self
            .polities
            .iter()
            .filter_map(|p| p.gathering.as_ref().map(|g| (p.settlement, g.day, g.law)))
            .collect();
        for (settlement, meets, law) in called {
            let adults: Vec<PermanentId> = self
                .members_of(settlement, now, params)
                .into_iter()
                .map(|m| m.0)
                .collect();
            self.call_word(settlement, meets, law, &adults, day);
        }
    }

    /// Word that a petition `petition` sits at `settlement` on `day`: the claim, made if it is
    /// new, and each of `first` hears it on `today` from `from`, who began it.
    pub(super) fn petition_word(
        &mut self,
        settlement: PermanentId,
        day: i64,
        petition: PermanentId,
        from: PermanentId,
        first: &[PermanentId],
        today: i64,
    ) {
        let claim = match self.word.petition(settlement, day) {
            Some(c) => c,
            None => self.word.make(Claim {
                fire: None,
                event: None,
                id: 0,
                kind: ClaimKind::Petition,
                settlement,
                day,
                subject: Some(petition),
                grievance: None,
                suspected: None,
            }),
        };
        for &p in first {
            let told = (p != from).then_some(from);
            self.word.hear(p, claim, today, told, Some(from));
        }
    }

    /// Word of episode `subject` of kind `kind` (a refusal or a revolt) at `settlement`, standing
    /// until `until`: the claim, made if it is new, and each of `first` hears it on `today` from
    /// `from`, who began it.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn episode_word(
        &mut self,
        kind: ClaimKind,
        settlement: PermanentId,
        until: i64,
        subject: PermanentId,
        from: PermanentId,
        first: &[PermanentId],
        today: i64,
    ) {
        let claim = match self.word.episode(kind, subject) {
            Some(c) => c,
            None => self.word.make(Claim {
                fire: None,
                event: None,
                id: 0,
                kind,
                settlement,
                day: until,
                subject: Some(subject),
                grievance: None,
                suspected: None,
            }),
        };
        for &p in first {
            let told = (p != from).then_some(from);
            self.word.hear(p, claim, today, told, Some(from));
        }
    }

    /// Whether `person` has heard of episode `subject` of kind `kind`.
    pub(crate) fn heard_of_episode(
        &self,
        person: PermanentId,
        kind: ClaimKind,
        subject: PermanentId,
    ) -> bool {
        self.word
            .episode(kind, subject)
            .is_some_and(|c| self.word.has_heard(person, c))
    }

    /// Whether `person` has heard that a petition sits at `settlement` on `day`.
    pub(crate) fn heard_of_petition(
        &self,
        person: PermanentId,
        settlement: PermanentId,
        day: i64,
    ) -> bool {
        self.word
            .petition(settlement, day)
            .is_some_and(|c| self.word.has_heard(person, c))
    }

    /// Whether `person` has heard that a gathering meets at `settlement` on `day`.
    pub(crate) fn heard_of_gathering(
        &self,
        person: PermanentId,
        settlement: PermanentId,
        day: i64,
    ) -> bool {
        self.word
            .gathering(settlement, day)
            .is_some_and(|c| self.word.has_heard(person, c))
    }

    /// Midnight (ADR-0016 §3): each member of a household tells each other member of a gathering
    /// ahead, or of a household's sickness or a suspicion, that they heard of, by the content's
    /// chance;
    /// then what is no longer news is let go, and so is what those who died or left held. Who
    /// tells is fixed at the start, so the order households are seen in changes nothing.
    pub(super) fn word_day(&mut self, ctx: &Ctx) {
        let wp = &ctx.params.word;
        let day = ctx.now.day_index();
        let index = &self.index;
        self.word.let_go_of_gone(|p| index.contains_key(&p));
        self.word.prune(
            day,
            i64::from(wp.news_days),
            i64::from(wp.sickness_days),
            i64::from(ctx.params.crime.remember_days),
        );
        self.word.prune_going(day, i64::from(wp.going_days));
        // Each with what it is keyed by: never the claim's number, which unrelated claims move
        // (ADR-0016 §6).
        let ahead: Vec<(u32, u64)> = self
            .word
            .claims
            .iter()
            .filter(|c| call_ahead(c, day) || c.kind.held_news() || fresh_finding(c, day, wp))
            .map(|c| (c.id, claim_key(c)))
            .collect();
        if ahead.is_empty() {
            return;
        }
        let mut homes: Vec<Vec<PermanentId>> = self
            .households
            .iter()
            .filter(|(_, x)| x.members.len() > 1)
            .map(|(_, x)| {
                let mut m = x.members.clone();
                m.sort_unstable();
                m
            })
            .collect();
        homes.sort_unstable();
        let mut told: Vec<Told> = Vec::new();
        for members in &homes {
            for &(claim, which) in &ahead {
                for &teller in members {
                    let heard = self.word.heard_by(teller);
                    let Ok(i) = heard.binary_search_by_key(&claim, |h| h.claim) else {
                        continue;
                    };
                    let origin = heard[i].origin;
                    for &listener in members {
                        if listener == teller || self.word.has_heard(listener, claim) {
                            continue;
                        }
                        let key = [
                            ctx.seed,
                            PURPOSE_WORD_HOME,
                            teller.get(),
                            listener.get(),
                            which,
                            day as u64,
                        ];
                        let draw = Rng64::from_key(&key).next_f64();
                        if draw < wp.share_home {
                            told.push((listener, claim, teller, origin, draw));
                        }
                    }
                }
            }
        }
        self.keep_in_mind(&mut told);
        for (listener, claim, teller, origin, _) in told {
            self.hear_told(ctx, listener, claim, day, teller, origin);
        }
    }

    /// Leaves out of `told` the candidacies its listeners have no room for
    /// ([`crate::word::CANDIDACIES_IN_MIND`]): those whose telling drew highest, so that which are
    /// taken in never goes by who stood first. With room for all, `told` is as it was.
    fn keep_in_mind(&self, told: &mut Vec<Told>) {
        let mut standing: BTreeMap<PermanentId, Vec<(u32, f64)>> = BTreeMap::new();
        for &(listener, claim, _, _, draw) in told.iter() {
            if self.word.of_candidacy(claim) {
                standing.entry(listener).or_default().push((claim, draw));
            }
        }
        let mut over: BTreeSet<(PermanentId, u32)> = BTreeSet::new();
        for (listener, mut of) in standing {
            // Told by two, it is taken in once, by the lower draw.
            of.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
            of.dedup_by_key(|x| x.0);
            let room = self.word.candidacies_room(listener);
            if of.len() > room {
                of.sort_unstable_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
                over.extend(of[room..].iter().map(|x| (listener, x.0)));
            }
        }
        if !over.is_empty() {
            told.retain(|t| !over.contains(&(t.0, t.1)));
        }
    }

    /// `listener` hears claim `claim` from `teller` on `day`; word of a raid on their own
    /// settlement sets their household weighing where to live at once (ADR-0023 §10), and word of
    /// a debt kept or failed is learnt from ([`Self::learn_of_claim`]).
    pub(super) fn hear_told(
        &mut self,
        ctx: &Ctx,
        listener: PermanentId,
        claim: u32,
        day: i64,
        teller: PermanentId,
        origin: Option<PermanentId>,
    ) {
        if !self.word.hear(listener, claim, day, Some(teller), origin) {
            return;
        }
        self.learn_of_claim(ctx, listener, claim);
        let raid = self
            .word
            .claim(claim)
            .filter(|c| c.kind == ClaimKind::Raid)
            .map(|c| c.settlement);
        if let Some(at) = raid
            && let Some(hh) = self.person(listener).map(|p| p.household)
            && self.household(hh).and_then(|x| x.settlement) == Some(at)
        {
            self.review_due.insert(hh);
        }
    }

    /// `a` and `b` keep company at the hearth: each tells the other of a gathering ahead, and of a
    /// household's sickness still news, that they heard of and the other has not, and of the
    /// grievances they hold keenly, each by the content's chance (ADR-0016 §3; ADR-0021 §6).
    /// Nobody tells of their own household's debt kept or failed: kin shield their own default,
    /// as a taking, and word of a debt kept is the creditor's to tell, not the debtor's own.
    pub(crate) fn share_word(&mut self, ctx: &Ctx, a: PermanentId, b: PermanentId) {
        let wp = &ctx.params.word;
        let day = ctx.now.day_index();
        let own = |q: PermanentId| self.person(q).map(|p| p.household);
        let mut told: Vec<Told> = Vec::new();
        for (teller, listener) in [(a, b), (b, a)] {
            for h in self.word.heard_by(teller) {
                let Some((which, chance)) = self
                    .word
                    .claim(h.claim)
                    .filter(|c| {
                        !c.kind.of_a_debt()
                            || c.subject
                                .and_then(own)
                                .is_none_or(|x| own(teller) != Some(x))
                    })
                    .and_then(|c| Some((claim_key(c), hearth_chance(c, day, wp)?)))
                else {
                    continue;
                };
                if self.word.has_heard(listener, h.claim) {
                    continue;
                }
                let key = [
                    ctx.seed,
                    PURPOSE_WORD_HEARTH,
                    teller.get(),
                    listener.get(),
                    which,
                    ctx.now.minutes() as u64,
                ];
                let draw = Rng64::from_key(&key).next_f64();
                if draw < chance {
                    told.push((listener, h.claim, teller, h.origin, draw));
                }
            }
        }
        self.keep_in_mind(&mut told);
        for (listener, claim, teller, origin, _) in told {
            self.hear_told(ctx, listener, claim, day, teller, origin);
        }
        // And of the grievances each holds keenly.
        self.tell_grievances(ctx, a, b);
        self.tell_grievances(ctx, b, a);
    }

    /// `holder` holds a grievance (ADR-0016 §2): `harm_days` of their household's food, of `issue`,
    /// against `blamed`, breaking the terms of law `law`, raised by `wrong`. One they already hold
    /// against the same party under the same law is raised again (a reminder; for a harm that goes
    /// on, at most once in `remind_days`); otherwise a new one is held, the least keenly felt giving
    /// way beyond the content's number.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn grieve(
        &mut self,
        ctx: &Ctx,
        holder: PermanentId,
        issue: Grieved,
        blamed: Blamed,
        law: PermanentId,
        harm_days: f64,
        wrong: Wrong,
    ) {
        let wp = &ctx.params.word;
        let day = ctx.now.day_index();
        let felt = (harm_days / wp.full_harm_days.max(1e-6)).clamp(0.0, 1.0);
        let half = wp.half_life(issue);
        if let Some(g) =
            self.word.grievances.iter_mut().find(|g| {
                g.holder == holder && g.issue == issue && g.blamed == blamed && g.law == law
            })
        {
            if wrong == Wrong::StoreEmpty && day - g.raised < i64::from(wp.remind_days) {
                return;
            }
            let now = g.activation_on(day, half);
            g.activation = (now + felt).min(1.0) as f32;
            g.raised = day;
            g.harm_days += harm_days as f32;
            g.unresolved_days += harm_days as f32;
            g.wrong = wrong;
            return;
        }
        let at = self.word.grievances.partition_point(|g| g.holder <= holder);
        self.word.grievances.insert(
            at,
            Grievance {
                holder,
                issue,
                blamed,
                law,
                harm_days: harm_days as f32,
                unresolved_days: harm_days as f32,
                activation: felt as f32,
                raised: day,
                made: day,
                wrong,
            },
        );
        // Beyond the content's number, the least keenly felt gives way.
        let held: Vec<usize> = (0..self.word.grievances.len())
            .filter(|&i| self.word.grievances[i].holder == holder)
            .collect();
        if held.len() > wp.max_grievances as usize {
            let felt_now = |i: usize| {
                let g = &self.word.grievances[i];
                g.activation_on(day, wp.half_life(g.issue))
            };
            if let Some(&least) = held
                .iter()
                .min_by(|&&a, &&b| felt_now(a).total_cmp(&felt_now(b)).then(a.cmp(&b)))
            {
                self.word.grievances.remove(least);
            }
        }
    }

    /// The members of household `household` old enough to sit at a gathering.
    pub(super) fn grown_of(
        &self,
        household: PermanentId,
        now: SimTime,
        params: &PeopleParams,
    ) -> Vec<PermanentId> {
        self.household(household).map_or_else(Vec::new, |x| {
            x.members
                .iter()
                .copied()
                .filter(|&m| {
                    self.person(m)
                        .is_some_and(|p| p.age_years(now) >= params.family.independent_age)
                })
                .collect()
        })
    }

    /// A household's food need a day, kcal.
    pub(super) fn day_need(&self, household: PermanentId, params: &PeopleParams) -> f64 {
        self.household(household)
            .map_or(1, |x| x.members.len().max(1)) as f64
            * params.household.daily_kcal_per_person
    }

    /// Midnight (ADR-0016 §2): a household short of food that knows of a common store and finds it
    /// empty holds it against the store's keeper, or with none (or for the keeper themselves)
    /// against the gathering, under the store's law (its terms promise relief to those short).
    pub(super) fn grieve_empty_stores(&mut self, ctx: &Ctx) {
        let (now, params, goods) = (ctx.now, ctx.params, &ctx.catalog.goods);
        let short = params.household.short_food_days;
        for pi in 0..self.polities.len() {
            let polity = &self.polities[pi];
            let Some(store) = polity
                .laws
                .iter()
                .find(|l| l.status == LawStatus::InForce && l.kind == PolicyKind::CommonStore)
            else {
                continue;
            };
            if stock_kcal(&polity.stores, goods) > 1.0 {
                continue;
            }
            let (store_law, relief_days) = (store.id, f64::from(store.relief_days));
            let body = Blamed::Body(polity.id);
            let (blamed, keeper) = polity
                .laws
                .iter()
                .find(|l| {
                    l.status == LawStatus::InForce
                        && l.kind == PolicyKind::KeepStore
                        && l.holder.is_some()
                })
                .map_or((body, None), |l| (Blamed::Office(l.id), l.holder));
            let mut homes: Vec<(PermanentId, f64)> = self
                .households
                .iter()
                .filter(|(_, x)| polity.holds(x.settlement) && !x.members.is_empty())
                .map(|(_, x)| {
                    let need = x.members.len() as f64 * params.household.daily_kcal_per_person;
                    let stores = stores_now(x, now, params, goods);
                    // Its beasts are food beside it, as the store's keeper reckons too (B20d).
                    let food = self.food_with_herd(ctx, x, &stores, stock_kcal(&stores, goods));
                    (x.id, food / need)
                })
                .filter(|&(_, days)| days < short)
                .collect();
            homes.sort_unstable_by_key(|h| h.0);
            for (hh, days) in homes {
                let harm = relief_days
                    .min(params.household.food_target_days - days)
                    .max(0.0);
                if harm <= 0.0 {
                    continue;
                }
                for m in self.grown_of(hh, now, params) {
                    if self.polities[pi]
                        .laws
                        .iter()
                        .any(|l| l.id == store_law && l.knows(m))
                    {
                        // The keeper does not blame their own keeping (M4c slice AH).
                        let blamed = if keeper == Some(m) { body } else { blamed };
                        self.grieve(
                            ctx,
                            m,
                            Grieved::Subsistence,
                            blamed,
                            store_law,
                            harm,
                            Wrong::StoreEmpty,
                        );
                    }
                }
            }
        }
    }

    /// Relief of `days` of food came to household `household` from the store of law `store_law`:
    /// its members' grievances over that store, its emptiness or its levy, are redressed by as
    /// much (the store kept its promise to relieve them), and settled when nothing is left
    /// unresolved.
    pub(super) fn redress_store(
        &mut self,
        household: PermanentId,
        store_law: PermanentId,
        days: f64,
    ) {
        let members = self
            .household(household)
            .map(|x| x.members.clone())
            .unwrap_or_default();
        for g in &mut self.word.grievances {
            if matches!(g.issue, Grieved::Subsistence | Grieved::Extraction)
                && g.law == store_law
                && members.contains(&g.holder)
            {
                g.unresolved_days = (f64::from(g.unresolved_days) - days).max(0.0) as f32;
            }
        }
        self.word
            .grievances
            .retain(|g| !(g.law == store_law && g.unresolved_days <= 0.0));
    }

    /// A gathering of polity `pi` decided case `c` (ADR-0016 §2): one that found against a member
    /// of a household is held against the gathering by its grown members who know the law and do
    /// not believe they took, for what it imposed; one that did not find, or was not heard, by the
    /// grown members of the household taken from who know the law and believe the accused took,
    /// for what they lost.
    pub(super) fn grieve_case(
        &mut self,
        ctx: &Ctx,
        pi: usize,
        c: &crate::crime::Case,
        stage: crate::crime::CaseStage,
        imposed_kcal: f64,
        exiled: bool,
    ) {
        use crate::crime::CaseStage;
        let (now, params) = (ctx.now, ctx.params);
        // A forum's finding blames the forum (M7b slice BU, ADR-0025 §5).
        let body = c
            .forum
            .map_or(Blamed::Body(self.polities[pi].id), Blamed::Forum);
        let knows = |pop: &Population, p: PermanentId| {
            pop.polities[pi]
                .laws
                .iter()
                .any(|l| l.id == c.law && l.knows(p))
        };
        let believes = |pop: &Population, p: PermanentId| {
            pop.order
                .belief(p, c.incident)
                .is_some_and(|b| b.taker == Some(c.accused))
        };
        let (household, issue, wrong) = match stage {
            CaseStage::Found => (c.accused_household, Grieved::Treatment, Wrong::FoundAgainst),
            CaseStage::NotFound => (c.accuser, Grieved::Collective, Wrong::NotFound),
            CaseStage::Unheard => (c.accuser, Grieved::Collective, Wrong::Unheard),
            _ => return,
        };
        let need = self.day_need(household, params);
        let harm = if stage == CaseStage::Found {
            imposed_kcal / need + if exiled { params.crime.exile_days } else { 0.0 }
        } else {
            f64::from(c.kcal) / need
        };
        if harm <= 0.0 {
            return;
        }
        for m in self.grown_of(household, now, params) {
            if m == c.accused || !knows(self, m) {
                continue;
            }
            let wronged = if stage == CaseStage::Found {
                !believes(self, m)
            } else {
                believes(self, m)
            };
            if wronged {
                self.grieve(ctx, m, issue, body, c.law, harm, wrong);
            }
        }
    }

    /// A levy under law `law` of polity `pi`, taken in a lean year, took food that household
    /// `household` needs: `short_kcal` of what it paid leaves it below a year of its members' food
    /// (ADR-0016 §2; research 04-10 §1.1: a levy breaks the store's protective promise when it
    /// takes from those it should relieve in a hungry year, as a burden alone does not). Its grown
    /// members who know the law hold it against the gathering.
    pub(super) fn grieve_levy(
        &mut self,
        ctx: &Ctx,
        pi: usize,
        law: PermanentId,
        household: PermanentId,
        short_kcal: f64,
    ) {
        let (now, params) = (ctx.now, ctx.params);
        let harm = short_kcal / self.day_need(household, params);
        if harm <= 0.0 {
            return;
        }
        let body = Blamed::Body(self.polities[pi].id);
        for m in self.grown_of(household, now, params) {
            if self.polities[pi]
                .laws
                .iter()
                .any(|l| l.id == law && l.knows(m))
            {
                self.grieve(
                    ctx,
                    m,
                    Grieved::Extraction,
                    body,
                    law,
                    harm,
                    Wrong::LeanLevy,
                );
            }
        }
    }

    /// A plan, law `law` of polity `pi`, took a field of household `household` without its
    /// consent, `harm` days of its food a year lost (M8c slice CU, fifth part; ADR-0030 §4: the
    /// holder blames the gathering): its grown members hold it against the gathering, whether or
    /// not they had heard of the law.
    pub(super) fn grieve_ground_taken(
        &mut self,
        ctx: &Ctx,
        pi: usize,
        law: PermanentId,
        household: PermanentId,
        harm: f64,
    ) {
        if harm <= 0.0 {
            return;
        }
        let (now, params) = (ctx.now, ctx.params);
        let body = Blamed::Body(self.polities[pi].id);
        for m in self.grown_of(household, now, params) {
            self.grieve(
                ctx,
                m,
                Grieved::Extraction,
                body,
                law,
                harm,
                Wrong::GroundTaken,
            );
        }
    }

    /// A finding under plan `law` of polity `pi` had a building of household `household` taken
    /// down, `harm` days of its work lost (M8c slice CV, second part): its grown members hold it
    /// against the gathering.
    pub(super) fn grieve_taken_down(
        &mut self,
        ctx: &Ctx,
        pi: usize,
        law: PermanentId,
        household: PermanentId,
        harm: f64,
    ) {
        if harm <= 0.0 {
            return;
        }
        let (now, params) = (ctx.now, ctx.params);
        let body = Blamed::Body(self.polities[pi].id);
        for m in self.grown_of(household, now, params) {
            self.grieve(
                ctx,
                m,
                Grieved::Extraction,
                body,
                law,
                harm,
                Wrong::TakenDown,
            );
        }
    }

    /// Household `debtor` refused what a finding under law `law` imposed for household
    /// `beneficiary`, `left_kcal` of it unpaid (ADR-0016 §2): the beneficiary's grown members who
    /// know the law hold it against the debtor's household. One that could not pay is not blamed.
    pub(super) fn grieve_refusal(
        &mut self,
        ctx: &Ctx,
        law: PermanentId,
        debtor: PermanentId,
        beneficiary: PermanentId,
        left_kcal: f64,
    ) {
        let (now, params) = (ctx.now, ctx.params);
        let harm = left_kcal / self.day_need(beneficiary, params);
        if harm <= 0.0 {
            return;
        }
        for m in self.grown_of(beneficiary, now, params) {
            let knows = self
                .polities
                .iter()
                .flat_map(|p| &p.laws)
                .any(|l| l.id == law && l.knows(m));
            if knows {
                self.grieve(
                    ctx,
                    m,
                    Grieved::Collective,
                    Blamed::Household(debtor),
                    law,
                    harm,
                    Wrong::Unpaid,
                );
            }
        }
    }

    /// `teller` tells `listener` at the hearth of a grievance they hold keenly enough, by the
    /// content's chance (ADR-0016 §3): the claim that they hold it, made if it is new, is heard,
    /// and a listener who holds one against the same party over the same issue is reminded of it.
    fn tell_grievances(&mut self, ctx: &Ctx, teller: PermanentId, listener: PermanentId) {
        let wp = &ctx.params.word;
        let day = ctx.now.day_index();
        let Some(settlement) = self
            .person(teller)
            .and_then(|p| self.household(p.household))
            .and_then(|x| x.settlement)
        else {
            return;
        };
        let keen: Vec<(Blamed, Grieved, Wrong)> = self
            .word
            .grievances_of(teller)
            .filter(|g| g.activation_on(day, wp.half_life(g.issue)) >= wp.tell_floor)
            .map(|g| (g.blamed, g.issue, g.wrong))
            .collect();
        for (blamed, issue, wrong) in keen {
            let key = [
                ctx.seed,
                PURPOSE_WORD_HEARTH,
                teller.get(),
                listener.get(),
                u64::from(blamed.to_raw().0) << 8 | u64::from(issue.code()),
                blamed.to_raw().1,
                ctx.now.minutes() as u64,
            ];
            if Rng64::from_key(&key).next_f64() >= wp.share_routine {
                continue;
            }
            let claim = self
                .word
                .claims
                .iter()
                .find(|c| {
                    c.kind == ClaimKind::Grievance
                        && c.subject == Some(teller)
                        && c.grievance == Some((blamed, issue))
                })
                .map(|c| c.id);
            let claim = claim.unwrap_or_else(|| {
                self.word.make(Claim {
                    fire: None,
                    event: None,
                    id: 0,
                    kind: ClaimKind::Grievance,
                    settlement,
                    day,
                    subject: Some(teller),
                    grievance: Some((blamed, issue)),
                    suspected: None,
                })
            });
            self.word.hear(teller, claim, day, None, Some(teller));
            let new = self
                .word
                .hear(listener, claim, day, Some(teller), Some(teller));
            // Told of outsiders working a place the teller's polity claims (M5c slice AT).
            if new && wrong == Wrong::Trespass {
                self.heard_of_trespass(ctx, listener, blamed);
            }
            // Hearing one's own grievance told reminds one of it.
            if let Some(g) = self
                .word
                .grievances
                .iter_mut()
                .find(|g| g.holder == listener && g.blamed == blamed && g.issue == issue)
            {
                let now = g.activation_on(day, wp.half_life(issue));
                g.activation = (now + wp.reminder).min(1.0) as f32;
                g.raised = day;
            }
        }
    }
}
