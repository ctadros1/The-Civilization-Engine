//! People, households, activities and trips (ADR-0003).

use std::collections::VecDeque;

use civ_core::time::MINUTES_PER_DAY;
use civ_core::{PermanentId, SimTime};

use crate::history::Receipt;
use crate::needs::Sex;
use crate::params::{GoodDef, GoodUse};

/// Most decision receipts kept per person (ADR-0003).
pub const RECEIPT_RING: usize = 64;

/// Days a decision receipt is kept where a place is lived by household (L14): nobody there makes
/// a new one, so what an earlier detailed day left behind is only looked at. NUDGE: 2, so that
/// somebody opened soon after the place was left still shows the day they last chose for
/// themselves. Never under one day: somebody stranded across the water looks that far back over
/// their own receipts for whom they have asked.
pub const RECEIPTS_KEPT_DAYS: i64 = 2;

/// What an activity is aimed at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Target {
    /// Nothing in particular.
    None,
    /// The household's home.
    Home,
    /// A settlement's hearth, by the settlement's permanent id (ADR-0018 §2: company there is
    /// whoever is present, residents or not).
    Hearth(PermanentId),
    /// A land patch, by index.
    Patch(u32),
    /// A terrain cell next to drinkable water.
    Water(u32),
    /// A field, by permanent id.
    Field(PermanentId),
    /// New ground for a field, not yet marked out (an option weighed, never an activity's
    /// target: a chosen new field is marked out at once).
    NewField,
    /// Another household, by permanent id (asked for food).
    Household(PermanentId),
    /// A building, by permanent id.
    Building(PermanentId),
    /// A home not yet begun (an option weighed, never an activity's target: a chosen one is
    /// marked out at once).
    NewBuilding,
    /// A firm, by permanent id: the workshop worked for, or the seller bought from (slice J).
    Firm(PermanentId),
    /// A workshop not yet founded (an option weighed, never an activity's target: a chosen one
    /// is founded at once).
    NewFirm,
    /// A technique, by index in the catalog's techniques: the one a session of trying works
    /// toward (ADR-0008 §3).
    Technique(u16),
    /// A deposit in the ground, by permanent id: the one dug at (M3b slice Q).
    Deposit(PermanentId),
    /// A crossing over water, by permanent id: the one worked on (M5c slice AW).
    Crossing(PermanentId),
    /// A well, by permanent id: the one dug and lined (M6a slice AY, step three).
    Well(PermanentId),
    /// A roof a fire threatens, by its building's permanent id, and where the water thrown on it
    /// is drawn: the cell of a well or of the water at a bank or spring, or [`FROM_STORE`] for the
    /// household's store at home (M6b slice BD, step three).
    Douse { building: PermanentId, from: u32 },
    /// A flood bank, by its earthwork's permanent id: the one worked on (M6b slice BG).
    Bank(PermanentId),
    /// An irrigation ditch, by its earthwork's permanent id: the one dug (M6b slice BG).
    Ditch(PermanentId),
    /// A palisade, by its enclosure's permanent id: the one raised (M6c slice BK).
    Enclosure(PermanentId),
    /// A boat, by its permanent id: the one being made (M8b slice CO, third part); or a cart
    /// being made, by its own (M8b slice CP, third part).
    Boat(PermanentId),
    /// A way a household is working on, by its permanent id: a passing place being cleared (M8b
    /// slice CQ, second part).
    Way(PermanentId),
    /// A neighbour's water mill, by its installation's permanent id: the one ground at (M10a
    /// slice DR, fourth part).
    Mill(PermanentId),
}

/// Water for a fire drawn from the household's store at home, not a source (see
/// [`Target::Douse`]).
pub const FROM_STORE: u32 = u32::MAX;

/// One step of an activity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    /// Walk to a point, metres.
    Walk {
        /// Destination.
        to: (f32, f32),
    },
    /// Do the activity's work where one stands.
    Work {
        /// How long.
        minutes: u32,
    },
    /// Hand what is carried to the household's store.
    Deposit,
    /// Stand and wait (after a walk could not be routed, or with nothing to do).
    Wait {
        /// How long.
        minutes: u32,
    },
    /// Paddle the household's boat from the bank where one stands to bank cell `to`, by the
    /// quickest way by water today (M8b slice CO, ADR-0029 §5).
    Paddle {
        /// The bank cell to draw the boat up at.
        to: u32,
    },
    /// Pull the household's cart from where it stands to the door at `to`, by the quickest way
    /// for its wheels today with what it carries (M8b slice CP, ADR-0029 §7).
    Haul {
        /// The door, metres.
        to: (f32, f32),
    },
    /// Ride a line's train from its station where one stands to its end at cell `to` (M10b slice
    /// DX, fourth part; ADR-0034 §5): waiting there for the next run the timetable sets off.
    Ride {
        /// The line's end cell to alight at.
        to: u32,
    },
    /// Cross the river in the household's boat they hold from the bank where one stands to its
    /// far bank `to` (the ferry brief §7.1): boarding, paddling across, back up the drift the
    /// current gave, and drawing it up there. Begun only in daylight while the crossing is open.
    Cross {
        /// The far bank cell to draw the boat up at.
        to: u32,
    },
    /// Load a boat at a bank or a cart at a door, or unload it (`unload`) and carry the load up
    /// (ADR-0029 §5: handling is people's work).
    Handle {
        /// How long.
        minutes: u32,
        unload: bool,
    },
}

/// What a person is doing: an authored activity broken into steps. Every scheduled event carries
/// the activity's `version`; replacing or interrupting the activity bumps it, so events of the
/// old activity do nothing (ADR-0003).
#[derive(Clone, Debug, PartialEq)]
pub struct Activity {
    /// The activity, by index in the catalog.
    pub def: u16,
    /// What it is aimed at.
    pub target: Target,
    /// Its steps.
    pub steps: Vec<Step>,
    /// The step in progress.
    pub step: u8,
    /// When the activity began.
    pub started: SimTime,
    /// When the current step began.
    pub step_started: SimTime,
    /// When the current step ends.
    pub step_ends: SimTime,
    /// Version, for stale-event detection.
    pub version: u32,
    /// For a session of work for hire, the pay it was taken up on (ADR-0006 §5 as amended,
    /// 2026-12-16): paid at the work as agreed, never read again. None for any other activity,
    /// and for a hire session under way in a save from before schema 226, paid as read at the
    /// work as the build that saved it would.
    pub agreed: Option<Agreed>,
}

/// The pay a session of work for hire was taken up on (the fixed-wage candidate; research 08-10
/// §1.1, §5.6: a review revises the offer, not a bargain already struck): the good paid, and how
/// much of it an hour of a capable adult's work earns, as the offer weighed said. The session is
/// paid by it, whatever the field or the workshop offers by the time the work is done.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Agreed {
    /// The good paid, by index in the catalog.
    pub good: u16,
    /// Its amount for an hour of a capable adult's work (kilograms, or the good's unit).
    pub per_hour: f64,
}

/// A walk: a route with timings (ADR-0003). Positions in between are interpolated.
#[derive(Clone, Debug, PartialEq)]
pub struct Trip {
    /// Trip id, unique in the world.
    pub id: u64,
    /// Revision: a replanned trip keeps its id and gets a new revision.
    pub rev: u32,
    /// When it set off.
    pub depart: SimTime,
    /// Route vertices, metres.
    pub points: Vec<(f32, f32)>,
    /// Minutes after departure at each vertex.
    pub minutes: Vec<f32>,
    /// The next bottleneck it reaches, if any (M8b slice CN, ADR-0029 §4).
    pub ahead: Option<crate::traffic::Pending>,
    /// Gone by boat on the water, not walked (M8b slice CO): it wears no ground and passes no
    /// crossing or gate.
    pub afloat: bool,
}

impl Trip {
    /// Minutes the walk takes.
    pub fn duration_minutes(&self) -> f32 {
        self.minutes.last().copied().unwrap_or(0.0)
    }

    /// Where the walker is `t` (fractional minutes since the calendar origin).
    pub fn position_at(&self, t: f64) -> (f32, f32) {
        let since = (t - self.depart.minutes() as f64) as f32;
        if self.points.is_empty() {
            return (0.0, 0.0);
        }
        if since <= 0.0 {
            return self.points[0];
        }
        for k in 1..self.points.len() {
            let (m0, m1) = (self.minutes[k - 1], self.minutes[k]);
            if since <= m1 {
                let f = if m1 > m0 {
                    (since - m0) / (m1 - m0)
                } else {
                    1.0
                };
                let (a, b) = (self.points[k - 1], self.points[k]);
                return (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f);
            }
        }
        self.points[self.points.len() - 1]
    }
}

/// What a person is carrying.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Load {
    /// The good carried, by index in the catalog's goods.
    pub good: Option<u16>,
    /// How much of it, kilograms.
    pub kg: f32,
    /// Water, litres.
    pub water_l: f32,
}

/// Personality: five traits and a risk disposition, standard-normal (research 04-03 §1.2).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Traits {
    /// Openness.
    pub openness: f32,
    /// Conscientiousness.
    pub conscientiousness: f32,
    /// Extraversion.
    pub extraversion: f32,
    /// Agreeableness.
    pub agreeableness: f32,
    /// Neuroticism.
    pub neuroticism: f32,
    /// Risk taking.
    pub risk: f32,
}

/// Where a woman is in the reproductive cycle (research 05-01 §1.4: a state machine; 04-08
/// §1.5: a union does not switch fertility on by itself).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Repro {
    /// Can conceive, if of age and living with her partner.
    Open,
    /// Pregnant since `conceived` by `father`. On `due` the pregnancy ends: in a birth, or in a
    /// loss if `loss` (drawn at conception with the rest of its course).
    Pregnant {
        /// When she conceived.
        conceived: SimTime,
        /// When it ends.
        due: SimTime,
        /// The father, if known.
        father: Option<PermanentId>,
        /// It ends in a loss.
        loss: bool,
    },
    /// Cannot conceive until `until` (after a birth or a loss).
    Recovering {
        /// When she can again.
        until: SimTime,
    },
}

/// A living person.
#[derive(Clone, Debug, PartialEq)]
pub struct Person {
    /// Permanent id.
    pub id: PermanentId,
    /// Given name.
    pub given: String,
    /// Sex.
    pub sex: Sex,
    /// Birth time.
    pub born: SimTime,
    /// Mother, if known.
    pub mother: Option<PermanentId>,
    /// Father, if known.
    pub father: Option<PermanentId>,
    /// Household.
    pub household: PermanentId,
    /// Personality.
    pub traits: Traits,
    /// Where the person stands when not walking, metres.
    pub pos: (f32, f32),
    /// Energy balance against normal at `needs_at`, kcal (negative = deficit).
    pub energy_kcal: f32,
    /// When the last meal stops keeping them full.
    pub satiety_until: SimTime,
    /// Sleep pressure at `needs_at`, 0–1.
    pub sleep_pressure: f32,
    /// Relatedness at `needs_at`, 0–1.
    pub relatedness: f32,
    /// When needs were last brought up to date.
    pub needs_at: SimTime,
    /// Energy use since `needs_at`, kcal per minute.
    pub burn_kcal_min: f32,
    /// Whether asleep since `needs_at`.
    pub asleep: bool,
    /// Quality of present company since `needs_at`, 0–1.
    pub company: f32,
    /// What they are doing.
    pub act: Activity,
    /// Their walk, while walking.
    pub trip: Option<Trip>,
    /// What they carry.
    pub carrying: Load,
    /// Keyed-randomness counter (ADR-0003).
    pub draws: u64,
    /// Recent decision receipts, oldest first.
    pub receipts: VecDeque<Receipt>,
    /// Their partner, while both live.
    pub partner: Option<PermanentId>,
    /// Where a woman is in the reproductive cycle (always `Open` for a man).
    pub repro: Repro,
    /// A woman's lasting fecundability factor (research 05-01 §4.5: fertility is heterogeneous);
    /// 1 for a man.
    pub fecundity: f32,
    /// The child a mother is nursing, until she can conceive again.
    pub nursing: Option<PermanentId>,
    /// Skill levels, 0–1, by index in the catalog's skills; skills never practised are absent
    /// (ADR-0006 §2).
    pub skills: Vec<(u16, f32)>,
    /// What they know, are learning or have heard of, by technique, sorted by technique
    /// (ADR-0008 §2).
    pub knows: Vec<Know>,
    /// When their last session of trying toward a technique ended (ADR-0008 §3), if ever.
    pub tried: Option<SimTime>,
    /// Their objection to taking what is not theirs, 0–1 (M4b slice AA, ADR-0015 §2): drawn at
    /// birth, pulled toward their parents'.
    pub objection: f32,
    /// The chance they believe someone taking from another household's store runs of being seen,
    /// 0–1, from what they have lived and heard (research 04-09 §5.4).
    pub risk_seen: f32,
    /// The household whose store they last turned back or fled from, and until when they wait
    /// before weighing taking again (M4b slice AA).
    pub guarded: Option<(PermanentId, SimTime)>,
    /// Since when they have stood across the water from home with no way home, and why (the
    /// ferry brief §7.7): set when a decision first finds them so, cleared when one finds a way
    /// home open.
    pub across: Option<(SimTime, AcrossCause)>,
}

