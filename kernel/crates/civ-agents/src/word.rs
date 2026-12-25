//! Word of mouth and grievances (M4c slice AE, ADR-0016 §2–§3).
//!
//! **Claims** are shared, written once and never changed: that a gathering is called for a day,
//! that someone holds a grievance against a party, that a household had sickness from a day, or
//! that someone holds a source of water sickens, with the counts they hold it by (M6a slice BA,
//! ADR-0021 §6). **Suspicions** are per person: a tally of their own records, kept while it holds. **Hearing records** are per person: when they
//! first and last heard a claim, from whom, and the one it began with. A claim travels only by
//! contact (the household at midnight, companions at the hearth); absence of a record is not
//! having heard. **Grievances** are per person: a harm, the party blamed, the law whose terms it
//! broke, what is still unresolved, and an activation that fades and is raised only by reminders.
//! Nothing here reads a world total or another person's record.

use civ_core::PermanentId;

use crate::uses::Place;

/// What a claim says. Codes are part of saves: append only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClaimKind {
    /// A gathering is called at the settlement's hearth for a day.
    Gathering = 0,
    /// Someone holds a grievance against a party.
    Grievance = 1,
    /// A faction petitions the gathering at the settlement's hearth on a day (M4c slice AH).
    Petition = 2,
    /// A faction keeps back a levy until a day (M4c slice AH, step three).
    Refusal = 3,
    /// A faction calls on everyone to stand with its body in place of the gathering's, until a
    /// day (M4c slice AI).
    Revolt = 4,
    /// Someone of a household lay sick from a day (M6a slice BA, ADR-0021 §6): seen by its
    /// members, known to its kin at a death, told as any claim.
    Sickness = 5,
    /// Someone holds that a source of water sickens, by the counts of their own tally (M6a slice
    /// BA, step two, ADR-0021 §6).
    Suspicion = 6,
    /// A building was found burning, with no cause asserted.
    Fire = 7,
    /// People of another settlement came in a band to a household (M6c slice BJ, ADR-0023 §8):
    /// who, what was taken, who was struck, as the encounter's record has it.
    Raid = 8,
    /// A band was seen walking (ADR-0023 §8): where, how many, which way.
    BandSeen = 9,
    /// A council's election polls (or draws its lot) at the settlement's hearth on a day (M7a
    /// slice BO, ADR-0024 §3): told as a gathering called is.
    Election = 10,
    /// Someone stands in a council's election that polls at the settlement's hearth on a day, and
    /// says where they stand (M7a slice BP, ADR-0024 §4): `subject` is who stands.
    Candidacy = 11,
    /// A case was found or not found at the settlement on a day (M7b slice BS, ADR-0025 §2): its
    /// `event` is the case. Those who heard it hold it at first hand; others hear it as news; it
    /// is remembered as long as takings are.
    Finding = 12,
    /// A household did not repay, or refused to repay, a loan another household made it, or a
    /// workshop did not pay the wages it owed, on a day (backlog D; research 08-07 §5.3: word of
    /// repayment spreads by meeting, never everywhere at once): `subject` is the elder of the
    /// household that owed, `event` the claim in the credit book. Its creditor's people hold it at
    /// first hand, and it is told as news for `news_days`, never by the debtor's own household. A
    /// loan the common store made is held at first hand by the store's keeper (backlog D).
    Defaulted = 13,
    /// A household repaid in full a loan another household made it, or a workshop paid the wages
    /// it owed when they fell due, on a day (backlog D; research 08-07 §5.3): `subject` is the
    /// elder of the household that owed, `event` the claim in the credit book. Told as a default
    /// is: its creditor's people hold it at first hand, and it is news for `news_days`, never told
    /// by the debtor's own household. A loan the common store made is told so too, held at first
    /// hand by the store's keeper (backlog D).
    Repaid = 14,
    /// A household that stood guarantor for a loan another household failed paid the lender what
    /// it could when called on, on a day (backlog D): `subject` is the elder of the guarantor's
    /// household, `event` the loan it stood for in the credit book. Told as a repayment is.
    GuarantorPaid = 15,
    /// A household that stood guarantor for a loan another household failed could pay the lender
    /// nothing when called on, on a day (backlog D, the tenth item's "Not yet"): `subject` is the
    /// elder of the guarantor's household, `event` the loan it stood for in the credit book. Told
    /// as a default is: the guarantor's word failed as the debtor's did. A guarantor that paid
    /// anything, in full or in part, is told by [`ClaimKind::GuarantorPaid`] instead.
    GuarantorFailed = 16,
    /// A household decided on a day to move to a settlement (the destination-crowding
    /// calculation §3.3): `settlement` is where it goes, `subject` its elder, `day` the day
    /// decided. Its members hold it at first hand; it is told at the hearth while news and let go
    /// `going_days` after it was decided.
    Going = 17,
}