/// Why someone stands across the water from home with no way home (the ferry brief §7.7.1), as
/// found first. Codes are part of saves: append only.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AcrossCause {
    /// The household's boat would not float at a bank or could not be brought back up.
    Water,
    /// A bank of the crossing is flooded.
    Flood,
    /// It is dark: no crossing is begun between dusk and dawn.
    Night,
    /// The boat that took them over is gone.
    BoatGone,
}

impl AcrossCause {
    /// Every cause, in code order.
    pub const ALL: [AcrossCause; 4] = [
        AcrossCause::Water,
        AcrossCause::Flood,
        AcrossCause::Night,
        AcrossCause::BoatGone,
    ];

    /// Its code in saves.
    pub fn code(self) -> u8 {
        self as u8
    }

    /// The cause with code `code`.
    pub fn from_code(code: u8) -> Option<AcrossCause> {
        Self::ALL.get(usize::from(code)).copied()
    }

    /// In words.
    pub fn words(self) -> &'static str {
        match self {
            AcrossCause::Water => "the water too low or too fast for the boat",
            AcrossCause::Flood => "a bank flooded",
            AcrossCause::Night => "night",
            AcrossCause::BoatGone => "the boat gone",
        }
    }
}

/// How a person came to know of a technique (ADR-0008 §2). Numeric in saves: append only.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KnowSource {
    /// They brought it: a founder, or one of a family the observer sent.
    Founder,
    /// They were brought up in a household where this person knew it.
    Upbringing(PermanentId),
    /// They worked beside this person, who knew it, or had lessons of them; or, with no hours
    /// toward it, they only heard of it from them in talk (slice B19).
    Taught(PermanentId),
    /// They found it themselves.
    Found,
    /// The observer introduced it (the god tool).
    Observer,
    /// They saw its work done in this settlement, not their own, or bought what was made with it
    /// there or at home (M5b slice AR; slice B19): awareness only, never knowing (research 07-02
    /// §1.2).
    Seen(PermanentId),
    /// They read it in a record this person wrote (M10c slice EC; ADR-0035 §6).
    Read(PermanentId),
}

impl KnowSource {
    /// Its number in saves.
    pub fn code(self) -> u8 {
        match self {
            KnowSource::Founder => 0,
            KnowSource::Upbringing(_) => 1,
            KnowSource::Taught(_) => 2,
            KnowSource::Found => 3,
            KnowSource::Observer => 4,
            KnowSource::Seen(_) => 5,
            KnowSource::Read(_) => 6,
        }
    }

    /// The settlement it was seen in, if it was.
    pub fn settlement(self) -> Option<PermanentId> {
        match self {
            KnowSource::Seen(s) => Some(s),
            _ => None,
        }
    }

    /// The id saved with it: the person it came from, or the settlement it was seen in.
    pub fn saved_id(self) -> Option<PermanentId> {
        self.person().or(self.settlement())
    }

    /// The person it came from, if any.
    pub fn person(self) -> Option<PermanentId> {
        match self {
            KnowSource::Upbringing(p) | KnowSource::Taught(p) | KnowSource::Read(p) => Some(p),
            _ => None,
        }
    }

    /// The source with number `code` and saved id `person` (the person it came from, or the
    /// settlement it was seen in; a missing one reads as a founder's knowledge).
    pub fn from_code(code: u8, person: Option<PermanentId>) -> KnowSource {
        match (code, person) {
            (1, Some(p)) => KnowSource::Upbringing(p),
            (2, Some(p)) => KnowSource::Taught(p),
            (3, _) => KnowSource::Found,
            (4, _) => KnowSource::Observer,
            (5, Some(s)) => KnowSource::Seen(s),
            (6, Some(p)) => KnowSource::Read(p),
            _ => KnowSource::Founder,
        }
    }
}

/// What a person knows of one technique (ADR-0008 §2): known, being learnt (hours toward its
/// `learn_h`), or only heard of (no hours).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Know {
    /// The technique, by index in the catalog's techniques.
    pub technique: u16,
    /// They know it: they can do its work and teach it.
    pub known: bool,
    /// Hours of work done beside someone who knew it, while learning it.
    pub hours: f32,
    /// When they came to know it; while not yet known, when they first heard of it.
    pub since: SimTime,
    /// How it came to them.
    pub source: KnowSource,
    /// When they last did its work (`since` if never).
    pub used: SimTime,
}

impl Person {
    /// Age in years at `t`.
    pub fn age_years(&self, t: SimTime) -> f64 {
        (t.minutes() - self.born.minutes()) as f64 / civ_core::time::MINUTES_PER_YEAR as f64
    }

    /// Where the person is at time `t` (fractional minutes since the calendar origin).
    pub fn position_at(&self, t: f64) -> (f32, f32) {
        match &self.trip {
            Some(trip) => trip.position_at(t),
            None => self.pos,
        }
    }

    /// Level of skill `skill`, 0–1 (0 if never practised).
    pub fn skill(&self, skill: usize) -> f64 {
        self.skills
            .iter()
            .find(|(s, _)| usize::from(*s) == skill)
            .map_or(0.0, |(_, l)| f64::from(*l))
    }

    /// Sets the level of skill `skill`, keeping the list sorted by skill.
    pub fn set_skill(&mut self, skill: usize, level: f64) {
        let level = level.clamp(0.0, 1.0) as f32;
        match self
            .skills
            .binary_search_by_key(&(skill as u16), |(s, _)| *s)
        {
            Ok(i) => self.skills[i].1 = level,
            Err(i) => self.skills.insert(i, (skill as u16, level)),
        }
    }

    /// What they know of technique `t`, if anything.
    pub fn know(&self, t: usize) -> Option<&Know> {
        self.knows
            .binary_search_by_key(&(t as u16), |k| k.technique)
            .ok()
            .map(|i| &self.knows[i])
    }

    /// Whether they know technique `t`: can do its work and teach it.
    pub fn knows(&self, t: usize) -> bool {
        self.know(t).is_some_and(|k| k.known)
    }

    fn know_entry(&mut self, t: usize, now: SimTime, source: KnowSource) -> &mut Know {
        let i = match self
            .knows
            .binary_search_by_key(&(t as u16), |k| k.technique)
        {
            Ok(i) => i,
            Err(i) => {
                self.knows.insert(
                    i,
                    Know {
                        technique: t as u16,
                        known: false,
                        hours: 0.0,
                        since: now,
                        source,
                        used: now,
                    },
                );
                i
            }
        };
        &mut self.knows[i]
    }

    /// They come to know technique `t` (if they did not already), from `source`. Returns whether
    /// it is new to them.
    pub fn come_to_know(&mut self, t: usize, source: KnowSource, now: SimTime) -> bool {
        let k = self.know_entry(t, now, source);
        if k.known {
            return false;
        }
        k.known = true;
        k.since = now;
        k.used = now;
        k.source = source;
        true
    }

    /// They hear of technique `t` (ADR-0008 §2's awareness), unless they already know of it.
    pub fn hear_of(&mut self, t: usize, source: KnowSource, now: SimTime) {
        self.know_entry(t, now, source);
    }

    /// `hours` of work beside `teacher` on technique `t`, which takes `learn_h` to learn. Returns
    /// whether they now know it.
    pub fn learn(
        &mut self,
        t: usize,
        hours: f64,
        teacher: PermanentId,
        learn_h: f64,
        now: SimTime,
    ) -> bool {
        self.learn_from(t, hours, KnowSource::Taught(teacher), learn_h, now)
    }

    /// `hours` toward technique `t` from `source` (a teacher, or a record read), which takes
    /// `learn_h` to learn. Returns whether they now know it.
    pub fn learn_from(
        &mut self,
        t: usize,
        hours: f64,
        source: KnowSource,
        learn_h: f64,
        now: SimTime,
    ) -> bool {
        let k = self.know_entry(t, now, source);
        if k.known {
            return false;
        }
        k.hours += hours.max(0.0) as f32;
        k.source = source;
        if f64::from(k.hours) + 1e-6 >= learn_h {
            k.known = true;
            k.since = now;
            k.used = now;
            return true;
        }
        false
    }

    /// They did the work of technique `t`, which they know.
    pub fn practised(&mut self, t: usize, now: SimTime) {
        if let Ok(i) = self
            .knows
            .binary_search_by_key(&(t as u16), |k| k.technique)
            && self.knows[i].known
        {
            self.knows[i].used = now;
        }
    }

    /// Keeps a receipt, dropping the oldest past [`RECEIPT_RING`].
    pub fn push_receipt(&mut self, mut receipt: Receipt) {
        if self.receipts.len() == RECEIPT_RING {
            self.receipts.pop_front();
        }
        // Kept for days: no room beyond what it holds (M9b slice DJ).
        receipt.others.shrink_to_fit();
        receipt.excluded.shrink_to_fit();
        self.receipts.push_back(receipt);
    }

    /// Lets go the receipts of choices made before `before`, and the room they took. They are
    /// kept oldest first, so where the oldest is recent this is one look.
    pub fn forget_receipts(&mut self, before: SimTime) {
        let old = self.receipts.iter().take_while(|r| r.at < before).count();
        if old > 0 {
            self.receipts.drain(..old);
            self.receipts.shrink_to_fit();
        }
    }
}

/// What a household has seen of a place where a resource is gathered: the return of the hours
/// worked there, weighted by how recent they were (see [`KnownPatch::belief`]); for a stock that
/// only falls, scaled to what the place gave as it was last left ([`KnownPatch::saw_left`];
/// ADR-0043 §1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KnownPatch {
    /// The land resource, by index in the land parameters.
    pub resource: u16,
    /// The place: the centre patch of the block a trip works.
    pub patch: u32,
    /// Mean return of the remembered hours, units of the resource per person-hour; for a stock
    /// that only falls, scaled to what the place would give as it was last left.
    pub rate: f32,
    /// Hours of work behind `rate`, as of `seen_day`.
    pub hours: f32,
    /// Day of the last visit.
    pub seen_day: i64,
}

impl KnownPatch {
    /// The weight of what was seen, in hours, on `day`: evidence fades over the time the resource
    /// takes to renew, since the place will have changed by then.
    pub fn weight(&self, day: i64, renewal_days: f64) -> f64 {
        let age = (day - self.seen_day).max(0) as f64;
        f64::from(self.hours) * (-age / renewal_days.max(1.0)).exp()
    }

    /// The expected return on `day`, units per person-hour, from what was seen and what land of
    /// its kind is expected to give (`prior`). The expectation counts as one unit of the
    /// resource's worth of evidence (a gamma prior on a rate): a hunt that finds nothing says
    /// little about a place where kills are rare, while a stripped patch of plants, measured in
    /// kilograms, says a lot.
    pub fn belief(&self, prior: f64, day: i64, renewal_days: f64) -> f64 {
        let w = self.weight(day, renewal_days);
        let prior_hours = 1.0 / prior.max(1e-6);
        (1.0 + f64::from(self.rate) * w) / (prior_hours + w)
    }

    /// For a stock that only falls (ADR-0043 §1): `units` were gathered in `hours` on `day`, and as
    /// many hours more there would have given `left_units`. The visit is added to what was seen,
    /// and the whole is then scaled down by how much less the place now gives than it gave this
    /// visit, since every earlier sight was of a place since emptied by as much as was taken; a
    /// place worked out is believed worked out, while one barely touched is believed as before
    /// (research 03-08 §1.2: a patch is judged by what it gives as it is left, not by its mean).
    pub fn saw_left(&mut self, units: f64, left_units: f64, hours: f64, day: i64) {
        self.observe(units, hours, day, f64::INFINITY);
        let left = if units > 0.0 {
            (left_units.max(0.0) / units).min(1.0)
        } else {
            0.0
        };
        self.rate = (f64::from(self.rate) * left) as f32;
    }

    /// Adds `units` gathered in `hours` on `day` to what was seen.
    pub fn observe(&mut self, units: f64, hours: f64, day: i64, renewal_days: f64) {
        let w = self.weight(day, renewal_days);
        let total = w + hours.max(0.0);
        if total > 0.0 {
            self.rate = ((f64::from(self.rate) * w + units.max(0.0)) / total) as f32;
        }
        self.hours = total as f32;
        self.seen_day = day;
    }
}

/// What became of goods: one kind of flow in or out of a household's stores (ADR-0006 §3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Flow {
    /// Brought into the world: a founding or sent family's provisions, seed and tools.
    Brought,
    /// Gathered from the land, or harvested.
    Got,
    /// Made by a recipe.
    Made,
    /// Put into a recipe.
    Used,
    /// Eaten.
    Eaten,
    /// Spoiled in store.
    Spoiled,
    /// Burned for warmth and cooking.
    Burned,
    /// Worn away by use (tools).
    Worn,
    /// Built into a building.
    Built,
    /// Sown as seed.
    Sown,
    /// Taken out of the world by a household that left.
    Departed,
    /// Received from another household (ADR-0006 §3: a transfer, by any channel).
    Received,
    /// Given to another household.
    Given,
    /// Lost to fire (M6b slice BC; ADR-0022 §5), and later flood or storm.
    Lost,
    /// Left behind by a household that moved or left the map with more than it could carry
    /// (the giving-up brief §3.4, §9.4(a)).
    Abandoned,
}

impl Flow {
    /// Every kind, in a fixed order.
    pub const ALL: [Flow; 15] = [
        Flow::Brought,
        Flow::Got,
        Flow::Made,
        Flow::Used,
        Flow::Eaten,
        Flow::Spoiled,
        Flow::Burned,
        Flow::Worn,
        Flow::Built,
        Flow::Sown,
        Flow::Departed,
        Flow::Received,
        Flow::Given,
        Flow::Lost,
        Flow::Abandoned,
    ];

    /// Whether goods of this kind of flow enter stores (rather than leave them).
    pub fn enters(self) -> bool {
        matches!(
            self,
            Flow::Brought | Flow::Got | Flow::Made | Flow::Received
        )
    }
}

/// What was counted of one good as one kind of flow.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Moved {
    flow: Flow,
    good: u32,
    amount: f64,
}

/// Amounts of each good by kind of flow since the counters began: for the conservation check
/// and reports. Counters, not world state: never saved.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Flows {
    /// Only what moved, by kind and then good: a household moves few goods in few ways, and a
    /// place for every good in every kind was several kilobytes of noughts. One that comes back
    /// to nought is let go, so counters with the same amounts are equal.
    moved: Vec<Moved>,
    /// Set on the counters of a copy made without them ([`Household::copy_without_flows`]),
    /// which nothing may read: checked under debug assertions.
    #[cfg(debug_assertions)]
    left_out: bool,
}

impl Flows {
    /// No counters, in a copy that leaves them out: reading them is a mistake.
    fn left_out() -> Flows {
        Flows {
            moved: Vec::new(),
            #[cfg(debug_assertions)]
            left_out: true,
        }
    }

    /// Bytes they hold ([`civ_core::heap`]).
    pub fn heap_bytes(&self) -> usize {
        civ_core::heap::list(&self.moved)
    }

    /// Where good `good` counted as `flow` is in the list, or where it would go.
    fn place(&self, flow: Flow, good: usize) -> Result<usize, usize> {
        self.moved
            .binary_search_by_key(&(flow, good), |m| (m.flow, m.good as usize))
    }

    /// Counts `amount` of good `good` as `flow`.
    pub fn add(&mut self, flow: Flow, good: usize, amount: f64) {
        if amount == 0.0 || !amount.is_finite() {
            return;
        }
        match self.place(flow, good) {
            Ok(k) => {
                self.moved[k].amount += amount;
                if self.moved[k].amount == 0.0 {
                    self.moved.remove(k);
                }
            }
            Err(k) => self.moved.insert(
                k,
                Moved {
                    flow,
                    good: good as u32,
                    amount,
                },
            ),
        }
    }

    /// Counts every positive change from `before` to `after` as `up` and every negative one as
    /// `down`.
    pub fn add_changes(&mut self, before: &[f64], after: &[f64], up: Flow, down: Flow) {
        for (g, (b, a)) in before.iter().zip(after).enumerate() {
            let d = a - b;
            if d > 0.0 {
                self.add(up, g, d);
            } else if d < 0.0 {
                self.add(down, g, -d);
            }
        }
    }

    /// The amount of good `good` counted as `flow`.
    pub fn get(&self, flow: Flow, good: usize) -> f64 {
        #[cfg(debug_assertions)]
        assert!(
            !self.left_out,
            "a household copied without its flows read them"
        );
        self.place(flow, good).map_or(0.0, |k| self.moved[k].amount)
    }

    /// Adds another set of counters to these.
    pub fn absorb(&mut self, other: &Flows) {
        #[cfg(debug_assertions)]
        assert!(
            !other.left_out,
            "a household copied without its flows read them"
        );
        // Kinds in order, and the goods of each.
        for m in &other.moved {
            self.add(m.flow, m.good as usize, m.amount);
        }
    }

    /// Everything counted for good `good`, in and out: the scale its balance is checked against.
    pub fn turnover(&self, good: usize) -> f64 {
        Flow::ALL.iter().map(|&f| self.get(f, good).abs()).sum()
    }

    /// The net amount of good `good` that has entered stores: what entered less what left.
    pub fn net(&self, good: usize) -> f64 {
        Flow::ALL
            .iter()
            .map(|&f| {
                let v = self.get(f, good);
                if f.enters() { v } else { -v }
            })
            .sum()
    }
}

/// A batch a household started that runs unattended for its recipe's `elapsed_days` (M10a slice
/// DP, ADR-0033 §2): its inputs were taken when it was started; its outputs are given when someone
/// of the household opens it, on a session of the same recipe once `ends_day` is reached.
#[derive(Clone, Debug, PartialEq)]
pub struct Batch {
    /// The recipe, by index in the catalog's recipes.
    pub recipe: usize,
    /// Units started.
    pub units: f64,
    /// Worth of the tools it makes, in standard tools each (1 for other goods).
    pub quality: f64,
    /// The first day it may be opened.
    pub ends_day: i64,
}

/// People who live and eat together.
#[derive(Clone, Debug, PartialEq)]
pub struct Household {
    /// Permanent id.
    pub id: PermanentId,
    /// Members, oldest first.
    pub members: Vec<PermanentId>,
    /// Where they sleep and keep their store, metres.
    pub home: (f32, f32),
    /// Their settlement.
    pub settlement: Option<PermanentId>,
    /// Goods in store at `stores_at`, kilograms, by index in the catalog's goods.
    pub stores: Vec<f64>,
    /// When stores were last brought up to date (spoilage and firewood burned).
    pub stores_at: SimTime,
    /// Firewood by heat its hearth has yet to burn less (§8 20, eleventh; research 08-23 §4,
    /// 08-24): the wood of the dishes it skipped while short of fuel, which the daily burn holds,
    /// taken off what the hearth burns next. Saved.
    pub fuel_credit_kg: f64,
    /// Water in store at `water_at`, litres.
    pub water_l: f64,
    /// When water was last brought up to date.
    pub water_at: SimTime,
    /// Litres each of its people uses a day, set by the walk to the water they last fetched
    /// (M6a slice AY, ADR-0021 §1); 0 until then, which uses the profile's
    /// `water_l_per_person_day`.
    pub water_use_l: f64,
    /// Minutes of the walk from home to the water its people last fetched, one way (M6a slice
    /// BA, step four): how far they walk for water, as they walked it; 0 until they fetch.
    pub water_walk_min: f32,
    /// Patches they have gathered in, and what they found.
    pub known: Vec<KnownPatch>,
    /// Their stores are under a roof: goods that keep better there spoil at their sheltered rates,
    /// as far as `keeping` has room for them. Derived from their buildings (not saved); stores are
    /// settled whenever it changes.
    pub sheltered: bool,
    /// Room for their goods under their roofs (ADR-0009 §5). Derived from their buildings with
    /// `sheltered`.
    pub keeping: Keeping,
    /// What became of their goods since the counters began (not saved).
    pub flows: Flows,
    /// What they offer for sale, and on what terms (slice I).
    pub offers: Vec<crate::market::Offer>,
    /// The way they would build: roof pitch, eaves and overhang (M3b slice R).
    pub taste: crate::params::Taste,
    /// The building that moved their taste most at its last review, which their next building
    /// follows (M3b slice R).
    pub admired: Option<PermanentId>,
    /// Their midden (M3c slice V).
    pub midden: Midden,
    /// Memory of the deepest floodwaters observed at home and at fields (M6b slice BF).
    pub flood_memory: FloodMemory,
    /// What floods cost the household itself, as it saw: its stores spoiled where water stood in
    /// its buildings and its sown fields lost under water (M6b slice BG), oldest first, kept for
    /// the years its people remember.
    pub flood_losses: Vec<FloodLoss>,
    /// What each hour of digging its ditch is worth to the household, hours a year of the grain
    /// the water would bring its field (M6b slice BG), or, for a mill's headrace, hours over the
    /// mill's years, which its choice is made by (slice B29): as it reckoned when it chose to dig.
    pub ditch_worth: f32,
    /// Buildings the household lost to fire or its people saw burn (M6b slice BH), oldest first,
    /// kept for the years its people remember.
    pub fire_losses: Vec<FireLoss>,
    /// Buildings of its settlement its people heard gave way (M6b slice BH), oldest first, kept
    /// for the years its people remember.
    pub gave_way: Vec<GaveWay>,
    /// Batches it has started that run unattended (a charcoal burn; M10a slice DP, ADR-0033 §2),
    /// oldest first: their inputs were taken when started, their outputs come when opened.
    pub batches: Vec<Batch>,
    /// When it last weighed a mill of its own and what it wanted of it (M10a slice DR; slice B29);
    /// none until its first. Told on its page; nothing is decided by it.
    pub mill_seen: Option<MillSeen>,
    /// What its life went to this season and last (slice B06).
    pub tallies: crate::tallies::Tallies,
}

/// A household's last weighing of a mill of its own (M10a slice DR; slice B29): the day, and the
/// kilograms a year it wanted of what the wheel would make, 0 where it did not come to that. (Until
/// B29 the kilograms were all it had ever made of it.)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MillSeen {
    pub day: i64,
    pub kg: f64,
}