impl ClaimKind {
    /// Every kind, in code order.
    pub const ALL: [ClaimKind; 18] = [
        ClaimKind::Gathering,
        ClaimKind::Grievance,
        ClaimKind::Petition,
        ClaimKind::Refusal,
        ClaimKind::Revolt,
        ClaimKind::Sickness,
        ClaimKind::Suspicion,
        ClaimKind::Fire,
        ClaimKind::Raid,
        ClaimKind::BandSeen,
        ClaimKind::Election,
        ClaimKind::Candidacy,
        ClaimKind::Finding,
        ClaimKind::Defaulted,
        ClaimKind::Repaid,
        ClaimKind::GuarantorPaid,
        ClaimKind::GuarantorFailed,
        ClaimKind::Going,
    ];

    /// Whether claims of this kind are news while they are held (a household's sickness, a
    /// suspicion), told at home and at the hearth until let go.
    pub fn held_news(self) -> bool {
        matches!(
            self,
            ClaimKind::Sickness
                | ClaimKind::Suspicion
                | ClaimKind::Fire
                | ClaimKind::Raid
                | ClaimKind::BandSeen
                | ClaimKind::Defaulted
                | ClaimKind::Repaid
                | ClaimKind::GuarantorPaid
                | ClaimKind::GuarantorFailed
                | ClaimKind::Going
        )
    }

    /// Whether claims of this kind are word of a debt kept or failed (backlog D): its `subject`
    /// is the elder of the household whose word it was, `event` a claim in the credit book.
    pub fn of_a_debt(self) -> bool {
        matches!(
            self,
            ClaimKind::Defaulted
                | ClaimKind::Repaid
                | ClaimKind::GuarantorPaid
                | ClaimKind::GuarantorFailed
        )
    }

    /// Its number in saves.
    pub fn code(self) -> u8 {
        self as u8
    }

    /// The kind numbered `code`.
    pub fn from_code(code: u8) -> Option<ClaimKind> {
        ClaimKind::ALL.get(usize::from(code)).copied()
    }
}

/// What a suspicion of a source rests on (ADR-0021 §6; research 12-02 §4: Snow counted houses):
/// of the households its holder knows to draw at the source, how many had sickness lately, and the
/// same of those they know to draw elsewhere.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub sick_at: u16,
    pub at: u16,
    pub sick_elsewhere: u16,
    pub elsewhere: u16,
}

/// That `holder` suspects `source` sickens (ADR-0021 §6), held since `since`, by the counts of
/// their latest tally.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Suspicion {
    pub holder: PermanentId,
    pub source: Place,
    pub since: i64,
    pub counts: Counts,
}

/// A shared claim (ADR-0016 §3): written once and never changed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Claim {
    /// Its number, from 1, in the order made.
    pub id: u32,
    /// What it says.
    pub kind: ClaimKind,
    /// The settlement it concerns.
    pub settlement: PermanentId,
    /// The day it concerns: the day a gathering meets; the day a grievance was first told; the
    /// day someone of a household was first seen abed; the day a suspicion was first held.
    pub day: i64,
    /// For a gathering called on a law, the law; for a grievance, the one who holds it; for a
    /// petition, the petition; for a refusal or a revolt, it (its `day` the last it stands); for
    /// sickness, the household; for a suspicion, its holder; for a default or a repayment, the
    /// elder of the household that owed; for a guarantor's payment, the guarantor's elder.
    pub subject: Option<PermanentId>,
    /// For a grievance: the party blamed and the issue.
    pub grievance: Option<(Blamed, Grieved)>,
    /// For a suspicion: the source and the counts it was told with.
    pub suspected: Option<(Place, Counts)>,
    /// The recorded fire a found-burning account names; never its cause.
    pub fire: Option<u32>,
    /// The recorded encounter a raid names, or the band a sighting names (M6c slice BJ); the claim
    /// in the credit book a default, a repayment or a guarantor's payment names.
    pub event: Option<u32>,
}

/// That `holder` heard claim `claim` (ADR-0016 §3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Heard {
    /// Who heard it.
    pub holder: PermanentId,
    /// The claim.
    pub claim: u32,
    /// The day they first heard it.
    pub first: i64,
    /// The day they last heard it.
    pub last: i64,
    /// Who told them, if anyone (none for those who made it or saw it made).
    pub from: Option<PermanentId>,
    /// The one the account began with: several retellings of one origin are one source.
    pub origin: Option<PermanentId>,
}

/// Who heard what (ADR-0016 §3), kept by holder, each holder's in claim order (M8a slice CI): a
/// new hearing goes among its holder's few records instead of shifting everyone's after it, which
/// cost millions of moves a hearing once word of a gathering reached thousands (slice CF). Read
/// whole, it goes in (holder, claim) order, as the one sorted list it replaced did.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HeardBook {
    by: std::collections::BTreeMap<PermanentId, Vec<Heard>>,
    len: usize,
}

impl HeardBook {
    /// Bytes it holds ([`civ_core::heap`]).
    pub(crate) fn heap_bytes(&self) -> usize {
        civ_core::heap::tree_of_lists(&self.by)
    }