/// A building of a household's settlement that gave way, as its people heard it told (M6b slice
/// BH; ADR-0022 §12): its walls, and the work putting it right would take.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GaveWay {
    /// The day it gave way.
    pub day: i64,
    /// The building.
    pub building: PermanentId,
    /// Whether it was the household's own.
    pub own: bool,
    /// The kind of its walls (0 wattle and daub, 1 rubble, 2 mud brick, 3 fired brick).
    pub wall_kind: u8,
    /// The work putting it right would take, hours.
    pub hours: f32,
    /// Its storeys (M8d slice DB).
    pub storeys: u8,
    /// Whether its mass walls were tied at each floor (M8d slice DB).
    pub tied: bool,
}

/// A building a household lost to fire, or that its people saw burn (M6b slice BH; ADR-0022
/// §12): what they saw it cost, as the work putting it right would take.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FireLoss {
    /// The day the fire burnt out.
    pub day: i64,
    /// The building.
    pub building: PermanentId,
    /// Whether it was the household's own.
    pub own: bool,
    /// Whether its roof was of a kind that burns.
    pub burnable: bool,
    /// The work putting it right would take, hours: building it again if it fell, else mending
    /// what the fire took.
    pub hours: f32,
}

/// One day's loss to a flood at one place of a household's own (M6b slice BG): what it saw the
/// water take there. The place and the depth say where a bank would have to keep water out, and
/// how high; the food and the work lost say what keeping it out would have been worth.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FloodLoss {
    /// The day.
    pub day: i64,
    /// The cell the water stood in: a building's or a field's middle.
    pub cell: u32,
    /// How deep the water stood there, cm.
    pub depth_cm: u16,
    /// The food lost, kcal: stores spoiled, or the seed a lost crop was sown with.
    pub kcal: f32,
    /// The work lost, hours: a lost crop's preparing, sowing and tending.
    pub hours: f32,
}

impl Household {
    /// A copy of the household without its flow counters, which much of a copy's cost is and
    /// which nothing reads of a copy (a decision's own; an exact cut, ADR-0028 §1). Reading the
    /// copy's counters panics under debug assertions.
    pub(crate) fn copy_without_flows(&mut self) -> Household {
        let flows = std::mem::replace(&mut self.flows, Flows::left_out());
        let copy = self.clone();
        self.flows = flows;
        copy
    }

    /// Remembers a loss to a flood (M6b slice BG): one record a day and place, the deeper water
    /// and the losses summed.
    pub fn remember_flood_loss(&mut self, loss: FloodLoss) {
        if let Some(l) = self
            .flood_losses
            .iter_mut()
            .rev()
            .take_while(|l| l.day == loss.day)
            .find(|l| l.cell == loss.cell)
        {
            l.depth_cm = l.depth_cm.max(loss.depth_cm);
            l.kcal += loss.kcal;
            l.hours += loss.hours;
            return;
        }
        self.flood_losses.push(loss);
    }

    /// Forgets losses older than `days` before `today`.
    pub fn forget_flood_losses(&mut self, today: i64, days: i64) {
        self.flood_losses.retain(|l| today - l.day <= days);
    }

    /// Remembers a building lost to fire or seen burn (M6b slice BH): one record a building and
    /// day, its own loss kept over one only seen.
    pub fn remember_fire_loss(&mut self, loss: FireLoss) {
        if let Some(l) = self
            .fire_losses
            .iter_mut()
            .find(|l| l.day == loss.day && l.building == loss.building)
        {
            l.own |= loss.own;
            l.hours = l.hours.max(loss.hours);
            return;
        }
        self.fire_losses.push(loss);
    }

    /// Forgets fire losses, and buildings heard to have given way, older than `days` before
    /// `today`.
    pub fn forget_fire_losses(&mut self, today: i64, days: i64) {
        self.fire_losses.retain(|l| today - l.day <= days);
        self.gave_way.retain(|l| today - l.day <= days);
    }

    /// Remembers a building that gave way (M6b slice BH): one record a building and day.
    pub fn remember_gave_way(&mut self, seen: GaveWay) {
        if let Some(l) = self
            .gave_way
            .iter_mut()
            .find(|l| l.day == seen.day && l.building == seen.building)
        {
            l.own |= seen.own;
            l.hours = l.hours.max(seen.hours);
            return;
        }
        self.gave_way.push(seen);
    }
}

/// A household's memory of floodwaters at its home and fields (M6b slice BF).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FloodMemory {
    /// Deepest floodwater witnessed at home, cm.
    pub home_depth_cm: u16,
    /// Deepest floodwater witnessed at its fields, cm.
    pub field_depth_cm: u16,
    /// Day when this deepest water was observed.
    pub day: i64,
}

impl FloodMemory {
    /// Remember a flood event at home or fields.
    pub fn remember(&mut self, home_cm: u16, field_cm: u16, day: i64) {
        if home_cm > self.home_depth_cm {
            self.home_depth_cm = home_cm;
            self.day = day;
        }
        if field_cm > self.field_depth_cm {
            self.field_depth_cm = field_cm;
            self.day = day;
        }
    }

    /// Faded memory over time: memory fades with half-life (e.g. 5 years = 1825 days).
    pub fn faded_home_depth(&self, current_day: i64, half_life_days: f64) -> f64 {
        if self.home_depth_cm == 0 || half_life_days <= 0.0 {
            return 0.0;
        }
        let elapsed = (current_day - self.day).max(0) as f64;
        let factor = (-elapsed * std::f64::consts::LN_2 / half_life_days).exp();
        (self.home_depth_cm as f64) * factor
    }
}

/// A household's midden beside its home: the heap of ash, food waste, sweepings and dung (research
/// 12-02 §3: early farming middens mixed domestic waste, ash and fecal material), kilograms as it
/// stood at `at` ([`crate::params::MiddenParams::after`] brings it up to date), and the ash of what
/// its hearth burned (ADR-0038 §2), and what was thrown on it whole: the discards, by good
/// (ADR-0044 §1).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Midden {
    /// Kilograms in the heap's decaying share: what dungs a field and what wastes at its
    /// half-life.
    pub kg: f64,
    /// Kilograms of ash from the hearth's fuel (ADR-0038 §2): inert, it never decays, is not dung
    /// and carries nothing to the water. It lies wherever the heap lies.
    pub ash_kg: f64,
    /// When it was last brought up to date.
    pub at: SimTime,
    /// The day it was last carried away from the water under a law clearing middens, -1 never
    /// (M10c slice EE, third part).
    pub carried: i64,
    /// Where it was carried, metres.
    pub site: (f32, f32),
    /// The day it was last carried to a tip under a law carrying refuse to one, -1 never (M11f,
    /// second part; ADR-0038 §3): what was in it then went to the tip.
    pub tipped: i64,
    /// What was thrown on it whole (ADR-0044 §1): kilograms by good index, sorted by good, none
    /// at zero. Inert like the ash: it never decays, is not dung and carries nothing to the water,
    /// and it lies wherever the heap lies.
    pub discards: Vec<(u16, f64)>,
}

impl Midden {
    /// An empty heap begun at `t`.
    pub fn begun(t: SimTime) -> Midden {
        Midden {
            kg: 0.0,
            ash_kg: 0.0,
            at: t,
            carried: -1,
            site: (0.0, 0.0),
            tipped: -1,
            discards: Vec::new(),
        }
    }

    /// Throws `kg` of good `good` on the heap whole (ADR-0044 §1).
    pub fn discard(&mut self, good: usize, kg: f64) {
        add_discard(&mut self.discards, good, kg);
    }

    /// Kilograms of the heap that never decay: its ash and its discards.
    pub fn inert_kg(&self) -> f64 {
        self.ash_kg + discards_kg(&self.discards)
    }

    /// The heap at `t` for `members` people.
    pub fn at_time(&self, t: SimTime, members: usize, params: &crate::params::MiddenParams) -> f64 {
        let days = (t.minutes() - self.at.minutes()).max(0) as f64 / MINUTES_PER_DAY as f64;
        params.after(self.kg, members, days)
    }

    /// Brings the heap up to `t` for `members` people.
    pub fn settle(&mut self, t: SimTime, members: usize, params: &crate::params::MiddenParams) {
        if t > self.at {
            self.kg = self.at_time(t, members, params);
            self.at = t;
        }
    }
}

/// Adds `kg` of good `good` to a list of discards kept by good, sorted, none at zero (ADR-0044
/// §1): a heap's or a tip's.
pub fn add_discard(list: &mut Vec<(u16, f64)>, good: usize, kg: f64) {
    let Ok(g) = u16::try_from(good) else {
        return;
    };
    if !(kg.is_finite() && kg > 0.0) {
        return;
    }
    match list.binary_search_by_key(&g, |&(x, _)| x) {
        Ok(i) => list[i].1 += kg,
        Err(i) => list.insert(i, (g, kg)),
    }
}

/// Takes up to `kg` of good `good` out of a list of discards (ADR-0044 §2: what is picked out of a
/// heap or a tip), none left at zero: the kilograms taken.
pub fn take_discard(list: &mut Vec<(u16, f64)>, good: usize, kg: f64) -> f64 {
    let Ok(g) = u16::try_from(good) else {
        return 0.0;
    };
    let Ok(i) = list.binary_search_by_key(&g, |&(x, _)| x) else {
        return 0.0;
    };
    let taken = kg.max(0.0).min(list[i].1);
    list[i].1 -= taken;
    if list[i].1 <= 0.0 {
        list.remove(i);
    }
    taken
}

/// Kilograms of good `good` in a list of discards.
pub fn discard_of(list: &[(u16, f64)], good: usize) -> f64 {
    u16::try_from(good).map_or(0.0, |g| {
        list.binary_search_by_key(&g, |&(x, _)| x)
            .map_or(0.0, |i| list[i].1)
    })
}

/// Kilograms of a list of discards, all goods together.
pub fn discards_kg(list: &[(u16, f64)]) -> f64 {
    list.iter().map(|&(_, kg)| kg).sum()
}

/// Takes share `share` (0-1) of a list of discards out of it, good by good, and returns what was
/// taken: all of each at a share of 1 (ADR-0044 §1).
pub fn take_discards(list: &mut Vec<(u16, f64)>, share: f64) -> Vec<(u16, f64)> {
    let share = share.clamp(0.0, 1.0);
    if share >= 1.0 {
        return std::mem::take(list);
    }
    let mut taken: Vec<(u16, f64)> = Vec::with_capacity(list.len());
    for x in list.iter_mut() {
        let t = x.1 * share;
        x.1 -= t;
        taken.push((x.0, t));
    }
    list.retain(|&(_, kg)| kg > 0.0);
    taken.retain(|&(_, kg)| kg > 0.0);
    taken
}

/// Room for a household's goods under its roofs (ADR-0009 §5), from its roofed buildings: on
/// raised stores' floors, and in lofts and on other floors. Goods that keep better under a roof
/// fill it, those gaining most first (the most loss a day avoided per kilogram); the rest lie in
/// the open. Derived whenever its buildings change, and never saved.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Keeping {
    /// Kilograms raised stores' floors hold.
    pub raised_kg: f64,
    /// Kilograms lofts and other floors under a roof hold.
    pub roofed_kg: f64,
    /// How many times as long goods keep on a raised store's floor as elsewhere under a roof.
    pub raised_factor: f64,
}

impl Keeping {
    /// Room for nothing yet, keeping on a raised floor `raised_factor` times as long as elsewhere.
    pub fn empty(raised_factor: f64) -> Keeping {
        Keeping {
            raised_kg: 0.0,
            roofed_kg: 0.0,
            raised_factor,
        }
    }

    /// Room for everything: a roof as it was before storage had a capacity (a building whose
    /// program has left the content).
    pub const UNBOUNDED: Keeping = Keeping {
        raised_kg: 0.0,
        roofed_kg: f64::INFINITY,
        raised_factor: 1.0,
    };

    /// This keeping with `stores`' own pots (M3b slice Q): each store good held keeps its
    /// `keeps_kg` of what lies in lofts and on floors under a roof as a raised floor does. Pots
    /// stand in the room they keep, so they add none: what lies in the open stays there.
    pub fn with_stores(&self, stores: &[f64], goods: &[GoodDef]) -> Keeping {
        let pots: f64 = goods
            .iter()
            .zip(stores)
            // What is not held is passed over before its good is read, here and below: most of
            // the catalogue is not, and nothing of it is still nothing (an exact cut, ADR-0028 §1).
            .filter(|&(_, &n)| n != 0.0)
            .filter_map(|(g, &n)| g.store.as_ref().map(|s| n.max(0.0) * s.keeps_kg))
            .sum();
        self.with_pots(pots)
    }

    /// This keeping with pots that keep `pots` kilograms ([`Keeping::with_stores`]).
    fn with_pots(&self, pots: f64) -> Keeping {
        let kept = pots.min(self.roofed_kg.max(0.0));
        Keeping {
            raised_kg: self.raised_kg + kept,
            roofed_kg: self.roofed_kg - kept,
            ..*self
        }
    }

    /// For each good, the shares of `stores` kept on raised floors and elsewhere under a roof;
    /// the rest lies in the open. Only goods with a sheltered half-life take room.
    pub fn shares(&self, stores: &[f64], goods: &[GoodDef]) -> Vec<(f64, f64)> {
        let mut out = vec![(0.0, 0.0); goods.len()];
        let rate = |h: f64| {
            if h > 0.0 {
                std::f64::consts::LN_2 / h
            } else {
                0.0
            }
        };
        let gain =
            |g: usize| rate(goods[g].half_life_days) - rate(goods[g].sheltered_half_life_days);
        let mut order: Vec<usize> = (0..goods.len())
            .filter(|&g| {
                stores.get(g).is_some_and(|&kg| kg > 0.0) && goods[g].sheltered_half_life_days > 0.0
            })
            .collect();
        order.sort_by(|&a, &b| gain(b).total_cmp(&gain(a)).then(a.cmp(&b)));
        let (mut raised, mut roofed) = (self.raised_kg.max(0.0), self.roofed_kg.max(0.0));
        for g in order {
            let kg = stores[g];
            let r = kg.min(raised);
            raised -= r;
            let s = (kg - r).min(roofed);
            roofed -= s;
            out[g] = (r / kg, s / kg);
        }
        out
    }

    /// Where `stores`' goods lie under a roof, by kind of room (`room` kilograms: raised floors,
    /// lofts, other floors; [`civ_grammar::storage`]): raised floors fill first, then lofts, then
    /// other floors, with the goods that gain most from a roof first, as [`Keeping::shares`]
    /// keeps them. Kilograms of each good in each kind; what does not fit lies in the open.
    pub fn fill(stores: &[f64], goods: &[GoodDef], room: [f64; 3]) -> [Vec<f64>; 3] {
        let mut out = [
            vec![0.0; goods.len()],
            vec![0.0; goods.len()],
            vec![0.0; goods.len()],
        ];
        let rate = |h: f64| {
            if h > 0.0 {
                std::f64::consts::LN_2 / h
            } else {
                0.0
            }
        };
        let gain =
            |g: usize| rate(goods[g].half_life_days) - rate(goods[g].sheltered_half_life_days);
        let mut order: Vec<usize> = (0..goods.len())
            .filter(|&g| {
                goods[g].sheltered_half_life_days > 0.0 && stores.get(g).is_some_and(|&kg| kg > 0.0)
            })
            .collect();
        order.sort_by(|&a, &b| gain(b).total_cmp(&gain(a)).then(a.cmp(&b)));
        let mut left = room.map(|r| r.max(0.0));
        for g in order {
            let mut kg = stores[g];
            for (kind, room) in left.iter_mut().enumerate() {
                let put = kg.min(*room);
                *room -= put;
                kg -= put;
                out[kind][g] = put;
            }
        }
        out
    }

    /// Whether `stores` fit under the roof as before storage had a capacity: no raised floor,
    /// and room elsewhere for all that keeps better there.
    fn holds_all(&self, stores: &[f64], goods: &[GoodDef]) -> bool {
        self.raised_kg <= 0.0
            && stores
                .iter()
                .zip(goods)
                .filter(|&(&kg, g)| kg != 0.0 && g.sheltered_half_life_days > 0.0)
                .map(|(kg, _)| kg.max(0.0))
                .sum::<f64>()
                <= self.roofed_kg
    }
}

/// What of the goods' list the food in a household's stores depends on, picked out once: reading
/// every household's food at each snapshot need not go through every good of every household
/// ([`Household::stock_kcal_at`]).
#[derive(Clone, Debug, Default)]
pub struct FoodLook {
    /// Each food [`stock_kcal`] counts: its index, kcal a kilogram, and half-lives in the open
    /// and under a roof.
    foods: Vec<(usize, f64, f64, f64)>,
    /// Each good that keeps others (a pot), and the kilograms one keeps.
    pots: Vec<(usize, f64)>,
    /// The goods that keep better under a roof.
    roofed: Vec<usize>,
    /// No food is held in a holder with a room of its own ([`crate::make::keep_to_holders`]).
    plain: bool,
}

impl FoodLook {
    /// What `goods` say of food and its keeping.
    pub fn of(goods: &[GoodDef]) -> FoodLook {
        let counts = |g: &GoodDef| g.purpose == GoodUse::Food && !g.kept_back();
        FoodLook {
            foods: goods
                .iter()
                .enumerate()
                .filter(|(_, g)| counts(g))
                .map(|(i, g)| {
                    (
                        i,
                        g.kcal_per_kg,
                        g.half_life_days,
                        g.sheltered_half_life_days,
                    )
                })
                .collect(),
            pots: goods
                .iter()
                .enumerate()
                .filter_map(|(i, g)| g.store.as_ref().map(|s| (i, s.keeps_kg)))
                .collect(),
            roofed: goods
                .iter()
                .enumerate()
                .filter(|(_, g)| g.sheltered_half_life_days > 0.0)
                .map(|(i, _)| i)
                .collect(),
            plain: !goods.iter().any(|g| {
                g.holder
                    .and_then(|h| h.good)
                    .and_then(|held| goods.get(held))
                    .is_some_and(counts)
            }),
        }
    }
}

impl Household {
    /// The food energy of the stores at `t`, kcal: [`stock_kcal`] of
    /// [`Household::stores_by_hearth`], to the bit, reading only the goods it depends on (`look`,
    /// of the same `goods`). What the hearth burns is no food.
    pub fn stock_kcal_at(
        &self,
        t: SimTime,
        goods: &[GoodDef],
        look: &FoodLook,
        hearth: &dyn HearthBurn,
    ) -> f64 {
        let whole = || stock_kcal(&self.stores_by_hearth(t, goods, hearth), goods);
        let (t0, t1) = (self.stores_at.minutes(), t.minutes());
        if t1 <= t0 || !look.plain {
            return whole();
        }
        let days = (t1 - t0) as f64 / MINUTES_PER_DAY as f64;
        let held = |i: usize| self.stores.get(i).copied().unwrap_or(0.0);
        let pots = look.pots.iter().map(|&(i, kg)| held(i).max(0.0) * kg).sum();
        let keeping = self.keeping.with_pots(pots);
        let holds_all = || {
            keeping.raised_kg <= 0.0
                && look.roofed.iter().map(|&i| held(i).max(0.0)).sum::<f64>() <= keeping.roofed_kg
        };
        let shares = (self.sheltered && !holds_all()).then(|| keeping.shares(&self.stores, goods));
        let left = |half_life: f64| {
            if half_life > 0.0 {
                0.5f64.powf(days / half_life)
            } else {
                1.0
            }
        };
        let kcal = look
            .foods
            .iter()
            .map(|&(i, kcal_per_kg, open_days, roofed_days)| {
                let mut kg = held(i);
                // Nothing held is nothing left.
                if kg == 0.0 {
                    return 0.0;
                }
                let roofed = self.sheltered && roofed_days > 0.0;
                match shares.as_ref().and_then(|s| s.get(i)) {
                    Some(&(raised, under)) if roofed => {
                        let open = (1.0 - raised - under).max(0.0);
                        kg *= raised * left(roofed_days * keeping.raised_factor)
                            + under * left(roofed_days)
                            + open * left(open_days);
                    }
                    _ => {
                        let half_life = if roofed { roofed_days } else { open_days };
                        if half_life > 0.0 {
                            kg *= 0.5f64.powf(days / half_life);
                        }
                    }
                }
                kg.max(0.0) * kcal_per_kg
            })
            .sum();
        debug_assert_eq!(kcal, whole(), "food read apart from the stores");
        kcal
    }

    /// Water in store at `t`, given the litres the household uses per day.
    pub fn water_at_time(&self, t: SimTime, litres_per_day: f64) -> f64 {
        let days = (t.minutes() - self.water_at.minutes()).max(0) as f64 / 1440.0;
        (self.water_l - days * litres_per_day).max(0.0)
    }

    /// Litres each of its people uses a day ([`Household::water_use_l`]).
    pub fn water_use(&self, params: &crate::params::HouseholdParams) -> f64 {
        if self.water_use_l > 0.0 {
            self.water_use_l
        } else {
            params.water_l_per_person_day
        }
    }

    /// Brings the water store up to `t`. A time before the store's own changes nothing: set back,
    /// the hours between would be used twice.
    pub fn settle_water(&mut self, t: SimTime, litres_per_day: f64) {
        if t < self.water_at {
            return;
        }
        self.water_l = self.water_at_time(t, litres_per_day);
        self.water_at = t;
    }

    /// The stores at `t`: every good spoils by its half-life (its sheltered one under a roof, as
    /// far as there is room for it there, and longer still on a raised floor), and firewood burns
    /// at `fuel_kg_per_day(day)` kilograms on each day (the household's total). Exact for any
    /// split of time while the room under the roof holds what keeps better there; otherwise
    /// each good's shares are those of the stores at the last settling.
    pub fn stores_at_time(
        &self,
        t: SimTime,
        goods: &[GoodDef],
        fuel_kg_per_day: &dyn Fn(i64) -> f64,
    ) -> Vec<f64> {
        self.stores_and_ash_at_time(t, goods, &fuel_kg_per_day).0
    }

    /// The stores at `t` as [`Household::stores_at_time`] gives them, burned by `hearth`: where
    /// the wood of its next day of meals (its reserve) is less than a day's burning, the fire kept
    /// in burns only the fuel beyond the reserve (ADR-0033 §1, amended 2026-12-16).
    pub fn stores_by_hearth(
        &self,
        t: SimTime,
        goods: &[GoodDef],
        hearth: &dyn HearthBurn,
    ) -> Vec<f64> {
        self.stores_and_ash_at_time(t, goods, hearth).0
    }