    /// How many hearings there are.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Whether nobody has heard anything.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Every hearing, in (holder, claim) order.
    pub fn iter(&self) -> impl Iterator<Item = &Heard> + Clone {
        self.by.values().flatten()
    }

    /// What `holder` has heard, in claim order.
    pub fn of(&self, holder: PermanentId) -> &[Heard] {
        self.by.get(&holder).map_or(&[], Vec::as_slice)
    }

    /// Keeps the hearings `keep` holds to.
    pub fn retain(&mut self, mut keep: impl FnMut(&Heard) -> bool) {
        for list in self.by.values_mut() {
            list.retain(&mut keep);
        }
        self.by.retain(|_, list| !list.is_empty());
        self.len = self.by.values().map(Vec::len).sum();
    }

    /// Appends `h`, which must come after every hearing held in (holder, claim) order (as a save
    /// lists them); returns false, appending nothing, when it does not.
    pub fn push(&mut self, h: Heard) -> bool {
        if let Some((&holder, list)) = self.by.last_key_value() {
            let last = list.last().map_or(0, |x| x.claim);
            if (h.holder, h.claim) <= (holder, last) {
                return false;
            }
        }
        self.by.entry(h.holder).or_default().push(h);
        self.len += 1;
        true
    }
}

impl<'a> IntoIterator for &'a HeardBook {
    type Item = &'a Heard;
    type IntoIter =
        std::iter::Flatten<std::collections::btree_map::Values<'a, PermanentId, Vec<Heard>>>;

    fn into_iter(self) -> Self::IntoIter {
        self.by.values().flatten()
    }
}

/// Candidacies a person takes in at most (a design bound): once they carry word of this many
/// people standing, they take in no more by hearsay until one of those polls is past. A village's
/// whole field is fewer; a town's is hundreds, and word of each going round to everyone was most of
/// such a world's memory (plan §7, "Slice LAWS1").
pub const CANDIDACIES_IN_MIND: usize = 50;

/// What people have heard (ADR-0016 §3).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Word {
    /// The claims, by number.
    pub claims: Vec<Claim>,
    /// Who heard what, by holder (see [`HeardBook`]).
    pub heard: HeardBook,
    /// What each holds against whom, in (holder, made) order.
    pub grievances: Vec<Grievance>,
    /// The sources each suspects, in (holder, source) order (M6a slice BA).
    pub suspicions: Vec<Suspicion>,
    /// The next claim's number.
    pub next: u32,
}

impl Word {
    /// Claim number `id`.
    pub fn claim(&self, id: u32) -> Option<&Claim> {
        self.claims
            .binary_search_by_key(&id, |c| c.id)
            .ok()
            .map(|i| &self.claims[i])
    }

    /// Makes `claim` (its number is set here) and returns its number.
    pub fn make(&mut self, mut claim: Claim) -> u32 {
        self.next = self.next.max(self.claims.last().map_or(0, |c| c.id)) + 1;
        claim.id = self.next;
        self.claims.push(claim);
        claim.id
    }

    /// The claim that a gathering meets at `settlement` on `day`, if one was made.
    pub fn gathering(&self, settlement: PermanentId, day: i64) -> Option<u32> {
        self.claims
            .iter()
            .rev()
            .find(|c| c.kind == ClaimKind::Gathering && c.settlement == settlement && c.day == day)
            .map(|c| c.id)
    }

    /// The claim that an election polls at `settlement` on `day`, if one was made (M7a slice BO).
    pub fn election(&self, settlement: PermanentId, day: i64) -> Option<u32> {
        self.claims
            .iter()
            .rev()
            .find(|c| c.kind == ClaimKind::Election && c.settlement == settlement && c.day == day)
            .map(|c| c.id)
    }

    /// The claim that `who` stands in the election that polls at `settlement` on `day`, if one was
    /// made (M7a slice BP).
    pub fn candidacy(&self, settlement: PermanentId, day: i64, who: PermanentId) -> Option<u32> {
        self.claims
            .iter()
            .rev()
            .find(|c| {
                c.kind == ClaimKind::Candidacy
                    && c.settlement == settlement
                    && c.day == day
                    && c.subject == Some(who)
            })
            .map(|c| c.id)
    }

    /// The claim that a petition sits at `settlement` on `day`, if one was made.
    pub fn petition(&self, settlement: PermanentId, day: i64) -> Option<u32> {
        self.claims
            .iter()
            .rev()
            .find(|c| c.kind == ClaimKind::Petition && c.settlement == settlement && c.day == day)
            .map(|c| c.id)
    }

    /// The claim that refusal `refusal` keeps back a levy, if one was made.
    pub fn refusal(&self, refusal: PermanentId) -> Option<u32> {
        self.episode(ClaimKind::Refusal, refusal)
    }

    /// The latest claim that someone of `household` lay sick, if one is still held.
    pub fn sickness(&self, household: PermanentId) -> Option<&Claim> {
        self.claims
            .iter()
            .rev()
            .find(|c| c.kind == ClaimKind::Sickness && c.subject == Some(household))
    }

    /// The sources `holder` suspects, in source order.
    pub fn suspicions_of(&self, holder: PermanentId) -> &[Suspicion] {
        let from = self.suspicions.partition_point(|s| s.holder < holder);
        let to = self.suspicions.partition_point(|s| s.holder <= holder);
        &self.suspicions[from..to]
    }

    /// `holder` suspects `source` by `counts` on `day`: returns whether they did not before (a
    /// suspicion held already keeps its first day and takes the new counts).
    pub fn suspect(
        &mut self,
        holder: PermanentId,
        source: Place,
        counts: Counts,
        day: i64,
    ) -> bool {
        match self
            .suspicions
            .binary_search_by(|s| (s.holder, s.source).cmp(&(holder, source)))
        {
            Ok(i) => {
                self.suspicions[i].counts = counts;
                false
            }
            Err(i) => {
                self.suspicions.insert(
                    i,
                    Suspicion {
                        holder,
                        source,
                        since: day,
                        counts,
                    },
                );
                true
            }
        }
    }

    /// `holder` no longer suspects `source`.
    pub fn unsuspect(&mut self, holder: PermanentId, source: Place) {
        if let Ok(i) = self
            .suspicions
            .binary_search_by(|s| (s.holder, s.source).cmp(&(holder, source)))
        {
            self.suspicions.remove(i);
        }
    }

    /// The claim of kind `kind` about episode `subject` (a refusal or a revolt), if one was made.
    pub fn episode(&self, kind: ClaimKind, subject: PermanentId) -> Option<u32> {
        self.claims
            .iter()
            .rev()
            .find(|c| c.kind == kind && c.subject == Some(subject))
            .map(|c| c.id)
    }

    /// How many more candidacies `holder` takes in by hearsay ([`CANDIDACIES_IN_MIND`]).
    pub fn candidacies_room(&self, holder: PermanentId) -> usize {
        let candidacies = self
            .heard
            .of(holder)
            .iter()
            .filter(|h| self.of_candidacy(h.claim))
            .count();
        CANDIDACIES_IN_MIND.saturating_sub(candidacies)
    }

    /// Whether claim `claim` is that someone stands in an election.
    pub fn of_candidacy(&self, claim: u32) -> bool {
        self.claim(claim)
            .is_some_and(|c| c.kind == ClaimKind::Candidacy)
    }

    /// Whether `holder` has heard claim `claim`.
    pub fn has_heard(&self, holder: PermanentId, claim: u32) -> bool {
        self.heard
            .of(holder)
            .binary_search_by_key(&claim, |h| h.claim)
            .is_ok()
    }

    /// `holder` hears claim `claim` on `day`, told by `from`, the account beginning with `origin`.
    /// Returns whether they had not heard it before.
    pub fn hear(
        &mut self,
        holder: PermanentId,
        claim: u32,
        day: i64,
        from: Option<PermanentId>,
        origin: Option<PermanentId>,
    ) -> bool {
        let list = self.heard.by.entry(holder).or_default();
        match list.binary_search_by_key(&claim, |h| h.claim) {
            Ok(i) => {
                list[i].last = list[i].last.max(day);
                false
            }
            Err(i) => {
                self.heard.len += 1;
                list.insert(
                    i,
                    Heard {
                        holder,
                        claim,
                        first: day,
                        last: day,
                        from,
                        origin,
                    },
                );
                true
            }
        }
    }

    /// What `holder` has heard, in claim order.
    pub fn heard_by(&self, holder: PermanentId) -> &[Heard] {
        self.heard.of(holder)
    }

    /// Lets go of what is no longer news on `today`: a gathering's call once its day has passed,
    /// a grievance told more than `news_days` ago and not since, sickness first seen or a
    /// suspicion first held more than `sickness_days` ago, and a finding made more than
    /// `finding_days` ago; and of claims nobody holds.
    pub fn prune(&mut self, today: i64, news_days: i64, sickness_days: i64, finding_days: i64) {
        let stale = |c: &Claim, last: i64| match c.kind {
            ClaimKind::Gathering
            | ClaimKind::Petition
            | ClaimKind::Refusal
            | ClaimKind::Revolt
            | ClaimKind::Election
            | ClaimKind::Candidacy => c.day < today,
            ClaimKind::Grievance => last + news_days < today,
            ClaimKind::Fire
            | ClaimKind::Raid
            | ClaimKind::BandSeen
            | ClaimKind::Defaulted
            | ClaimKind::Repaid
            | ClaimKind::GuarantorPaid
            | ClaimKind::GuarantorFailed => c.day + news_days < today,
            ClaimKind::Sickness | ClaimKind::Suspicion => c.day + sickness_days < today,
            ClaimKind::Finding => c.day + finding_days < today,
            // Let go by `prune_going`.
            ClaimKind::Going => false,
        };
        let claims = &self.claims;
        let find = |id: u32| {
            claims
                .binary_search_by_key(&id, |c| c.id)
                .ok()
                .map(|i| &claims[i])
        };
        self.heard
            .retain(|h| find(h.claim).is_some_and(|c| !stale(c, h.last)));
        self.drop_unheld_claims();
    }