    /// The stores at `t` as [`Household::stores_at_time`] gives them, and the kilograms of ash
    /// the fuel burned by then leaves (each fuel burned times its `ash_share`, ADR-0038 §2).
    fn stores_and_ash_at_time(
        &self,
        t: SimTime,
        goods: &[GoodDef],
        hearth: &dyn HearthBurn,
    ) -> (Vec<f64>, f64) {
        let (t0, t1) = (self.stores_at.minutes(), t.minutes());
        let mut out = self.stores.clone();
        let mut ash = 0.0;
        if t1 <= t0 {
            return (out, ash);
        }
        let days = (t1 - t0) as f64 / MINUTES_PER_DAY as f64;
        // The dishes skipped while short of fuel are not burned (§8 20, eleventh): with none
        // skipped, the full burn to the bit.
        let per_day = |d: i64| hearth.kg_on(d);
        let mut burned = (burned_kg(t0, t1, &per_day) - self.fuel_credit_kg).max(0.0);
        // Shares of each good under the roof, when the roof and its pots cannot hold them all.
        let keeping = self.keeping.with_stores(&self.stores, goods);
        let shares = (self.sheltered && !keeping.holds_all(&self.stores, goods))
            .then(|| keeping.shares(&self.stores, goods));
        let left = |half_life: f64| {
            if half_life > 0.0 {
                0.5f64.powf(days / half_life)
            } else {
                1.0
            }
        };
        for (i, (kg, g)) in out.iter_mut().zip(goods).enumerate() {
            // Nothing held is nothing left.
            if *kg == 0.0 {
                continue;
            }
            let roofed = self.sheltered && g.sheltered_half_life_days > 0.0;
            match shares.as_ref().and_then(|s| s.get(i)) {
                Some(&(raised, under)) if roofed => {
                    let open = (1.0 - raised - under).max(0.0);
                    *kg *= raised * left(g.sheltered_half_life_days * keeping.raised_factor)
                        + under * left(g.sheltered_half_life_days)
                        + open * left(g.half_life_days);
                }
                _ => {
                    let half_life = if roofed {
                        g.sheltered_half_life_days
                    } else {
                        g.half_life_days
                    };
                    if half_life > 0.0 {
                        *kg *= 0.5f64.powf(days / half_life);
                    }
                }
            }
        }
        // The fire let go before the meal (ADR-0033 §1, amended 2026-12-16): where the burn would
        // leave less than a day's burning and the wood of the next day's meals is less than that,
        // the fire kept in burns only the fuel beyond the meals' wood. Read from the stores as
        // they stand at `t`, spoiled and not yet burned, as the meal at `t` reads them.
        if burned > 0.0 {
            let held = fuel_kg(&out, goods);
            let day =
                crate::population::LEAN_FUEL_DAYS * hearth.kg_on(t0.div_euclid(MINUTES_PER_DAY));
            if held > 0.0 && held - burned < day {
                let reserve = hearth.reserve_kg(&out, goods);
                if reserve > 0.0 && reserve < day {
                    burned = burned.min((held - reserve).max(0.0));
                }
            }
        }
        ash += burn_fuel(&mut out, goods, burned, &mut |_, _| {});
        // Gas beyond its holders' room is lost to the air (M10b slice DY).
        crate::make::keep_to_holders(goods, &mut out);
        (out, ash)
    }

    /// Brings the stores up to `t` (see [`Household::stores_at_time`]), counting what spoiled and
    /// what burned; the ash of what burned goes on the heap (ADR-0038 §2).
    pub fn settle_stores(&mut self, t: SimTime, goods: &[GoodDef], hearth: &dyn HearthBurn) {
        if t > self.stores_at {
            let (after, ash) = self.stores_and_ash_at_time(t, goods, hearth);
            self.midden.ash_kg += ash;
            for (g, (b, a)) in self.stores.iter().zip(&after).enumerate() {
                let lost = b - a;
                if lost > 0.0 {
                    let flow = if goods.get(g).is_some_and(|d| d.purpose == GoodUse::Fuel) {
                        Flow::Burned
                    } else {
                        Flow::Spoiled
                    };
                    self.flows.add(flow, g, lost);
                }
            }
            self.stores = after;
            if self.fuel_credit_kg > 0.0 {
                let per_day = |d: i64| hearth.kg_on(d);
                let full = burned_kg(self.stores_at.minutes(), t.minutes(), &per_day);
                self.fuel_credit_kg = (self.fuel_credit_kg - full).max(0.0);
            }
            self.stores_at = t;
        }
    }
}

/// Food energy ready to eat in a set of stores, kcal: all of it, and what can be eaten without a
/// fire. Food that a recipe must make ready first (grain, flour) and goods kept back (seed) are
/// not counted (see [`stock_kcal`] and [`reserve_food_kcal`]).
pub fn food_kcal(stores: &[f64], goods: &[GoodDef]) -> (f64, f64) {
    let (mut all, mut raw) = (0.0, 0.0);
    for (kg, g) in stores.iter().zip(goods) {
        // What is not held is passed over before its good is read.
        if *kg != 0.0 && g.edible() && !g.kept_back() {
            let kcal = kg.max(0.0) * g.kcal_per_kg;
            all += kcal;
            if !g.cooked() {
                raw += kcal;
            }
        }
    }
    (all, raw)
}

/// Food energy in a set of stores, kcal, ready or not (grain and flour count): what the
/// household has to live on. Goods kept back (seed) are not counted.
pub fn stock_kcal(stores: &[f64], goods: &[GoodDef]) -> f64 {
    let held: f64 = stores
        .iter()
        .zip(goods)
        // What is not held is passed over before its good is read.
        .filter(|&(&kg, g)| kg != 0.0 && g.purpose == GoodUse::Food && !g.kept_back())
        .map(|(kg, g)| kg.max(0.0) * g.kcal_per_kg)
        .sum();
    // A sum of no terms may be a negative zero, which this makes a plain one.
    held + 0.0
}

/// Food energy of the goods kept back (seed), kcal.
pub fn reserve_food_kcal(stores: &[f64], goods: &[GoodDef]) -> f64 {
    let held: f64 = stores
        .iter()
        .zip(goods)
        .filter(|&(&kg, g)| kg != 0.0 && g.purpose == GoodUse::Food && g.kept_back())
        .map(|(kg, g)| kg.max(0.0) * g.kcal_per_kg)
        .sum();
    held + 0.0
}

/// Fuel in a set of stores, in kilograms of the first fuel (firewood) by heat (M10a slice DP).
pub fn fuel_kg(stores: &[f64], goods: &[GoodDef]) -> f64 {
    let held: f64 = stores
        .iter()
        .zip(goods)
        .enumerate()
        .filter(|&(_, (&kg, g))| kg != 0.0 && g.purpose == GoodUse::Fuel)
        .map(|(i, (kg, _))| kg.max(0.0) * crate::params::fuel_ratio(goods, i))
        .sum();
    held + 0.0
}

/// A household's hearth as its stores are burned by (ADR-0033 §1, amended 2026-12-16): the fire
/// kept in, at a daily rate, and the wood of its next day of meals, which the fire kept in leaves
/// when that wood is less than a day's burning. A bare daily rate reckons no meals: the fire is
/// kept in to the last stick.
pub trait HearthBurn {
    /// Kilograms of the first fuel the fire kept in burns on `day`.
    fn kg_on(&self, day: i64) -> f64;
    /// The wood of the household's next day of meals from `stores`, kilograms of the first fuel
    /// (its reserve); 0 reckons none.
    fn reserve_kg(&self, _stores: &[f64], _goods: &[GoodDef]) -> f64 {
        0.0
    }
}

impl<F: Fn(i64) -> f64> HearthBurn for F {
    fn kg_on(&self, day: i64) -> f64 {
        self(day)
    }
}

/// Burns `kg` of the first fuel from the fuels in `stores`, in catalogue order, each by its heat,
/// as far as they go, telling `burnt` each good and kilograms taken. Returns the ash left
/// (ADR-0038 §2).
pub fn burn_fuel(
    stores: &mut [f64],
    goods: &[GoodDef],
    mut kg: f64,
    burnt: &mut dyn FnMut(usize, f64),
) -> f64 {
    let mut ash = 0.0;
    for (i, (held, g)) in stores.iter_mut().zip(goods).enumerate() {
        // Once all is burned, no good is read.
        if kg > 0.0 && g.purpose == GoodUse::Fuel {
            // `kg` is in kilograms of the first fuel; another burns by its heat.
            let per_kg = crate::params::fuel_ratio(goods, i);
            let take = (kg / per_kg).min(*held);
            *held -= take;
            kg -= take * per_kg;
            ash += take * g.fuel.map_or(0.0, |f| f.ash_share.max(0.0));
            burnt(i, take);
        }
    }
    ash
}