    /// Lets go of word of moves decided more than `going_days` before `today` (the
    /// destination-crowding calculation §3.3), and of claims nobody holds.
    pub fn prune_going(&mut self, today: i64, going_days: i64) {
        if !self.claims.iter().any(|c| c.kind == ClaimKind::Going) {
            return;
        }
        let claims = &self.claims;
        let stale = |id: u32| {
            claims
                .binary_search_by_key(&id, |c| c.id)
                .ok()
                .is_some_and(|i| {
                    let c = &claims[i];
                    c.kind == ClaimKind::Going && c.day + going_days < today
                })
        };
        self.heard.retain(|h| !stale(h.claim));
        self.drop_unheld_claims();
    }

    /// Lets go of what those no longer here held (`here` is false for them): their grievances
    /// and what they had heard go with them, and so do claims nobody holds now. A claim about
    /// them that others heard stays news as long as it would.
    pub fn let_go_of_gone(&mut self, here: impl Fn(PermanentId) -> bool) {
        self.grievances.retain(|g| here(g.holder));
        self.suspicions.retain(|s| here(s.holder));
        self.heard.retain(|h| here(h.holder));
        self.drop_unheld_claims();
    }

    fn drop_unheld_claims(&mut self) {
        let mut held: Vec<u32> = self.heard.iter().map(|h| h.claim).collect();
        held.sort_unstable();
        held.dedup();
        self.claims.retain(|c| held.binary_search(&c.id).is_ok());
    }

    /// The grievances `holder` holds, in the order made.
    pub fn grievances_of(&self, holder: PermanentId) -> impl Iterator<Item = &Grievance> {
        self.grievances.iter().filter(move |g| g.holder == holder)
    }
}

/// What a grievance is about (ADR-0016 §2). Codes are part of saves: append only.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Grieved {
    /// Food when it was needed.
    Subsistence = 0,
    /// What was taken from the household by a levy or rent.
    Extraction = 1,
    /// How the household or its member was treated.
    Treatment = 2,
    /// A wrong left unanswered that the polity's law promised to answer.
    Collective = 3,
}

impl Grieved {
    /// Every issue, in code order.
    pub const ALL: [Grieved; 4] = [
        Grieved::Subsistence,
        Grieved::Extraction,
        Grieved::Treatment,
        Grieved::Collective,
    ];

    /// Its number in saves.
    pub fn code(self) -> u8 {
        self as u8
    }

    /// The issue numbered `code`.
    pub fn from_code(code: u8) -> Option<Grieved> {
        Grieved::ALL.get(usize::from(code)).copied()
    }

    /// What it is over, in words, to follow "over": "food when their household was short".
    pub fn words(self) -> &'static str {
        match self {
            Grieved::Subsistence => "food when their household was short",
            Grieved::Extraction => "what was taken from their household",
            Grieved::Treatment => "how their household was treated",
            Grieved::Collective => "a wrong to their household left unanswered",
        }
    }
}

/// The party a grievance blames (ADR-0016 §2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Blamed {
    /// The polity's body, by the polity's id: the gathering.
    Body(PermanentId),
    /// An office, by the law that names its holder.
    Office(PermanentId),
    /// A household.
    Household(PermanentId),
    /// A person.
    Person(PermanentId),
    /// A forum, by the *hear cases* law that names it (M7b slice BU, ADR-0025 §5): grievances
    /// over its findings blame it, not the body.
    Forum(PermanentId),
    /// An organization, by its id (M7c slice BW, ADR-0026 §2): one that turned an applicant away.
    Organization(PermanentId),
}

impl Blamed {
    /// Its kind's number and its id, for saves.
    pub fn to_raw(self) -> (u8, u64) {
        match self {
            Blamed::Body(id) => (0, id.get()),
            Blamed::Office(id) => (1, id.get()),
            Blamed::Household(id) => (2, id.get()),
            Blamed::Person(id) => (3, id.get()),
            Blamed::Forum(id) => (4, id.get()),
            Blamed::Organization(id) => (5, id.get()),
        }
    }

    /// The party saved as `(kind, id)`.
    pub fn from_raw(kind: u8, id: u64) -> Option<Blamed> {
        let id = PermanentId::from_raw(id)?;
        match kind {
            0 => Some(Blamed::Body(id)),
            1 => Some(Blamed::Office(id)),
            2 => Some(Blamed::Household(id)),
            3 => Some(Blamed::Person(id)),
            4 => Some(Blamed::Forum(id)),
            5 => Some(Blamed::Organization(id)),
            _ => None,
        }
    }
}

/// The event that raised a grievance. Codes are part of saves: append only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wrong {
    /// The household was short of food and found the common store empty.
    StoreEmpty = 0,
    /// The gathering found against one of the household whom they do not believe took.
    FoundAgainst = 1,
    /// The gathering did not find against one they believe took from their household.
    NotFound = 2,
    /// Too few came to hear the household's case.
    Unheard = 3,
    /// What a finding imposed for the household was refused or left unpaid.
    Unpaid = 4,
    /// A levy was taken in a lean year that left the household short of a year's food.
    LeanLevy = 5,
    /// The gathering turned down, or was too thin to decide, what they came to petition for
    /// (M4c slice AH).
    Refused = 6,
    /// One who keeps the watch took what a finding owed from their household by force (M4c
    /// slice AI, step four).
    Forced = 7,
    /// One of their household was struck by one who keeps the watch (M4c slice AI, step four).
    Struck = 8,
    /// People of another settlement worked a place their polity claims, without leave (M5c slice
    /// AT, ADR-0020 §4).
    Trespass = 9,
    /// An organization of those who sell what they sell turned them away (M7c slice BW, ADR-0026
    /// §2).
    TurnedAway = 10,
    /// The store's keeper passed over their ask, when the store was low, for those they favour
    /// (M7c slice BY, ADR-0026 §4).
    PassedOver = 11,
    /// A duty's collector asked their household a payment to assess less (M7c slice BY).
    Extorted = 12,
    /// A plan of their polity took a field of their household without consent (M8c slice CU,
    /// ADR-0030 §4).
    GroundTaken = 13,
    /// A finding under a plan of their polity had a building of their household taken down (M8c
    /// slice CV, ADR-0030 §5).
    TakenDown = 14,
}

impl Wrong {
    /// Every event, in code order.
    pub const ALL: [Wrong; 15] = [
        Wrong::StoreEmpty,
        Wrong::FoundAgainst,
        Wrong::NotFound,
        Wrong::Unheard,
        Wrong::Unpaid,
        Wrong::LeanLevy,
        Wrong::Refused,
        Wrong::Forced,
        Wrong::Struck,
        Wrong::Trespass,
        Wrong::TurnedAway,
        Wrong::PassedOver,
        Wrong::Extorted,
        Wrong::GroundTaken,
        Wrong::TakenDown,
    ];

    /// Its number in saves.
    pub fn code(self) -> u8 {
        self as u8
    }

    /// The event numbered `code`.
    pub fn from_code(code: u8) -> Option<Wrong> {
        Wrong::ALL.get(usize::from(code)).copied()
    }

    /// What happened, in words: "the common store was empty when their household was short".
    pub fn words(self) -> &'static str {
        match self {
            Wrong::StoreEmpty => "the common store was empty when their household was short",
            Wrong::FoundAgainst => {
                "the gathering found against one of their household, who they do not believe took"
            }
            Wrong::NotFound => {
                "the gathering did not find against the one they believe took from their household"
            }
            Wrong::Unheard => "too few came to hear their household's case",
            Wrong::Unpaid => "what a finding imposed for their household was refused",
            Wrong::LeanLevy => {
                "the levy was taken in a lean year though it left their household short of a \
                 year's food"
            }
            Wrong::Refused => "the gathering did not grant what they came to petition for",
            Wrong::Forced => {
                "one who keeps the watch took what a finding owed from their household by force"
            }
            Wrong::Struck => "one of their household was struck by one who keeps the watch",
            Wrong::Trespass => {
                "people of another settlement worked a place their polity claims, without leave"
            }
            Wrong::TurnedAway => {
                "an organization of those who sell what they sell turned them away"
            }
            Wrong::PassedOver => {
                "the store's keeper passed over their household's ask for those they favour"
            }
            Wrong::Extorted => "a duty's collector asked their household a payment to assess less",
            Wrong::GroundTaken => "a plan of the gathering took a field of their household",
            Wrong::TakenDown => "the gathering had a building of their household taken down",
        }
    }
}

/// A grievance (ADR-0016 §2): a durable claim with a fading activation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grievance {
    /// Who holds it.
    pub holder: PermanentId,
    /// What it is about.
    pub issue: Grieved,
    /// Whom it blames.
    pub blamed: Blamed,
    /// The law whose terms it broke: the expectation the holder held.
    pub law: PermanentId,
    /// The harm, days of the household's food, all told.
    pub harm_days: f32,
    /// What is still unresolved, days of food.
    pub unresolved_days: f32,
    /// How keenly it was felt when last raised, 0 to 1.
    pub activation: f32,
    /// The day it was last raised.
    pub raised: i64,
    /// The day it was first held.
    pub made: i64,
    /// What last raised it.
    pub wrong: Wrong,
}

impl Grievance {
    /// How keenly it is felt on `day`, its activation having faded by `half_life_days` since it
    /// was last raised.
    pub fn activation_on(&self, day: i64, half_life_days: f64) -> f64 {
        let since = (day - self.raised).max(0) as f64;
        let fade = if half_life_days > 0.0 {
            (-since / half_life_days).exp2()
        } else {
            1.0
        };
        f64::from(self.activation) * fade
    }
}