/// Kilograms burned between minutes `t0` and `t1` at `per_day(day)` per day.
fn burned_kg(t0: i64, t1: i64, per_day: &dyn Fn(i64) -> f64) -> f64 {
    let mut total = 0.0;
    let mut t = t0;
    while t < t1 {
        let day = t.div_euclid(MINUTES_PER_DAY);
        let end = ((day + 1) * MINUTES_PER_DAY).min(t1);
        total += per_day(day) * (end - t) as f64 / MINUTES_PER_DAY as f64;
        t = end;
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::params::Eaten;
    use crate::params::GoodFuel;

    #[test]
    fn trips_interpolate_between_vertices() {
        let trip = Trip {
            id: 1,
            rev: 0,
            depart: SimTime::from_minutes(100),
            points: vec![(0.0, 0.0), (10.0, 0.0), (10.0, 20.0)],
            minutes: vec![0.0, 1.0, 3.0],
            ahead: None,
            afloat: false,
        };
        assert_eq!(trip.position_at(90.0), (0.0, 0.0));
        assert_eq!(trip.position_at(100.5), (5.0, 0.0));
        assert_eq!(trip.position_at(102.0), (10.0, 10.0));
        assert_eq!(trip.position_at(500.0), (10.0, 20.0));
        assert_eq!(trip.duration_minutes(), 3.0);
    }

    #[test]
    fn water_is_used_continuously() {
        let mut h = household(Vec::new());
        assert_eq!(h.water_at_time(SimTime::from_minutes(720), 40.0), 80.0);
        h.settle_water(SimTime::from_minutes(1440 * 3), 40.0);
        assert_eq!(h.water_l, 0.0);
    }

    #[test]
    fn water_settled_for_an_earlier_time_is_not_used_twice() {
        let mut h = household(Vec::new());
        let noon = SimTime::from_minutes(720);
        h.settle_water(noon, 40.0);
        h.settle_water(SimTime::ZERO, 40.0);
        assert_eq!((h.water_l, h.water_at), (80.0, noon));
        h.settle_water(SimTime::from_minutes(1440), 40.0);
        assert_eq!(h.water_l, 60.0);
    }

    fn household(stores: Vec<f64>) -> Household {
        Household {
            id: PermanentId::from_raw(1).expect("non-zero"),
            members: Vec::new(),
            home: (0.0, 0.0),
            settlement: None,
            stores,
            stores_at: SimTime::ZERO,
            fuel_credit_kg: 0.0,
            water_l: 100.0,
            water_at: SimTime::ZERO,
            water_use_l: 0.0,
            water_walk_min: 0.0,
            known: Vec::new(),
            sheltered: false,
            keeping: Keeping::default(),
            flows: Flows::default(),
            offers: Vec::new(),
            taste: Default::default(),
            admired: None,
            midden: Midden::default(),
            flood_memory: FloodMemory::default(),
            flood_losses: Vec::new(),
            ditch_worth: 0.0,
            fire_losses: Vec::new(),
            gave_way: Vec::new(),
            batches: Vec::new(),
            mill_seen: None,
            tallies: Default::default(),
        }
    }

    fn goods() -> Vec<GoodDef> {
        let good = |id: &str, purpose, kcal, half, eaten| GoodDef {
            cook_wood_kg: 0.0,
            fuel: None,
            power: None,
            light: None,
            holder: None,
            telegraph: None,
            lift: None,
            beast: None,
            money: None,
            id: id.into(),
            name: id.into(),
            purpose,
            kcal_per_kg: kcal,
            half_life_days: half,
            eaten,
            shared: false,
            reserve_for: None,
            tool: None,
            sheltered_half_life_days: 0.0,
            timber: None,
            store: None,
            fire: None,
        };
        vec![
            good("meat", GoodUse::Food, 1500.0, 3.0, Eaten::Cooked),
            good("nuts", GoodUse::Food, 5000.0, 0.0, Eaten::Raw),
            good("wood", GoodUse::Fuel, 0.0, 0.0, Eaten::Never),
        ]
    }

    #[test]
    fn goods_not_held_leave_what_is_held_as_it_was() {
        // The same stores in a catalogue of many more goods, none of them held: fuels, foods
        // that spoil and some kept back. What is held comes to the same, to the bit.
        let mut few = goods();
        few[1].half_life_days = 100.0;
        few[1].sheltered_half_life_days = 400.0;
        let mut many = few.clone();
        for i in 0..40 {
            let mut g = few[i % 3].clone();
            g.id = format!("more-{i}");
            g.sheltered_half_life_days = 50.0 + i as f64;
            if i % 5 == 0 {
                g.reserve_for = Some(0);
            }
            many.push(g);
        }
        let bits = |v: &[f64]| -> Vec<u64> { v.iter().map(|x| x.to_bits()).collect() };
        for stores in [vec![8.0, 8.0, 15.0], vec![0.0, 3.7, 0.0], vec![0.0; 3]] {
            for (sheltered, roofed_kg) in [(false, 0.0), (true, 2.0), (true, f64::INFINITY)] {
                let settle = |goods: &[GoodDef]| {
                    let mut held = stores.clone();
                    held.resize(goods.len(), 0.0);
                    let mut h = household(held);
                    h.sheltered = sheltered;
                    h.keeping = Keeping {
                        raised_kg: 0.0,
                        roofed_kg,
                        raised_factor: 2.0,
                    };
                    let t = SimTime::from_minutes(3 * 1440 + 77);
                    h.stores_and_ash_at_time(t, goods, &|_: i64| 2.0)
                };
                let ((a, ash), (b, ash_many)) = (settle(&few), settle(&many));
                assert_eq!(bits(&a), bits(&b[..3]));
                assert!(b[3..].iter().all(|&kg| kg.to_bits() == 0), "{b:?}");
                assert_eq!(ash.to_bits(), ash_many.to_bits());
                let read = |s: &[f64], g: &[GoodDef]| {
                    let (all, raw) = food_kcal(s, g);
                    let kept = reserve_food_kcal(s, g);
                    bits(&[all, raw, stock_kcal(s, g), kept, fuel_kg(s, g)])
                };
                assert_eq!(read(&a, &few), read(&b, &many));
            }
        }
        // Holding nothing is a plain zero, as a sum of nothings was.
        assert_eq!(stock_kcal(&[0.0; 3], &few).to_bits(), 0);
        assert_eq!(fuel_kg(&[0.0; 3], &few).to_bits(), 0);
    }

    #[test]
    fn a_roof_slows_the_spoiling_of_what_it_shelters() {
        let mut goods = goods();
        // Nuts that spoil with a half-life of 100 days in the open and 400 under a roof.
        goods[1].half_life_days = 100.0;
        goods[1].sheltered_half_life_days = 400.0;
        let mut h = household(vec![8.0, 8.0, 0.0]);
        let t = SimTime::from_minutes(400 * 1440);
        let open = h.stores_at_time(t, &goods, &|_| 0.0);
        h.sheltered = true;
        h.keeping = Keeping::UNBOUNDED;
        let roofed = h.stores_at_time(t, &goods, &|_| 0.0);
        assert!((open[1] - 0.5).abs() < 1e-9, "four half-lives: {}", open[1]);
        assert!(
            (roofed[1] - 4.0).abs() < 1e-9,
            "one half-life: {}",
            roofed[1]
        );
        assert_eq!(open[0], roofed[0], "a roof does nothing for fresh meat");
    }

    #[test]
    fn goods_beyond_the_room_under_the_roof_spoil_as_in_the_open() {
        let mut goods = goods();
        // Nuts: 100 days in the open, 400 under a roof; 400 days is one or four half-lives.
        goods[1].half_life_days = 100.0;
        goods[1].sheltered_half_life_days = 400.0;
        let t = SimTime::from_minutes(400 * 1440);
        let mut h = household(vec![8.0, 8.0, 0.0]);
        h.sheltered = true;
        // Room for 6 of the 8 kg: 6 keep as under a roof, 2 as in the open.
        h.keeping = Keeping {
            raised_kg: 0.0,
            roofed_kg: 6.0,
            raised_factor: 2.0,
        };
        let s = h.stores_at_time(t, &goods, &|_| 0.0);
        assert!((s[1] - (6.0 * 0.5 + 2.0 * 0.0625)).abs() < 1e-9, "{}", s[1]);
        // While the room holds it all, exactly as under an unbounded roof.
        h.keeping.roofed_kg = 8.0;
        let all = h.stores_at_time(t, &goods, &|_| 0.0);
        h.keeping = Keeping::UNBOUNDED;
        assert_eq!(all, h.stores_at_time(t, &goods, &|_| 0.0));
        // On a raised floor goods keep twice as long: 4 kg there lose a quarter of a half-life's
        // worth less (800 days' half-life), the other 4 keep as under a roof.
        h.keeping = Keeping {
            raised_kg: 4.0,
            roofed_kg: 4.0,
            raised_factor: 2.0,
        };
        let raised = h.stores_at_time(t, &goods, &|_| 0.0);
        let expect = 4.0 * 0.5f64.powf(0.5) + 4.0 * 0.5;
        assert!((raised[1] - expect).abs() < 1e-9, "{}", raised[1]);
        // Fresh meat takes no room: it spoils as before.
        assert_eq!(s[0], all[0]);
        // Without a roof, room does nothing.
        h.sheltered = false;
        let open = h.stores_at_time(t, &goods, &|_| 0.0);
        assert!((open[1] - 0.5).abs() < 1e-9);
    }

    #[test]
    fn the_goods_that_gain_most_from_a_roof_take_its_room_first() {
        let mut goods = goods();
        // Nuts gain little from a roof (1000 to 2000 days); meat-like "berries" much (10 to 40).
        goods[1].half_life_days = 1000.0;
        goods[1].sheltered_half_life_days = 2000.0;
        goods[0].half_life_days = 10.0;
        goods[0].sheltered_half_life_days = 40.0;
        let k = Keeping {
            raised_kg: 2.0,
            roofed_kg: 6.0,
            raised_factor: 2.0,
        };
        let shares = k.shares(&[5.0, 5.0, 3.0], &goods);
        // Berries: 2 kg raised, 3 roofed; nuts: the 3 kg left of the room; wood takes none.
        assert_eq!(shares[0], (0.4, 0.6));
        assert_eq!(shares[1], (0.0, 0.6));
        assert_eq!(shares[2], (0.0, 0.0));
    }

    #[test]
    fn one_empty_hunt_says_little_and_one_stripped_patch_says_a_lot() {
        let seen = |units, hours| {
            let mut k = KnownPatch {
                resource: 0,
                patch: 0,
                rate: 0.0,
                hours: 0.0,
                seen_day: 100,
            };
            k.observe(units, hours, 100, 365.0);
            k
        };
        // Game: about one kill in 50 hours expected. A four-hour hunt that kills nothing lowers
        // the expectation by under a tenth.
        let hunt = seen(0.0, 4.0);
        let belief = hunt.belief(0.02, 100, 365.0);
        assert!(belief < 0.02 && belief > 0.018, "{belief}");
        // A kill in four hours makes the place look several times better.
        assert!(seen(1.0, 4.0).belief(0.02, 100, 365.0) > 0.03);
        // Plants: 0.8 kg an hour expected; four hours that bring 0.4 kg mean the place is
        // stripped.
        let plants = seen(0.4, 4.0).belief(0.8, 100, 365.0);
        assert!(plants < 0.3, "{plants}");
        // What was seen fades back to the expectation over the renewal time.
        let later = seen(0.4, 4.0).belief(0.8, 100 + 10 * 365, 365.0);
        assert!((later - 0.8).abs() < 0.01, "{later}");
        // Observations add up: two empty hunts say more than one.
        let mut twice = hunt;
        twice.observe(0.0, 4.0, 101, 365.0);
        assert!(twice.belief(0.02, 101, 365.0) < belief);
    }

    #[test]
    fn a_stock_that_only_falls_is_judged_by_what_was_left_as_it_was_last_left() {
        // Ore expected at 4 units an hour, worked for 27 hours at 3.9 on average.
        let mut k = KnownPatch {
            resource: 0,
            patch: 0,
            rate: 0.0,
            hours: 0.0,
            seen_day: 100,
        };
        k.observe(105.0, 27.0, 100, f64::INFINITY);
        assert!(k.belief(4.0, 100, f64::INFINITY) > 3.8);
        // The last visit took 3 units in three hours, and three hours more would give 0.3.
        k.saw_left(3.0, 0.3, 3.0, 140);
        assert_eq!((k.hours, k.seen_day), (30.0, 140));
        assert!(
            (f64::from(k.rate) - 108.0 / 30.0 * 0.1).abs() < 1e-6,
            "{}",
            k.rate
        );
        // Believed worked out, and still so a generation on: a stock laid down once never
        // renews, so the sight never fades back to what land of its kind would give.
        let now = k.belief(4.0, 140, f64::INFINITY);
        assert!(now < 0.5, "{now}");
        assert_eq!(k.belief(4.0, 140 + 30 * 365, f64::INFINITY), now);
        assert!(k.weight(140 + 30 * 365, f64::INFINITY) >= 0.05 * f64::from(k.hours));
    }

    #[test]
    fn stores_spoil_by_half_life_and_burn_firewood_exactly() {
        let goods = goods();
        let per_day = |day: i64| if day < 2 { 10.0 } else { 4.0 };
        let mut h = household(vec![10.0, 2.0, 30.0]);
        let three_days = SimTime::from_minutes(3 * 1440);
        let s = h.stores_at_time(three_days, &goods, &per_day);
        assert!(
            (s[0] - 10.0 / 2.0).abs() < 1e-9,
            "meat halves in three days: {}",
            s[0]
        );
        assert_eq!(s[1], 2.0, "nuts keep");
        assert!(
            (s[2] - (30.0 - 24.0)).abs() < 1e-9,
            "10 + 10 + 4 kg burned: {}",
            s[2]
        );
        // Settling in pieces gives the same result.
        for m in [700, 1500, 2900, 3 * 1440] {
            h.settle_stores(SimTime::from_minutes(m), &goods, &per_day);
        }
        for (a, b) in h.stores.iter().zip(&s) {
            assert!((a - b).abs() < 1e-9);
        }
        // Firewood never goes below nothing.
        let later = h.stores_at_time(SimTime::from_minutes(30 * 1440), &goods, &per_day);
        assert_eq!(later[2], 0.0);
        let (all, raw) = food_kcal(&later, &goods);
        assert!(
            all > raw && raw == 10_000.0,
            "meat must be cooked; nuts need no fire"
        );
        assert_eq!(fuel_kg(&later, &goods), 0.0);
    }

    #[test]
    fn a_hearth_burns_less_by_the_dishes_it_skipped_and_with_none_skipped_burns_as_before() {
        // §8 20, eleventh: the daily burn holds the day's dishes; those skipped while short of
        // fuel are not burned. With none skipped, the full burn to the bit, over uneven days and
        // odd cuts.
        let goods = goods();
        let uneven = |d: i64| 3.7 + (d % 5) as f64 * 1.3;
        for (t0, t1) in [(17, 9_000), (1440, 2880), (333, 334), (0, 40_000)] {
            let mut h = household(vec![0.0, 0.0, 1000.0]);
            h.stores_at = SimTime::from_minutes(t0);
            let s = h.stores_at_time(SimTime::from_minutes(t1), &goods, &uneven);
            assert_eq!(
                s[2].to_bits(),
                (1000.0 - burned_kg(t0, t1, &uneven)).to_bits(),
                "{t0}..{t1}"
            );
        }
        // Two kilograms of dishes skipped: the next two days burn 2 kg less, the same settled in
        // pieces as at once, and the credit is spent.
        let per_day = |_: i64| 10.0;
        let mut h = household(vec![0.0, 0.0, 30.0]);
        h.fuel_credit_kg = 2.0;
        let whole = h.stores_at_time(SimTime::from_minutes(2 * 1440), &goods, &per_day);
        assert!((whole[2] - 12.0).abs() < 1e-9, "{}", whole[2]);
        for m in [60, 100, 700, 2 * 1440] {
            h.settle_stores(SimTime::from_minutes(m), &goods, &per_day);
        }
        assert!((h.stores[2] - 12.0).abs() < 1e-9, "{}", h.stores[2]);
        assert_eq!(h.fuel_credit_kg, 0.0);
        assert!((h.flows.get(Flow::Burned, 2) - 18.0).abs() < 1e-9);
    }

    /// A hearth burning `per_day` with a fixed reserve: the wood of the next day's meals.
    struct Kept(f64, f64);

    impl HearthBurn for Kept {
        fn kg_on(&self, _: i64) -> f64 {
            self.0
        }

        fn reserve_kg(&self, _: &[f64], _: &[GoodDef]) -> f64 {
            self.1
        }
    }

    #[test]
    fn the_fire_kept_in_leaves_the_wood_of_the_next_days_meals_when_it_is_under_a_day() {
        // ADR-0033 §1, amended 2026-12-16: with a reserve under a day's burning, the fire kept
        // in burns only the fuel beyond it; with none, or one of a day or more, it burns to the
        // last stick, to the bit; above the reserve it burns as before, to the bit.
        let goods = goods();
        let bare = |_: i64| 10.0;
        for (t1, reserve) in [(1440, 0.0), (1440, 10.0), (1440, 12.0), (3 * 1440, 0.0)] {
            let h = household(vec![0.0, 0.0, 15.0]);
            let t = SimTime::from_minutes(t1);
            assert_eq!(
                h.stores_by_hearth(t, &goods, &Kept(10.0, reserve))[2].to_bits(),
                h.stores_at_time(t, &goods, &bare)[2].to_bits(),
                "to {t1} with a reserve of {reserve}: as before"
            );
        }
        // Above the reserve until it is reached, as before.
        let h = household(vec![0.0, 0.0, 15.0]);
        let six = SimTime::from_minutes(360);
        assert_eq!(
            h.stores_by_hearth(six, &goods, &Kept(10.0, 4.0))[2].to_bits(),
            h.stores_at_time(six, &goods, &bare)[2].to_bits()
        );
        // Down to the reserve and no further, settled at once or in pieces, the wood that left
        // burned once and its ash on the heap.
        let mut goods = goods;
        goods[2].fuel = Some(GoodFuel {
            mj_per_kg: 15.6,
            smoke: 1.0,
            technique: None,
            ash_share: 0.01,
        });
        let hearth = Kept(10.0, 4.0);
        let whole = h.stores_by_hearth(SimTime::from_minutes(3 * 1440), &goods, &hearth);
        assert_eq!(whole[2], 4.0);
        let mut h = household(vec![0.0, 0.0, 15.0]);
        h.fuel_credit_kg = 0.5;
        for m in [100, 1000, 1440, 2000, 3 * 1440] {
            h.settle_stores(SimTime::from_minutes(m), &goods, &hearth);
        }
        assert!((h.stores[2] - 4.0).abs() < 1e-12, "{}", h.stores[2]);
        assert!((h.flows.get(Flow::Burned, 2) - 11.0).abs() < 1e-12);
        assert!((h.midden.ash_kg - 0.11).abs() < 1e-12);
        assert_eq!(h.fuel_credit_kg, 0.0, "the credit lapses as before");
        // Holding no more than the reserve, nothing burns between meals.
        let h = household(vec![0.0, 0.0, 3.0]);
        let later = h.stores_by_hearth(SimTime::from_minutes(5 * 1440), &goods, &hearth);
        assert_eq!(later[2], 3.0);
    }

    #[test]
    fn a_copy_without_flows_is_the_household_but_its_counters() {
        let mut h = household(vec![1.0, 2.0, 3.0]);
        h.flows.add(Flow::Burned, 2, 4.0);
        h.members = vec![PermanentId::from_raw(7).expect("non-zero")];
        let whole = h.clone();
        let copy = h.copy_without_flows();
        assert_eq!(h, whole, "the household keeps its counters");
        assert_eq!(h.flows.get(Flow::Burned, 2), 4.0);
        let mut back = copy.clone();
        back.flows = whole.flows.clone();
        assert_eq!(
            back, whole,
            "the copy is the household but for its counters"
        );
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "copied without its flows")]
    fn reading_a_copys_left_out_flows_panics() {
        let mut h = household(vec![1.0, 2.0, 3.0]);
        let copy = h.copy_without_flows();
        let _ = copy.flows.get(Flow::Burned, 2);
    }

    /// The counters as they were: a place for every good in every kind.
    #[derive(Clone, Default)]
    struct EveryGood {
        by: Vec<Vec<f64>>,
    }

    impl EveryGood {
        fn add(&mut self, flow: Flow, good: usize, amount: f64) {
            if amount == 0.0 || !amount.is_finite() {
                return;
            }
            if self.by.is_empty() {
                self.by = vec![Vec::new(); Flow::ALL.len()];
            }
            let row = &mut self.by[flow as usize];
            if row.len() <= good {
                row.resize(good + 1, 0.0);
            }
            row[good] += amount;
        }

        fn add_changes(&mut self, before: &[f64], after: &[f64], up: Flow, down: Flow) {
            for (g, (b, a)) in before.iter().zip(after).enumerate() {
                let d = a - b;
                if d > 0.0 {
                    self.add(up, g, d);
                } else if d < 0.0 {
                    self.add(down, g, -d);
                }
            }
        }

        fn get(&self, flow: Flow, good: usize) -> f64 {
            self.by
                .get(flow as usize)
                .and_then(|row| row.get(good))
                .copied()
                .unwrap_or(0.0)
        }

        fn absorb(&mut self, other: &EveryGood) {
            for flow in Flow::ALL {
                if let Some(row) = other.by.get(flow as usize) {
                    for (g, v) in row.iter().enumerate() {
                        self.add(flow, g, *v);
                    }
                }
            }
        }

        fn turnover(&self, good: usize) -> f64 {
            Flow::ALL.iter().map(|&f| self.get(f, good).abs()).sum()
        }

        fn net(&self, good: usize) -> f64 {
            Flow::ALL
                .iter()
                .map(|&f| {
                    let v = self.get(f, good);
                    if f.enters() { v } else { -v }
                })
                .sum()
        }
    }

    #[test]
    fn flows_of_only_what_moved_count_as_a_place_for_every_good_did() {
        const GOODS: usize = 90;
        let same = |flows: &Flows, dense: &EveryGood| {
            // And a few goods past the last, which nothing has moved.
            for g in 0..GOODS + 3 {
                for f in Flow::ALL {
                    let (new, old) = (flows.get(f, g), dense.get(f, g));
                    assert_eq!(new.to_bits(), old.to_bits(), "{f:?} of {g}: {new}, {old}");
                }
                assert_eq!(flows.net(g).to_bits(), dense.net(g).to_bits());
                assert_eq!(flows.turnover(g).to_bits(), dense.turnover(g).to_bits());
            }
            let sorted = |w: &[Moved]| (w[0].flow, w[0].good) < (w[1].flow, w[1].good);
            assert!(flows.moved.windows(2).all(sorted), "by kind, then good");
            assert!(flows.moved.iter().all(|m| m.amount != 0.0));
        };
        let mut rng = civ_core::Rng64::from_key(&[14, 2]);
        // Three holders' counters, and the world's, which takes theirs in.
        let mut each = vec![(Flows::default(), EveryGood::default()); 3];
        let mut all = (Flows::default(), EveryGood::default());
        let (mut back, mut taken) = (0, 0);
        for n in 0..12_000 {
            let (flows, dense) = &mut each[n % 3];
            let flow = Flow::ALL[rng.below(Flow::ALL.len() as u64) as usize];
            let good = rng.below(GOODS as u64) as usize;
            match rng.below(20) {
                // A change of many stores at once.
                0 => {
                    let before: Vec<f64> = (0..GOODS).map(|_| rng.range_f64(0.0, 9.0)).collect();
                    let mut after = before.clone();
                    for _ in 0..6 {
                        let g = rng.below(GOODS as u64) as usize;
                        after[g] = rng.range_f64(0.0, 9.0);
                    }
                    flows.add_changes(&before, &after, Flow::Made, Flow::Used);
                    dense.add_changes(&before, &after, Flow::Made, Flow::Used);
                }
                // Back to nought, to be counted again later.
                1..=4 => {
                    let had = dense.get(flow, good);
                    back += usize::from(had != 0.0);
                    flows.add(flow, good, -had);
                    dense.add(flow, good, -had);
                    assert_eq!(flows.get(flow, good).to_bits(), 0.0f64.to_bits());
                }
                // Nothing, and what is no amount, are not counted.
                5 => {
                    for v in [0.0, -0.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                        flows.add(flow, good, v);
                        dense.add(flow, good, v);
                    }
                }
                k => {
                    let size = [1e-9, 0.3, 1.0, 40.0, 1e6][(k % 5) as usize];
                    let v = rng.range_f64(-0.2, 1.0) * size;
                    flows.add(flow, good, v);
                    dense.add(flow, good, v);
                }
            }
            if n % 400 == 0 {
                all.0.absorb(flows);
                all.1.absorb(dense);
                taken += 1;
                same(flows, dense);
                same(&all.0, &all.1);
            }
        }
        for (flows, dense) in &each {
            same(flows, dense);
        }
        assert!(back > 500 && taken == 30, "{back} back, {taken} taken in");
    }

    #[test]
    fn flows_hold_only_the_goods_that_moved() {
        let mut flows = Flows::default();
        assert_eq!(flows.heap_bytes(), 0);
        flows.add(Flow::Abandoned, 80, 2.5);
        assert_eq!(flows.moved.len(), 1, "one good moved, not a row of 81");
        assert!(flows.heap_bytes() >= size_of::<Moved>());
        assert_eq!(size_of::<Moved>(), 16);
        // What comes back to nought leaves nothing, and is counted from nought again.
        flows.add(Flow::Abandoned, 80, -2.5);
        assert_eq!(flows, Flows::default());
        flows.add(Flow::Abandoned, 80, 0.1);
        assert_eq!(flows.get(Flow::Abandoned, 80), 0.1);
    }

    #[test]
    fn a_hearth_burns_a_second_fuel_by_its_heat() {
        // Firewood at 15.6 MJ a kilogram is the measure; a fuel giving twice the heat burns half
        // the weight once the firewood is gone (M10a slice DP, ADR-0033 §1).
        let mut goods = goods();
        goods[2].fuel = Some(GoodFuel {
            mj_per_kg: 15.6,
            smoke: 1.0,
            technique: None,
            ash_share: 0.0,
        });
        let mut dense = goods[2].clone();
        dense.id = "dense".into();
        dense.fuel = Some(GoodFuel {
            mj_per_kg: 31.2,
            smoke: 0.2,
            technique: None,
            ash_share: 0.0,
        });
        goods.push(dense);
        let per_day = |_: i64| 10.0;
        let h = household(vec![0.0, 0.0, 15.0, 20.0]);
        let s = h.stores_at_time(SimTime::from_minutes(3 * 1440), &goods, &per_day);
        assert_eq!(s[2], 0.0, "firewood first, all of it");
        assert!(
            (s[3] - (20.0 - 7.5)).abs() < 1e-9,
            "15 kg of the 30 at half weight: {}",
            s[3]
        );
        assert!(
            (fuel_kg(&s, &goods) - 25.0).abs() < 1e-9,
            "12.5 kg stands for 25 of firewood"
        );
        // With firewood alone the weight burned is the need, to the bit.
        let alone = household(vec![0.0, 0.0, 15.0, 0.0]).stores_at_time(
            SimTime::from_minutes(1440),
            &goods,
            &per_day,
        );
        assert_eq!(alone[2], 5.0);
    }
}