/// How word travels and grievances are held (the people profile's `[word]` table; content API
/// 39). Tuning values unless the content says otherwise.
#[derive(Clone, Debug, PartialEq)]
pub struct WordParams {
    /// The chance a member of a household tells each other member, at midnight, of a gathering
    /// they heard is called (research 09-16 §2.2: 0.4–0.9 for urgent news).
    pub share_home: f64,
    /// The chance someone tells a companion at the hearth of a gathering called that they heard
    /// of (09-16 §2.2: 0.4–0.9).
    pub share_urgent: f64,
    /// The chance someone tells a companion at the hearth of a grievance they hold (09-16 §2.2:
    /// 0.05–0.25 for routine news).
    pub share_routine: f64,
    /// Days a grievance told stays news without being told again (09-16 §2.2: 30–180 for
    /// personally important claims).
    pub news_days: u32,
    /// Grievances a person holds at most; the least keenly felt gives way.
    pub max_grievances: u32,
    /// The half-life of a grievance's activation, days, by issue in code order (04-06 §2.2: 1–7
    /// for minor events, 7–90 for severe ones).
    pub half_life_days: [f64; 4],
    /// Days of the household's food a harm must reach to be felt fully (a tuning value).
    pub full_harm_days: f64,
    /// What hearing one's own grievance told raises its activation by.
    pub reminder: f64,
    /// Activation below which a grievance is not told.
    pub tell_floor: f64,
    /// Days before a harm that goes on (a store still empty) raises its grievance again: it is a
    /// reminder, never re-added each day (04-06 §5.3).
    pub remind_days: u32,
    /// Content API 75 (M6a slice BA): the chance someone tells a companion at the hearth of a
    /// household's sickness they heard of and that is still news (09-16 §2.2: 0.4–0.9 for
    /// urgent, personally relevant news; its low end).
    pub share_sickness: f64,
    /// Days a household's sickness stays news after it was first seen, and counts as lately
    /// (a design prior).
    pub sickness_days: u32,
    /// Days after a household's sickness was first seen before someone abed there again is new
    /// sickness, seen and told afresh (a design prior).
    pub sickness_spell_days: u32,
    /// Content API 246 (the destination-crowding calculation §3.3): the chance someone tells a
    /// companion at the hearth that a household decided to move, while it is news (09-16 §2.2:
    /// 0.4–0.9 for urgent, personally relevant news; its low end).
    pub share_going: f64,
    /// Days word of a move decided is held after the day it was decided (09-16 §2.2: 30–180 for
    /// personally important claims).
    pub going_days: u32,
}

impl WordParams {
    /// The core content's values (`content/core/people/early_farmers.toml`), for tests.
    pub fn core() -> WordParams {
        WordParams {
            share_home: 0.8,
            share_urgent: 0.6,
            share_routine: 0.15,
            news_days: 60,
            max_grievances: 8,
            half_life_days: [30.0, 30.0, 90.0, 60.0],
            full_harm_days: 10.0,
            reminder: 0.1,
            tell_floor: 0.2,
            remind_days: 7,
            share_sickness: 0.4,
            sickness_days: 30,
            sickness_spell_days: 14,
            share_going: 0.4,
            going_days: 60,
        }
    }

    /// The half-life of `issue`'s activation, days.
    pub fn half_life(&self, issue: Grieved) -> f64 {
        self.half_life_days[issue as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(n: u64) -> PermanentId {
        PermanentId::from_raw(n).expect("nonzero")
    }

    #[test]
    fn claim_kinds_keep_their_save_codes_and_the_guarantor_failing_is_appended() {
        for (k, kind) in ClaimKind::ALL.iter().enumerate() {
            assert_eq!(usize::from(kind.code()), k);
            assert_eq!(ClaimKind::from_code(kind.code()), Some(*kind));
        }
        assert_eq!(ClaimKind::GuarantorPaid.code(), 15);
        assert_eq!(ClaimKind::GuarantorFailed.code(), 16);
        // Word of a move decided is appended after it (the destination-crowding calculation
        // §3.3), and nothing past it is a kind.
        assert_eq!(ClaimKind::Going.code(), 17);
        assert_eq!(ClaimKind::from_code(18), None);
        // Word of a debt, told as news, like the default it follows.
        let k = ClaimKind::GuarantorFailed;
        assert!(k.of_a_debt() && k.held_news());
    }

    #[test]
    fn word_of_a_move_is_held_going_days_after_it_was_decided_and_no_longer() {
        let mut w = Word::default();
        let c = w.make(Claim {
            id: 0,
            kind: ClaimKind::Going,
            settlement: id(9),
            day: 10,
            subject: Some(id(1)),
            grievance: None,
            suspected: None,
            fire: None,
            event: None,
        });
        w.hear(id(1), c, 10, None, Some(id(1)));
        w.hear(id(2), c, 12, Some(id(1)), Some(id(1)));
        // The ordinary pruning never lets it go; its own does, on day `going_days` + 1.
        w.prune(1_000, 60, 30, 365);
        assert!(w.has_heard(id(2), c));
        w.prune_going(70, 60);
        assert!(w.has_heard(id(1), c) && w.has_heard(id(2), c));
        w.prune_going(71, 60);
        assert!(w.heard.is_empty() && w.claims.is_empty());
        assert!(ClaimKind::Going.held_news() && !ClaimKind::Going.of_a_debt());
    }

    #[test]
    fn hearing_is_once_per_claim_and_retellings_keep_their_origin() {
        let mut w = Word::default();
        let c = w.make(Claim {
            fire: None,
            event: None,
            id: 0,
            kind: ClaimKind::Gathering,
            settlement: id(1),
            day: 10,
            subject: None,
            grievance: None,
            suspected: None,
        });
        assert_eq!(w.gathering(id(1), 10), Some(c));
        assert_eq!(w.gathering(id(1), 11), None);
        assert!(w.hear(id(5), c, 8, None, Some(id(5))));
        assert!(w.hear(id(3), c, 9, Some(id(5)), Some(id(5))));
        // Hearing it again moves only when it was last heard.
        assert!(!w.hear(id(3), c, 9, Some(id(7)), Some(id(7))));
        let h = w.heard_by(id(3));
        assert_eq!(h.len(), 1);
        assert_eq!((h[0].from, h[0].origin), (Some(id(5)), Some(id(5))));
        assert!(w.has_heard(id(5), c) && !w.has_heard(id(4), c));
        // A gathering's call is news until its day has passed.
        w.prune(10, 60, 30, 365);
        assert!(w.has_heard(id(3), c));
        w.prune(11, 60, 30, 365);
        assert!(!w.has_heard(id(3), c) && w.claim(c).is_none());
    }

    #[test]
    fn a_household_s_sickness_is_news_for_its_days_and_the_latest_is_found() {
        let mut w = Word::default();
        let sick = |day| Claim {
            fire: None,
            event: None,
            id: 0,
            kind: ClaimKind::Sickness,
            settlement: id(1),
            day,
            subject: Some(id(20)),
            grievance: None,
            suspected: None,
        };
        let first = w.make(sick(10));
        let again = w.make(sick(40));
        w.hear(id(5), first, 10, None, Some(id(5)));
        w.hear(id(5), again, 40, None, Some(id(5)));
        assert_eq!(w.sickness(id(20)).map(|c| c.id), Some(again));
        assert!(w.sickness(id(21)).is_none());
        // Thirty days after it was first seen it is still news; a day later it is let go.
        w.prune(40, 60, 30, 365);
        assert!(w.has_heard(id(5), first));
        w.prune(41, 60, 30, 365);
        assert!(!w.has_heard(id(5), first) && w.has_heard(id(5), again));
    }

    #[test]
    fn what_the_dead_held_goes_with_them() {
        let mut w = Word::default();
        let c = w.make(Claim {
            fire: None,
            event: None,
            id: 0,
            kind: ClaimKind::Gathering,
            settlement: id(1),
            day: 10,
            subject: None,
            grievance: None,
            suspected: None,
        });
        w.hear(id(5), c, 8, None, Some(id(5)));
        w.hear(id(3), c, 9, Some(id(5)), Some(id(5)));
        for holder in [id(3), id(5)] {
            w.grievances.push(Grievance {
                holder,
                issue: Grieved::Collective,
                blamed: Blamed::Body(id(9)),
                law: id(9),
                wrong: Wrong::StoreEmpty,
                harm_days: 3.0,
                unresolved_days: 3.0,
                activation: 1.0,
                raised: 8,
                made: 8,
            });
        }
        // 5 died: what they held and had heard goes; 3 keeps what they heard from them.
        w.let_go_of_gone(|p| p != id(5));
        assert!(w.grievances.iter().all(|g| g.holder == id(3)));
        assert!(!w.has_heard(id(5), c) && w.has_heard(id(3), c));
        w.let_go_of_gone(|_| false);
        assert!(w.grievances.is_empty() && w.claim(c).is_none());
    }

    #[test]
    fn a_grievance_fades_by_its_half_life() {
        let g = Grievance {
            holder: id(1),
            issue: Grieved::Collective,
            blamed: Blamed::Body(id(9)),
            law: id(7),
            harm_days: 6.0,
            unresolved_days: 6.0,
            activation: 0.8,
            raised: 100,
            made: 100,
            wrong: Wrong::NotFound,
        };
        assert!((g.activation_on(100, 60.0) - 0.8).abs() < 1e-6);
        assert!((g.activation_on(160, 60.0) - 0.4).abs() < 1e-6);
        assert!(
            (g.activation_on(50, 60.0) - 0.8).abs() < 1e-6,
            "never before raised"
        );
        assert_eq!(
            Blamed::from_raw(Blamed::Office(id(4)).to_raw().0, 4),
            Some(Blamed::Office(id(4)))
        );
    }
}
