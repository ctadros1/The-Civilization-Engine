//! History (ADR-0003): person records kept forever, decision receipts kept in a ring per person,
//! and the chronicle. Explanations are recorded when a decision is made, never reconstructed, and
//! the observer only ever shows what the kernel rendered here.

use civ_core::{PermanentId, SimTime};

use crate::needs::Sex;
use crate::person::Target;

/// A consideration in a decision, or a reason an option was left out. Numeric on the wire and in
/// saves: append only, never renumber.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u16)]
pub enum Reason {
    /// How hungry they are.
    Hunger = 1,
    /// How much they need sleep, given the time of day.
    Sleep = 2,
    /// How much they miss company, in the evening.
    Loneliness = 3,
    /// How short the household is of food, times what the trip would bring.
    FoodShortage = 4,
    /// The worth of useful work in itself.
    UsefulWork = 5,
    /// How short the household is of water.
    WaterShortage = 6,
    /// The time spent walking.
    Walking = 7,
    /// The effort of hard work when tired.
    Effort = 8,
    /// Work that would run into darkness.
    Darkness = 9,
    /// Rest.
    Rest = 10,
    /// Play.
    Play = 11,
    /// How short the household is of firewood, times what the trip would bring.
    FuelShortage = 12,
    /// The food field work brings for the year ahead.
    Harvest = 13,
    /// Field work left against the work the household can still do before the season closes.
    Deadline = 14,
    /// A roof over the household's sleepers and stores.
    Shelter = 15,
    /// The tools the household's work needs.
    Tools = 16,
    /// Food ready to eat, or a step nearer it, running short.
    ReadyFood = 17,
    /// The household's stores will not last until its next harvest is in.
    LeanSeason = 18,
    /// Others want it and nobody offers it: made to sell.
    ForSale = 19,
    /// What the work is paid, for the household (slice J).
    Wages = 20,
    /// Excluded: there is no food at home.
    NoFood = 100,
    /// Excluded: too young.
    TooYoung = 101,
    /// Excluded: too old.
    TooOld = 102,
    /// Excluded: only done in daylight, and it is dark.
    NotInDark = 103,
    /// Excluded: nowhere known to do it.
    NoPlace = 104,
    /// Excluded: cannot be reached on foot.
    Unreachable = 105,
    /// Excluded: the household has no settlement hearth.
    NoHearth = 106,
    /// Excluded: not tired enough to sleep.
    NotTired = 107,
    /// Excluded: the food at home must be cooked, and there is no firewood.
    NoFire = 108,
    /// Excluded: no seed to sow.
    NoSeed = 109,
    /// Excluded: no field needs this work now.
    NoFieldWork = 110,
    /// Excluded: the household is not short of food.
    NotShort = 111,
    /// Excluded: no household nearby can spare food.
    NoOneToAsk = 112,
    /// Excluded: the materials the work needs are not at home.
    NoMaterials = 113,
    /// Excluded: the household's home is built.
    Built = 114,
    /// Excluded: nothing being built needs it.
    NotNeeded = 115,
    /// Excluded: the household has no free tool for the work.
    NoTool = 116,
    /// Excluded: what the recipe takes is not at home.
    NoInputs = 117,
    /// Excluded: a better way to do the same work is at hand (a tool for what is otherwise done
    /// by hand).
    BetterWay = 118,
    /// Excluded: it costs less to get it from another household than to make it.
    Cheaper = 119,
    /// Excluded: nobody nearby offers what the household needs on terms it can meet.
    NoOffer = 120,
    /// Excluded: no workshop nearby is hiring (slice J).
    NoWork = 121,
    /// To learn the work from someone who knows it, by working beside them (ADR-0008 §4).
    Learning = 21,
    /// Excluded: they do not know how, and nobody they could learn from is at the work
    /// (ADR-0008 §1).
    DoesNotKnow = 122,
    /// To find a way to answer a problem at home: food lost to spoiling (ADR-0008 §3).
    Problem = 22,
    /// To keep food that would otherwise spoil before it is eaten (ADR-0008 §3's crafts).
    Spoiling = 23,
    /// Excluded: nothing at home calls for trying something new.
    NoProblem = 123,
    /// Excluded: they tried something new lately.
    TriedLately = 124,
    /// Excluded: the ground is too wet to work today (ADR-0012 §5).
    WetGround = 125,
    /// Excluded: snow lies on the ground.
    SnowCover = 126,
    /// Excluded: the ground is frozen.
    FrozenGround = 127,
    /// To have a say at the gathering called at the hearth: what it decides is worth to the
    /// household (M4a slice Z, ADR-0013 §1).
    Gathering = 24,
    /// Excluded: no gathering is sitting that they belong to.
    NoGathering = 128,
    /// Their objection to taking what is not theirs (M4b slice AA, ADR-0015 §2).
    Objection = 25,
    /// The chance they believe they run of being seen, and what being seen would cost them.
    Risk = 26,
    /// Their regard for those they would take from.
    Regard = 27,
    /// Excluded: they would not take what is not theirs (a moral filter, research 04-09 §5.3).
    WouldNotTake = 129,
    /// Excluded: no household within reach has food to take.
    NothingToTake = 130,
    /// Excluded: they turned back or fled from a store lately, and wait to try again.
    TurnedBackLately = 131,
    /// The watch a law names them to keep (M4b slice AC, ADR-0015 §6).
    Duty = 28,
    /// Excluded: they keep no watch, it is not dark, or they have walked tonight's rounds.
    NoWatch = 132,
    /// A curfew they know of forbids being away from home now (M4b slice AD): what keeping it
    /// weighs with them.
    Curfew = 29,
    /// To join a petition a faction called at the hearth (M4c slice AH): their grievance, their
    /// identification with it and those they expect to come (research 04-10 §5.3).
    Petition = 30,
    /// Excluded: no petition they heard of sits now.
    NoPetition = 133,
    /// Excluded: a blow keeps them from work (M4c slice AI, step four).
    Hurt = 134,
    /// Those they would see at another settlement's hearth (M5a slice AM): kin living there,
    /// those they know there, and, for one who found no partner at home, the hope of meeting
    /// someone.
    Company = 31,
    /// Excluded: no other settlement their household knows lies within a day's walk there and
    /// back, in daylight.
    NoPlaceToVisit = 135,
    NoReport = 136,
    /// Excluded: someone of their household is already on the way to buy elsewhere (M5b slice
    /// AP).
    AnotherGoes = 137,
    /// Excluded: the observer has stopped purchases between settlements (the demo's twin, M5b
    /// slice AQ).
    Stopped = 138,
    /// Excluded: as many as there is room for have begun work on it today (M5c slice AX).
    Crowded = 139,
    /// The walking a well the household is making would save its people over the well's life,
    /// for the work this session puts into it (M6a slice AY, step three).
    Well = 140,
    /// Excluded: illness keeps them abed (M6a slice AZ): they sleep, eat and rest at home.
    Ill = 141,
    /// Members of the household ill at home and still owed a day's care (M6a slice AZ, step
    /// three).
    Tend = 142,
    /// A fire burns at home (M6b slice BC; ADR-0022 §6): nothing is done there until it is out.
    HomeAfire = 143,
    /// A roof a fire threatens, and what saving it is worth to them: their household's, their
    /// kin's or a neighbour's, by how near it stands to catching (M6b slice BD, step three).
    FireThreatens = 144,
    /// Home is flooded (M6b slice BF): nothing is done there until waters recede.
    HomeFlooded = 145,
    /// What a flood bank the polity is building would have kept out of the household's own
    /// stores and fields, as its people saw, for the work this session puts into it (M6b slice
    /// BG).
    Levee = 146,
    /// The water an irrigation ditch the household is digging would bring its field, for the
    /// work this session puts into it (M6b slice BG).
    Ditch = 147,
    /// Going with a band they said they would go with (M6c slice BJ, ADR-0023 §3).
    Band = 148,
    /// No band they joined musters today.
    NoBand = 149,
    /// What a palisade the polity is raising would keep from people of other settlements, for
    /// the work this session puts into it (M6c slice BK).
    Palisade = 150,
    /// Naming their choices for the council on its polling day: the content's base and how much
    /// better their first choice is than the best left out (M7a slice BO, ADR-0024 §3).
    Poll = 151,
    /// No election they heard of polls now.
    NoPoll = 152,
    /// Telling the hearth that they stand in an election, and where (M7a slice BP, ADR-0024 §4).
    Campaign = 153,
    /// Excluded: an embargo they keep forbids buying at the doors the trip would go to (M7c slice
    /// BV, ADR-0026 §1).
    Embargo = 154,
    /// The carrying a boat the household is making would save its people over the boat's life,
    /// for the work this session puts into it (M8b slice CO, third part).
    Boat = 155,
    /// The carrying a cart the household is making would save its people over the cart's life,
    /// for the work this session puts into it (M8b slice CP, third part).
    Cart = 156,
    /// The waiting a passing place would spare their household (M8b slice CQ, second part).
    Way = 157,
    /// Keeping to the gathering's word on a building their polity raises (M8d slice DC).
    Raise = 158,
    /// A batch of it is still burning (M10a slice DP): nothing to do until it is done.
    Burning = 159,
    /// The hours grinding at a neighbour's mill would spare the household, for the session's
    /// walk and wait there (M10a slice DR, fourth part).
    Mill = 160,
    /// A machine its work needs that wants more hands at it together than the household has to
    /// set to it at home: only a works, whose bell brings its crew, works one (M10a slice DT).
    NoCrew = 161,
    /// Learners enrolled with them to learn a technique they know (M10c slice EB).
    Teaching = 162,
    /// They are enrolled to learn a technique from someone (M10c slice EB).
    Study = 163,
    /// Nobody else of their settlement knows it, and no record it holds keeps it (M10c slice EC).
    Writing = 164,
    /// Their household holds a record of something they do not know (M10c slice EC).
    Reading = 165,
    /// A law keeps the sick apart: their household has someone ill, or the household they would
    /// tend at has (M10c slice EE).
    KeepApart = 166,
    /// A law keeps the stubble for those who cannot earn the harvest wage, and they could (§8 17,
    /// fourth, slice 2): what keeping it weighs with them.
    Stubble = 167,
    /// Rain on a hearth in the open, no hall of its polity standing: what it takes from company
    /// there, as from a gathering held there (§8 36, twenty-sixth; M8d slice DC's `wet_attend`).
    Rain = 168,
    /// The household's boat is held by another of it, whose plan uses it (the ferry brief §7.5):
    /// nobody else plans with it until it is drawn up free.
    BoatOut = 169,
    /// The walking a crossing the household is building would save its people over the
    /// crossing's life, for the work this session puts into it (M5c slice AW, step two).
    Crossing = 32,
    /// The work on a crossing their polity's gathering asked of their household, while it has
    /// not given its share: what keeping to the gathering's word is worth to them (M5c slice AW,
    /// step three).
    PublicWork = 33,
    // Set aside for the breadth-first slices (`docs/briefs/breadth-first.md` §7), so that slices
    // built side by side take no code twice; none is given until a slice uses it.
    /// A want of the household this would serve (clothes, light, warmth), for the hours a year
    /// having it is worth.
    Served = 34,
    /// What a big thing would bring over the years it lasts, weighed against the hours now.
    OverItsLife = 35,
    /// A trouble at home that trying might find an answer to.
    Trouble = 36,
    /// Trying for its own sake, at the work they do.
    Curiosity = 40,
    /// What people found nobody offering in the market.
    MarketShort = 37,
    /// The pay to be had where they would go.
    Pay = 38,
    /// The goods to be had where they would go.
    GoodsThere = 39,
    /// The trying led nowhere.
    NothingFound = 170,
    /// No drive to turn the machine it needs (a wheel, an engine, current).
    NoDrive = 171,
    /// One who knows it would not teach them.
    WouldNotTeach = 172,
    /// They have nothing to pay with that would be taken.
    CannotPay = 173,
    /// Nobody has any of it to spare.
    NoneSpare = 174,
}

impl Reason {
    /// Every reason, for the observer's label table.
    pub const ALL: [Reason; 115] = [
        Reason::Hunger,
        Reason::Sleep,
        Reason::Loneliness,
        Reason::FoodShortage,
        Reason::UsefulWork,
        Reason::WaterShortage,
        Reason::Walking,
        Reason::Effort,
        Reason::Darkness,
        Reason::Rest,
        Reason::Play,
        Reason::FuelShortage,
        Reason::Harvest,
        Reason::Deadline,
        Reason::Shelter,
        Reason::Tools,
        Reason::ReadyFood,
        Reason::LeanSeason,
        Reason::ForSale,
        Reason::Wages,
        Reason::NoFood,
        Reason::TooYoung,
        Reason::TooOld,
        Reason::NotInDark,
        Reason::NoPlace,
        Reason::Unreachable,
        Reason::NoHearth,
        Reason::NotTired,
        Reason::NoFire,
        Reason::NoSeed,
        Reason::NoFieldWork,
        Reason::NotShort,
        Reason::NoOneToAsk,
        Reason::NoMaterials,
        Reason::Built,
        Reason::NotNeeded,
        Reason::NoTool,
        Reason::NoInputs,
        Reason::BetterWay,
        Reason::Cheaper,
        Reason::NoOffer,
        Reason::NoWork,
        Reason::Learning,
        Reason::DoesNotKnow,
        Reason::Problem,
        Reason::Spoiling,
        Reason::NoProblem,
        Reason::TriedLately,
        Reason::WetGround,
        Reason::SnowCover,
        Reason::FrozenGround,
        Reason::Gathering,
        Reason::NoGathering,
        Reason::Objection,
        Reason::Risk,
        Reason::Regard,
        Reason::WouldNotTake,
        Reason::NothingToTake,
        Reason::TurnedBackLately,
        Reason::Duty,
        Reason::NoWatch,
        Reason::Curfew,
        Reason::Petition,
        Reason::NoPetition,
        Reason::Hurt,
        Reason::Company,
        Reason::NoPlaceToVisit,
        Reason::NoReport,
        Reason::AnotherGoes,
        Reason::Stopped,
        Reason::Crossing,
        Reason::PublicWork,
        Reason::Crowded,
        Reason::Well,
        Reason::Ill,
        Reason::Tend,
        Reason::HomeAfire,
        Reason::FireThreatens,
        Reason::HomeFlooded,
        Reason::Levee,
        Reason::Ditch,
        Reason::Band,
        Reason::NoBand,
        Reason::Palisade,
        Reason::Poll,
        Reason::NoPoll,
        Reason::Campaign,
        Reason::Embargo,
        Reason::Boat,
        Reason::Cart,
        Reason::Way,
        Reason::Raise,
        Reason::Burning,
        Reason::Mill,
        Reason::NoCrew,
        Reason::Teaching,
        Reason::Study,
        Reason::Writing,
        Reason::Reading,
        Reason::KeepApart,
        Reason::Stubble,
        Reason::Rain,
        Reason::BoatOut,
        Reason::Served,
        Reason::OverItsLife,
        Reason::Trouble,
        Reason::Curiosity,
        Reason::MarketShort,
        Reason::Pay,
        Reason::GoodsThere,
        Reason::NothingFound,
        Reason::NoDrive,
        Reason::WouldNotTeach,
        Reason::CannotPay,
        Reason::NoneSpare,
    ];

    /// The reason with this code.
    pub fn from_code(code: u16) -> Option<Reason> {
        Reason::ALL.into_iter().find(|r| *r as u16 == code)
    }

    /// Plain-English label.
    pub fn label(self) -> &'static str {
        match self {
            Reason::Hunger => "hunger",
            Reason::Sleep => "tiredness",
            Reason::Loneliness => "wanting company",
            Reason::FoodShortage => "food running short",
            Reason::UsefulWork => "useful work",
            Reason::WaterShortage => "water running short",
            Reason::Walking => "the walk",
            Reason::Effort => "effort when tired",
            Reason::Darkness => "darkness falling",
            Reason::Rest => "rest",
            Reason::Play => "play",
            Reason::FuelShortage => "firewood running short",
            Reason::Harvest => "food for the year ahead",
            Reason::Deadline => "the season will not wait",
            Reason::Shelter => "a roof before winter",
            Reason::Tools => "tools for the work",
            Reason::ReadyFood => "food to make ready",
            Reason::LeanSeason => "stores will not last to the harvest",
            Reason::ForSale => "others want it",
            Reason::Wages => "what the work is paid",
            Reason::NoFood => "no food at home",
            Reason::TooYoung => "too young",
            Reason::TooOld => "too old",
            Reason::NotInDark => "not done in the dark",
            Reason::NoPlace => "nowhere known to do it",
            Reason::Unreachable => "cannot be reached on foot",
            Reason::NoHearth => "no hearth to sit at",
            Reason::NotTired => "not tired",
            Reason::NoFire => "no fire to cook on",
            Reason::NoSeed => "no seed to sow",
            Reason::NoFieldWork => "no field needs it now",
            Reason::NotShort => "not short of food",
            Reason::NoOneToAsk => "no one nearby can spare food",
            Reason::NoMaterials => "nothing to build with at home",
            Reason::Built => "their home is built",
            Reason::NotNeeded => "nothing being built needs it",
            Reason::NoTool => "no tool for it at home",
            Reason::NoInputs => "nothing to make it from at home",
            Reason::BetterWay => "a better way to do it is at hand",
            Reason::Cheaper => "it costs less to get it from a neighbour",
            Reason::NoOffer => "nobody nearby offers what is needed",
            Reason::NoWork => "nobody nearby is hiring",
            Reason::Learning => "learning it from someone who knows",
            Reason::DoesNotKnow => "does not know how, and nobody to learn from is at it",
            Reason::Problem => "a problem at home it might answer",
            Reason::Spoiling => "before it spoils",
            Reason::NoProblem => "nothing at home calls for it",
            Reason::TriedLately => "tried something new lately",
            Reason::WetGround => "the ground too wet to work",
            Reason::SnowCover => "snow on the ground",
            Reason::FrozenGround => "the ground frozen",
            Reason::Gathering => "a say at the gathering",
            Reason::NoGathering => "no gathering is sitting",
            Reason::Objection => "taking what is not theirs",
            Reason::Risk => "the chance of being seen",
            Reason::Regard => "regard for those taken from",
            Reason::WouldNotTake => "would not take what is not theirs",
            Reason::NothingToTake => "no store within reach to take from",
            Reason::TurnedBackLately => "turned back from a store lately",
            Reason::Duty => "the duty of their office",
            Reason::NoWatch => "no watch of theirs to keep now",
            Reason::Curfew => "a curfew forbids being away from home now",
            Reason::Petition => "the petition at the hearth",
            Reason::NoPetition => "no petition they heard of sits now",
            Reason::Hurt => "a blow keeps them from work",
            Reason::Company => "those they would see there",
            Reason::NoPlaceToVisit => "no settlement they know within a day's walk",
            Reason::NoReport => "no offer elsewhere they know of is worth the walk",
            Reason::AnotherGoes => {
                "someone of their household is already on the way to buy elsewhere"
            }
            Reason::Stopped => "the observer has stopped purchases between settlements",
            Reason::Crossing => "the walking a crossing would save",
            Reason::PublicWork => "the work the gathering asked of their household",
            Reason::Crowded => "as many as there is room for are already at work on it today",
            Reason::Well => "the walking a well would save",
            Reason::Ill => "illness keeps them abed",
            Reason::Tend => "someone ill needs tending",
            Reason::HomeAfire => "a fire burns at home",
            Reason::FireThreatens => "a fire threatens a roof",
            Reason::HomeFlooded => "home is flooded",
            Reason::Levee => "what a flood bank would keep out",
            Reason::Ditch => "the water a ditch would bring the field",
            Reason::Band => "the band they said they would go with",
            Reason::NoBand => "no band they joined musters today",
            Reason::Palisade => "what a palisade would keep from outsiders",
            Reason::Poll => "naming their choices for the council",
            Reason::NoPoll => "no election they heard of polls now",
            Reason::Campaign => "telling the hearth that they stand, and where",
            Reason::Embargo => "an embargo they keep forbids buying there",
            Reason::Boat => "the carrying a boat would save",
            Reason::Cart => "the carrying a cart would save",
            Reason::Way => "the waiting a passing place would spare",
            Reason::Raise => "their share of raising a building together",
            Reason::Burning => "a batch of it is still burning",
            Reason::Mill => "the grinding a neighbour's mill would spare",
            Reason::NoCrew => "it needs more hands at it together than come to it at home",
            Reason::Teaching => "those enrolled to learn from them",
            Reason::Study => "they are enrolled to learn it",
            Reason::Writing => "nobody else of theirs knows it, and no record keeps it",
            Reason::Reading => "their household holds a record of it",
            Reason::KeepApart => "a law keeps the sick and their households apart from others",
            Reason::Stubble => "a law keeps the stubble for those who cannot earn the harvest wage",
            Reason::Rain => "rain on the hearth, with no roof over it",
            Reason::BoatOut => "the household's boat is out with another of it",
            Reason::Served => "a want of theirs it would serve",
            Reason::OverItsLife => "what it would bring over its life",
            Reason::Trouble => "a trouble it might find an answer to",
            Reason::Curiosity => "to see what comes of it",
            Reason::MarketShort => "it is short in the market",
            Reason::Pay => "the pay to be had",
            Reason::GoodsThere => "the goods to be had there",
            Reason::NothingFound => "nothing came of the trying",
            Reason::NoDrive => "nothing to drive the machine",
            Reason::WouldNotTeach => "who knows it would not teach it",
            Reason::CannotPay => "they cannot pay for it",
            Reason::NoneSpare => "there is none to spare",
        }
    }
}

/// One consideration's contribution to an option's utility, in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Term {
    /// What it is.
    pub reason: Reason,
    /// Points it added (negative for costs).
    pub points: f32,
}

/// An option as it was scored.
#[derive(Clone, Debug, PartialEq)]
pub struct Scored {
    /// The activity, by catalog index.
    pub def: u16,
    /// Its target.
    pub target: Target,
    /// Total utility, points: the sum of the terms.
    pub total: f32,
    /// The considerations, largest first.
    pub terms: Vec<Term>,
}

/// Why a person chose what they did, recorded at the moment of choice (ADR-0003).
#[derive(Clone, Debug, PartialEq)]
pub struct Receipt {
    /// When the choice was made.
    pub at: SimTime,
    /// What was chosen.
    pub chosen: Scored,
    /// The strongest alternative.
    pub runner_up: Option<Scored>,
    /// The next alternatives' totals: `(activity, total)`.
    pub others: Vec<(u16, f32)>,
    /// Options left out and why: `(activity, reason)`.
    pub excluded: Vec<(u16, Reason)>,
    /// Probability the chosen option had.
    pub probability: f32,
    /// Softmax temperature used, points.
    pub temperature: f32,
    /// Needs at the time: hunger, sleep drive, loneliness (0–1 scales), and the household's days
    /// of food and water.
    pub needs: [f32; 5],
}

/// How a person came to be in the world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// One of the founding band.
    Founder,
    /// Born here.
    Born,
    /// Brought by the observer's god tool.
    Spawned,
}

/// Why someone died. Numeric in saves: append only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    /// Not specified (the all-cause life table).
    Unspecified,
    /// Starvation.
    Starvation,
    /// In childbirth.
    Childbirth,
    /// When a building gave way around them (ADR-0009 §5).
    Collapse,
    /// Of a blow another struck (M4c slice AI, step four; ADR-0017 §3): the encounter that
    /// records who struck it.
    Violence,
    /// In a fall when a crossing gave way under them (M5c slice AW).
    Fell,
    /// Of a disease (M6a slice AZ, ADR-0021 §5): their episode names it.
    Disease,
    /// In a fire, caught asleep in a building when it was fully involved (M6b slice BC; ADR-0022
    /// §5): the fire's record names them.
    Burned,
}

impl Cause {
    /// Every cause.
    pub const ALL: [Cause; 8] = [
        Cause::Unspecified,
        Cause::Starvation,
        Cause::Childbirth,
        Cause::Collapse,
        Cause::Violence,
        Cause::Fell,
        Cause::Disease,
        Cause::Burned,
    ];

    /// The key a chronicle entry keeps it as.
    pub fn key(self) -> &'static str {
        match self {
            Cause::Unspecified => "unspecified",
            Cause::Starvation => "starvation",
            Cause::Childbirth => "childbirth",
            Cause::Collapse => "collapse",
            Cause::Violence => "violence",
            Cause::Fell => "fell",
            Cause::Disease => "disease",
            Cause::Burned => "burned",
        }
    }

    /// The cause with a key; a chronicle entry's may name the disease after a colon
    /// ("disease:cholera").
    pub fn from_key(key: &str) -> Option<Cause> {
        let key = key.split(':').next().unwrap_or(key);
        Cause::ALL.into_iter().find(|c| c.key() == key)
    }

    /// In words, as the inspector says it.
    pub fn label(self) -> &'static str {
        match self {
            Cause::Unspecified => "illness or accident",
            Cause::Starvation => "hunger",
            Cause::Childbirth => "childbirth",
            Cause::Collapse => "a building's collapse",
            Cause::Violence => "a blow struck by another",
            Cause::Fell => "a fall when a crossing gave way",
            Cause::Disease => "disease",
            Cause::Burned => "fire",
        }
    }
}

/// A person, kept forever (ADR-0003).
#[derive(Clone, Debug, PartialEq)]
pub struct PersonRecord {
    /// Permanent id.
    pub id: PermanentId,
    /// Given name.
    pub given: String,
    /// Sex.
    pub sex: Sex,
    /// Birth time.
    pub born: SimTime,
    /// Death time and cause.
    pub died: Option<(SimTime, Cause)>,
    /// When they left the world alive (their household gave up and left the valley).
    pub left: Option<SimTime>,
    /// Mother.
    pub mother: Option<PermanentId>,
    /// Father.
    pub father: Option<PermanentId>,
    /// How they came to be here.
    pub origin: Origin,
    /// Where they have lived, oldest first: each settlement (none: off the map), since when and
    /// why (ADR-0018 §2). The last is where they live now, or where they last lived.
    pub residence: Vec<Stay>,
}

impl PersonRecord {
    /// The settlement they lived in at `t` (after everything at an earlier minute), if any.
    pub fn residence_at(&self, t: SimTime) -> Option<PermanentId> {
        self.residence
            .iter()
            .take_while(|r| r.since < t)
            .last()
            .and_then(|r| r.settlement)
    }
}

/// Why someone came to live where they did, or went (ADR-0018 §2). Numeric in saves: append
/// only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResidenceWhy {
    /// Born to a household there.
    Born,
    /// One of a founding group the world was made with.
    Founder,
    /// Came from off the map: a family or an agitator the observer sent, or a wave.
    Arrived,
    /// Their household moved there from another settlement.
    Moved,
    /// Joined a household there on marrying.
    Married,
    /// Taken in by kin there when nobody older was left in their own household.
    TakenIn,
    /// Sent away by a finding.
    Exiled,
    /// Their household gave up and left the map.
    LeftMap,
    /// Their household went with others to found it (M5a slice AO).
    Founded,
    /// Their household moved there from raids on its home (M6c slice BJ, ADR-0023 §10).
    Fled,
}

impl ResidenceWhy {
    /// Every reason, in code order.
    pub const ALL: [ResidenceWhy; 10] = [
        ResidenceWhy::Born,
        ResidenceWhy::Founder,
        ResidenceWhy::Arrived,
        ResidenceWhy::Moved,
        ResidenceWhy::Married,
        ResidenceWhy::TakenIn,
        ResidenceWhy::Exiled,
        ResidenceWhy::LeftMap,
        ResidenceWhy::Founded,
        ResidenceWhy::Fled,
    ];

    /// Its code in saves.
    pub fn code(self) -> u8 {
        self as u8
    }

    /// The reason with a code.
    pub fn from_code(code: u8) -> Option<ResidenceWhy> {
        ResidenceWhy::ALL.get(usize::from(code)).copied()
    }

    /// In words, as the inspector says it.
    pub fn words(self) -> &'static str {
        match self {
            ResidenceWhy::Born => "born there",
            ResidenceWhy::Founder => "came with a founding group",
            ResidenceWhy::Arrived => "came from beyond the map",
            ResidenceWhy::Moved => "moved there with their household",
            ResidenceWhy::Married => "married into a household there",
            ResidenceWhy::TakenIn => "taken in by kin there",
            ResidenceWhy::Exiled => "sent away by a finding",
            ResidenceWhy::LeftMap => "left with their household",
            ResidenceWhy::Founded => "went with others to found it",
            ResidenceWhy::Fled => "fled raids with their household",
        }
    }
}

/// One stay in someone's residence history (ADR-0018 §2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stay {
    /// The settlement, or none: off the map.
    pub settlement: Option<PermanentId>,
    /// From when.
    pub since: SimTime,
    /// Why.
    pub why: ResidenceWhy,
}

/// What happened, in the chronicle. Numeric in saves: append only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChronicleKind {
    /// A founding band arrived: `people` lists them, `number` is their count.
    BandArrived,
    /// A settlement was founded: `settlement` and its `place`.
    SettlementFounded,
    /// A settlement's food ran short: `number` is the days of food left.
    FoodRanShort,
    /// A settlement had enough food again: `number` is the days of food in store.
    FoodRecovered,
    /// A settlement sowed its first field: `people` names who finished it.
    FirstSowing,
    /// A settlement's harvest was in: `number` is the grain threshed, kilograms.
    HarvestIn,
    /// A settlement's first home was roofed: `people` names who finished it.
    FirstRoof,
    /// A child was born: `people` is the child, its mother and (if known) its father.
    Born,
    /// Someone died: `people` is them, `number` their age in years and `name` the cause's key
    /// ([`Cause::key`]).
    Died,
    /// Two people became partners: `people` is the woman and the man, `number` where they live
    /// ([`Moved`] as a number).
    Paired,
    /// Children left without an older member of their household went to live with kin or
    /// neighbours: `people` is the eldest of the household that took them in, then the children.
    TakenIn,
    /// A household gave up and left the valley: `people` is its members, eldest first,
    /// `number` how many they were, and `name` the settlement they left (empty before
    /// 2026-10-07, and when they had none).
    Left,
    /// The first trail out of a settlement was worn in: `number` is its length, metres, and
    /// `place` its middle.
    FirstTrail,
    /// The observer sent a family (god tool): `people` is the family, the mother and father first,
    /// and `number` how many they are.
    FamilyArrived,
    /// A household set up a workshop (slice J): `people` is who founded it, `firm` the workshop
    /// and `name` the good it makes.
    WorkshopOpened,
    /// A workshop closed: `people` is who founded it, `firm` the workshop, `name` the good it
    /// made and `number` why ([`crate::firm::Exit`] as a number).
    WorkshopClosed,
    /// Someone found a technique (ADR-0008 §3): `people` is the finder, then whoever of another
    /// household showed them a part of it (slice B19), `name` the technique and `number` what kind
    /// of find it was: [`FOUND_FIRST_ANYWHERE`], [`FOUND_FIRST_HERE`], [`FOUND_AGAIN`] or
    /// [`FOUND_KNOWN_HERE`].
    TechniqueFound,
    /// Someone learnt a craft by working beside someone who knew it (ADR-0008 §4): `people` is
    /// the learner and the teacher, `name` the technique.
    TechniqueLearned,
    /// The last person in a settlement who knew a technique died or left (ADR-0008 §5): `people`
    /// is them, `name` the technique, and `number` flags: 1 if someone there still knows of it or
    /// is learning it, 2 if goods or buildings made with it remain.
    TechniqueLost,
    /// The observer introduced a technique (god tool, ADR-0008 §6): `people` is the person,
    /// `name` the technique, `number` 1 if they only heard of it.
    TechniqueIntroduced,
    /// A building, or a part of it, gave way (ADR-0009 §5): `people` is the eldest of its
    /// household then those it killed, `place` the building, `number` how many it killed, and
    /// `name` what gave way, under what and why, in words ("longhouse lost its loft: the joists
    /// broke under 1.9 t of grain; they were poorly made").
    BuildingFailed,
    /// A settlement found a deposit (ADR-0010 §1): `people` is who found it, `place` the body,
    /// and `name` what was found in words ("clay showing at the surface").
    DepositFound,
    /// The observer laid down a deposit (the god tool, ADR-0010 §1): `place` the body, `settlement`
    /// the nearest settlement if any, and `name` what it is in words ("clay under the ground").
    DepositPlaced,
    /// A month, a winter or a year of weather on the valley floor stood out against what it
    /// usually brings (ADR-0012): `number` says what stood out ([`civ_land::weather::stood_out`]
    /// flags) and `name` says it in words ("October was wet and cold on the valley floor: 168 mm
    /// fell, 2.1 times what October usually brings; a mean of 3.5 °C, 6.0 °C below its usual.").
    Weather,
    /// Someone put a law to the gathering (ADR-0013 §3, stage 1): `people` is the sponsor,
    /// `number` the levy share, and `name` what they proposed and why, in words ("a common
    /// store, a tenth of each harvest, because food ran short").
    LawProposed,
    /// A gathering decided on a law (ADR-0013 §3, stage 3): `people` is the sponsor, `number`
    /// how it went ([`crate::polity::Outcome`] as a number) and `name` the whole of it in words
    /// ("The gathering at Ashford passed a common store, a tenth of each harvest: 14 for, 3
    /// against; 19 of 40 adults came.").
    LawDecided,
    /// A law naming someone lapsed because they died or left: `people` is them, `name` it in
    /// words ("Ada no longer keeps the common store at Ashford: they died.").
    LawLapsed,
    /// Someone was seen taking food from another household's store (M4b slice AA): `people` is
    /// the taker and then those who saw, `number` the kilograms taken, and `name` the rest in
    /// words ("took 12 kg of grain from the household of Rilla; Bram saw it.").
    Taking,
    /// A demand to give back what was taken ended (ADR-0015 §5): `people` is the taker, `number`
    /// the obligation's standing ([`crate::crime::Standing`] as a number), and `name` it in words
    /// ("The household of Tam gave back the food taken from the household of Rilla.").
    Restitution,
    /// Someone brought a case before the gathering (M4b slice AB, ADR-0015 §4): `people` is the
    /// one who brought it and then the accused, `number` how many witnesses its accounts come
    /// from, and `name` the rest in words ("brought a case before the gathering at Ashford: that
    /// Tam took food from their household, on the word of Bram.").
    CaseBrought,
    /// The gathering heard a case, or it lapsed: `people` is the one who brought it and the
    /// accused, `number` the case's stage ([`crate::crime::CaseStage`] as a number), and `name`
    /// the whole of it in words.
    CaseHeard,
    /// The custom changed by its own procedure (M4c slice AF, ADR-0017 §1: an amendment, not a
    /// replacement): `people` is the sponsor, `number` the custom's version now, and `name` the
    /// whole of it in words ("The custom at Ashford changed by its own procedure, on Ada's
    /// proposal: from now on, the elders of its households ...").
    CustomAmended,
    /// A faction called on everyone to stand with its body in place of the gathering's (M4c slice
    /// AI): `people` is its organizer, `name` the whole of it in words.
    RevoltCalled,
    /// The custom was taken from the gathering, not amended (M4c slice AI, ADR-0017 §1: a
    /// replacement): `people` is the one who called it, `number` the custom's version now, and
    /// `name` the whole of it in words.
    CustomTaken,
    /// A faction's call to stand with its body came to nothing (M4c slice AI): `people` is the
    /// one who called it, `name` the whole of it in words.
    RevoltFailed,
    /// One who keeps the watch called on the others to take the deciding for it (M4c slice AI,
    /// step three): `people` is the one who called it, `name` the whole of it in words.
    CoupCalled,
    /// A call for the watch to take the deciding came to nothing (M4c slice AI, step three):
    /// `people` is the one who called it, `name` the whole of it in words.
    CoupFailed,
    /// One who keeps the watch came to take what a refused finding owed (M4c slice AI, step four;
    /// research 06-10 §4.C): `people` is the watcher, then the household's elder; `number` the
    /// food taken, kcal; `name` the whole of it in words, who met them how and every blow.
    Encounter,
    /// One recorded influence (M4c slice AJ, ADR-0016 §5): the observer reached someone by a god
    /// tool. `people` is whom it reached; `number` the tool, by [`crate::influence::InfluenceKind`]
    /// code; `name` what followed their name, in words (" that a gathering meets …", " of common
    /// provision.").
    Influence,
    /// A draw a blessing or a curse turned (M4c slice AJ): `people` is whose draw it was;
    /// `number` the influence's number; `name` what followed their name, in words (" was spared
    /// a death by illness or accident: the observer's blessing turned the draw.").
    InfluenceTurned,
    /// A household moved to another settlement (M5a slice AN, ADR-0018 §5): `people` are its
    /// members, eldest first as they were; `settlement` and `name` where it went; `number` how
    /// many.
    Moved,
    /// Households gathered to found a settlement (M5a slice AO): `people` are the organizing
    /// household's members; `settlement` the one they would leave, or for a founding the one
    /// founded; `pos` the site; `number` what happened ([`CoalitionStep`]); `name` the settlement
    /// left, for a founding, else empty.
    Coalition,
    /// Two polities' people met to seek terms, or an agreement between their polities came into
    /// force, failed or ended (M5c slice AU, ADR-0020 §6): `people` are the two who met, side 0's
    /// first; `settlement` side 0's; `number` the step ([`AgreementStep`]); `name` the sentence.
    Agreement,
    /// A crossing over water opened or gave way (M5c slice AW): `people` its owner's household
    /// or whoever was on it; `place` its middle; `number` the step ([`CrossingStep`]); `name` the
    /// sentence.
    Crossing,
    /// A well met water, was given up dry, or fell in (M6a slice AY, step three): `people` who
    /// finished or found it; `place` the well; `number` the step ([`WellStep`]); `name` the
    /// sentence.
    Well,
    /// An outbreak began or ended (M6a slice AZ, step three; ADR-0015 §8): `people` its first
    /// case, when it began; `settlement` where; `number` the step ([`OutbreakStep`]); `name` the
    /// sentence, with its counts when it ended.
    Outbreak,
    /// The first of a household came to suspect a source of water it draws at (M6a slice BA,
    /// ADR-0021 §6-§7): `people` who; `settlement` where; `number` the source's place number;
    /// `name` the rest of the sentence, with the counts.
    Suspicion,
    /// A building burned out, or a fire spread from one building to another or ended (M6b slice
    /// BC, ADR-0022 §13): `people` the household whose building burned, its eldest first;
    /// `settlement` where; `place` the building; `number` the step ([`FireStep`]); `name` the
    /// sentence, with its counts.
    Fire,
    /// A river spilled its banks and inundated ground (M6b slice BF).
    Flood,
    /// High winds tore roofs or coverings (M6b slice BF).
    StormDamage,
    /// A household finished digging an irrigation ditch to its field (M6b slice BG): `people` is
    /// who dug its last, `place` its middle, and `name` the sentence.
    Ditch,
    /// A band met those of another settlement who stood against it, or found nobody (M6c slice
    /// BJ, ADR-0023 §4): `people` is the one who called it, then the household's elder; `place`
    /// the household's home; `number` the food taken, kcal; `name` the sentence.
    Raid,
    /// A household moved away from raids on its home (M6c slice BJ, ADR-0023 §10): as `Moved`.
    Fled,
    /// A palisade a polity raised stood whole (M6c slice BK, ADR-0023 §6): `people` is who set
    /// its last posts, `settlement` whose it is, `place` its centre, `number` its length in
    /// metres, and `name` the sentence.
    Enclosure,
    /// A polity took another in, by annexation or by agreement (M6c slice BM, ADR-0023 §9):
    /// `settlement` the seat of the one taken in, `place` its hearth, `number` how
    /// ([`crate::polity::HeldHow`]'s code), and `name` the sentence.
    PolityJoined,
    /// A settlement a polity had taken in became a polity of its own, by a revolt there (M6c
    /// slice BM, ADR-0023 §9): `people` is who called it, `settlement` the settlement, `place`
    /// its hearth, and `name` the sentence.
    Seceded,
    /// A lot drew who holds an office filled by lot (M7a slice BN, ADR-0024 §2): `people` is who
    /// it fell to, `settlement` the polity's seat, `number` how many put their names in, and
    /// `name` the sentence.
    LotDrawn,
    /// A council's election was called (M7a slice BO, ADR-0024 §3): `people` is who knew first,
    /// `settlement` the polity's seat, `number` the seats, and `name` the sentence.
    ElectionCalled,
    /// A council's election ended, its winners seated or failed (M7a slice BO): `people` is who
    /// were seated, `settlement` the polity's seat, `number` how many, and `name` the sentence.
    ElectionHeld,
    /// Two factions' organizers agreed an alliance for an election (M7a slice BQ): `people` the
    /// two organizers.
    AllianceMade,
    /// A polity's mint struck its first coin, or coin of other terms than the last it struck (M7d
    /// slice CE, ADR-0027 §6): `people` is its keeper, `settlement` the polity's seat, `place` its
    /// hearth, `number` the pieces struck, and `name` the sentence.
    CoinStruck,
    /// A household finished making a boat (M8b slice CO, third part): `people` is who finished
    /// it, `settlement` the household's, `place` the bank where it is drawn up, and `name` the
    /// sentence.
    BoatMade,
    /// A household finished making a cart (M8b slice CP, third part): `people` is who finished
    /// it, `settlement` the household's, `place` its door, and `name` the sentence.
    CartMade,
    /// A building found standing on a plan's reserved ground was taken down (M8c slice CV,
    /// second part): `people` is its household's elder, `settlement` its, `place` where it
    /// stood, and `name` the sentence.
    TakenDown,
    /// A household finished laying a line of track (M10b slice DV, fifth part): `people` is its
    /// elder, `settlement` the household's, `place` the line's first cell, and `name` the
    /// sentence.
    LineLaid,
    /// A household's line opened its stations (M10b slice DX, second part): `people` is its
    /// elder, `settlement` the household's, `place` the line's first cell, and `name` the
    /// sentence.
    StationsOpened,
    /// Someone wrote down a technique, or copied a record of one for kin (M10c slice EC, second
    /// part): `people` is the writer, `settlement` theirs, and `name` the sentence.
    RecordWritten,
    /// A record of a technique was lost (M10c slice EC, second part): burned with the building
    /// that kept it; `people` is its writer, `settlement` the holder's, and `name` the sentence.
    RecordLost,
    /// A polity's sewer fell in where its walls wore through, or its people relined it so that it
    /// carries again (ADR-0044 §5; backlog D, fifth item): `people` is the elder of the household
    /// that finished the relining (none for a collapse), `settlement` the polity's seat, `place`
    /// the stretch that fell in or was rebuilt last, `number` the step ([`SewerStep`]), and `name`
    /// the sentence.
    Sewer,
    /// A way a polity's gathering asked for was finished (M8b slice CQ, third part's "Not yet";
    /// backlog D, sixth item), found grown over or cleared again (fourteenth item), or a
    /// household's long way for its carts was cleared (fourteenth item): `people` is the elder of
    /// the household whose work finished it (nobody for one found grown over), `settlement` the
    /// polity's seat or the household's settlement, `place` the way's first cell, `number` the
    /// step ([`WayStep`]), and `name` the sentence.
    Way,
    /// A conveyance was laid whole, so that it carries (backlog D, twelfth item; the fifth item's
    /// "Not yet"): a polity's sewer laid by law, a gasworks' main, or a line of current, a
    /// station's own or one strung by law, or a telegraph wire an office strung (fifteenth item).
    /// `people` is the elder of the household whose work laid its last length, `settlement` the
    /// polity's seat or that household's settlement, `place` the far end of its route, `number`
    /// which conveyance ([`Conveyance`]), and `name` the sentence.
    ConveyanceLaid,
    /// A household took up a boat or cart nobody was left to take, made or half made, rather than
    /// make one of its own (backlog D, seventeenth item; the eleventh item's "Not yet"): `people`
    /// is the household's elder, `settlement` the household's, `place` where it stands, `number`
    /// what it took up ([`TakenUp`]), and `name` the sentence.
    VehicleTakenUp,
    /// A household took up a line of track nobody was left to keep, with the wagons and engines
    /// nobody held standing at its ends, rather than lay one of its own (backlog D, nineteenth
    /// item; the eighteenth item's "Not yet"): `people` is the household's elder, `settlement`
    /// the household's, `place` the line's end beside its home, `number` how many wagons and
    /// engines it took up with the line, and `name` the sentence.
    LineTakenUp,
    /// A road line's runs were posted, passed with its motor cart to the household its keeper's
    /// people joined, or ended (backlog D, twenty-second item): `people` is the elder of the
    /// household that posts or took over its runs, or that stopped them (none where nobody was
    /// left to run them), `settlement` that household's or, with none, the settlement whose hearth
    /// lies nearest its door, `place` the door its runs leave from, `number` the step
    /// ([`RoadStep`]), and `name` the sentence.
    RoadLine,
    /// Someone a gathering's finding sent away left the valley, with nowhere among their kin to
    /// go (M4b slice AB, ADR-0015 §5): `people` is the one sent away, `settlement` where they
    /// lived, `place` where they were, `number` 1, and `name` that settlement's name. Before
    /// 2026-11-23 such a leaving was told as a household's ([`ChronicleKind::Left`]).
    Exiled,
    /// A household whose hunger brought it to weigh leaving stayed (giving up, slice 1's "Not
    /// yet"): `people` is the household's elder, `settlement` the household's, `place` none,
    /// `number` 1 where it stayed over another plan it could carry out or 2 where staying was all
    /// it could do, and `name` that settlement's name. Told once in `stayed_told_days`.
    Stayed,
    /// A household that gave up left goods behind it could not carry (giving up, brief §3.4,
    /// §9.4(a); plan §8 30, fifth item): `people` its members as it set off, `settlement` the one
    /// it moved to (none where it left by the map's edge), `place` its old home, `number` the
    /// kilograms left, and `name` that settlement's name.
    LeftBehind,
    /// The observer took what was left in a deposit out of the ground (the god tool, ADR-0010 §1
    /// amended 2026-12-03): `place` the body, `settlement` the nearest settlement if any, `number`
    /// the influence's number, and `name` what was taken in words ("4200 kg of clay left near
    /// Heronbank").
    DepositRemoved,
    /// A world saved before the content laid down bodies of some good gained them as it was loaded
    /// (B18): `number` the bodies, and `name` the good in words ("iron ore").
    DepositsGained,
    /// What a labelled scenario's founders found in place on the first day, or were not given and
    /// why (slice B10): `settlement` theirs, `place` where a mill or a home stands, `number` 1 for
    /// a thing in place and 0 for one refused, and `name` the whole sentence.
    Equipped,
}

/// What happened to a road line, in a [`ChronicleKind::RoadLine`] entry. Numeric in saves: append
/// only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoadStep {
    /// Its keeper posted its runs.
    Posted = 0,
    /// Its runs passed with its motor cart to the household its keeper's people joined.
    Passed = 1,
    /// Its runs stopped: nobody rode them in a year, its cart was gone, or nobody was left to run
    /// them.
    Ended = 2,
}

/// What happened in a flood, in a [`ChronicleKind::Flood`] entry. Numeric in saves: append only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FloodStep {
    /// River overflowed banks / inundation began.
    Inundated = 0,
    /// Floodwaters receded.
    Receded = 1,
    /// A flood bank a polity's gathering asked for was finished (M6b slice BG).
    BankBuilt = 2,
    /// A flood bank a polity built gave way, piped through or washed down (M6b slice BG).
    BankGaveWay = 3,
    /// A polity's flood bank was found to want mending, and its households were asked their
    /// shares of the work (M6b slice BG).
    BankWantsMending = 4,
    /// A polity's flood bank was mended (M6b slice BG).
    BankMended = 5,
}

/// What happened in a storm, in a [`ChronicleKind::StormDamage`] entry. Numeric in saves: append only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StormStep {
    /// A roof covering was damaged or torn off by wind.
    Damaged = 0,
}

/// What happened in a fire, in a [`ChronicleKind::Fire`] entry. Numeric in saves: append only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FireStep {
    /// A building burned out, its fire having reached no other.
    Burned = 0,
    /// A fire reached a second building: a conflagration began.
    Spread = 1,
    /// A conflagration's last fire burned out.
    Ended = 2,
    /// The previous calendar month's unintended household-fire escapes and outcomes.
    Month = 3,
    /// A crew pulled a threatened building down.
    Pulled = 4,
}

/// What happened to an outbreak, in a [`ChronicleKind::Outbreak`] entry. Numeric in saves:
/// append only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutbreakStep {
    Began = 0,
    Ended = 1,
}

/// What happened to a well, in a [`ChronicleKind::Well`] entry. Numeric in saves: append only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WellStep {
    /// Its shaft met water and it was lined: it is in use.
    Opened = 0,
    /// It was dug as deep as its diggers would go and met no water: it was given up.
    GivenUp = 1,
    /// Its lining rotted through and the shaft fell in.
    FellIn = 2,
    /// Its household made it a lid and curb (M6a slice BA).
    Covered = 3,
    /// Its rotting lining was relined, so that it is sound again (backlog D, second item's "Not
    /// yet").
    Relined = 4,
}

/// What happened to a sewer, in a [`ChronicleKind::Sewer`] entry. Numeric in saves: append only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SewerStep {
    /// A stretch of it wore through and fell in.
    Collapsed = 0,
    /// The last of its stretches that had fallen in was relined: nothing of it is broken now.
    Mended = 1,
    /// What settled in it first turned homes' drains away, so that they back up (backlog D, fifth
    /// item's "Not yet").
    Blocked = 2,
    /// Its polity's gathering asked its people to mend it: to reline it where it fell in, or clear
    /// what settled in it (backlog D, fifth item's "Not yet").
    MendAsked = 3,
}

/// What happened to a way, in a [`ChronicleKind::Way`] entry. Numeric in saves: append only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WayStep {
    /// A passing place a polity's gathering asked for was cleared to its full width: two carts
    /// pass there.
    PassingPlaceCleared = 0,
    /// A passing place a polity keeps under the law that cleared it was found grown over, and
    /// clearing it again was asked of its households (backlog D, fourteenth item).
    PassingPlaceOvergrown = 1,
    /// A passing place a polity keeps was cleared again to its full width after growing over:
    /// two carts pass there again (backlog D, fourteenth item).
    PassingPlaceClearedAgain = 2,
    /// A household finished clearing a long way it laid for its carts near its home (backlog D,
    /// fourteenth item).
    ApproachCleared = 3,
}

/// Which conveyance was laid whole, in a [`ChronicleKind::ConveyanceLaid`] entry. Numeric in saves:
/// append only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Conveyance {
    /// A polity's sewer, laid by its households under its law: homes beside it can drain to it.
    Sewer = 0,
    /// A gasworks' main, laid by its own household: homes along it can take gas.
    GasMain = 1,
    /// A line of current, strung by its station's household or by a polity's households under its
    /// law: homes along it can be lit by wire.
    LineOfCurrent = 2,
    /// A telegraph wire, strung by an office's household to another office (backlog D, fifteenth
    /// item): the two offices can send messages along it.
    Telegraph = 3,
}

/// What a household took up, in a [`ChronicleKind::VehicleTakenUp`] entry. Numeric in saves:
/// append only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TakenUp {
    /// A boat, made, drawn up on a bank.
    Boat = 0,
    /// A boat half made, on the bank where it was being worked.
    BoatHalfMade = 1,
    /// A cart, made.
    Cart = 2,
    /// A cart half made, where it was being worked.
    CartHalfMade = 3,
}

/// What happened to a crossing, in a [`ChronicleKind::Crossing`] entry. Numeric in saves:
/// append only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrossingStep {
    /// It was finished and opened to walkers.
    Opened = 0,
    /// It gave way.
    Failed = 1,
}

/// What happened to an agreement, in a [`ChronicleKind::Agreement`] entry. Numeric in saves:
/// append only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgreementStep {
    /// The two who met agreed on terms to put to their gatherings.
    Agreed = 0,
    /// They parted with none.
    NoTerms = 1,
    /// Both gatherings passed it and each side heard of the other's decision.
    InForce = 2,
    /// It failed before coming into force.
    Failed = 3,
    /// Its term ran out, or a law of one side ended it.
    Ended = 4,
    /// A payment it owes was handed over at the other's hearth (M5c slice AV).
    Delivered = 5,
    /// A payment it owes was missed, its cause told.
    Missed = 6,
}

/// What happened to a coalition, in a [`ChronicleKind::Coalition`] entry. Numeric in saves:
/// append only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoalitionStep {
    /// It began to gather households.
    Began = 0,
    /// Its time came and it lacked food to go.
    LackedFood = 1,
    /// Its time came and it lacked seed.
    LackedSeed = 2,
    /// Its organizer gave the plan up.
    GaveUp = 3,
    /// It went and founded its settlement.
    Founded = 4,
}

impl CoalitionStep {
    /// The step numbered `n`.
    pub fn from_number(n: f64) -> Option<CoalitionStep> {
        [
            CoalitionStep::Began,
            CoalitionStep::LackedFood,
            CoalitionStep::LackedSeed,
            CoalitionStep::GaveUp,
            CoalitionStep::Founded,
        ]
        .get(n.round().max(0.0) as usize)
        .copied()
    }
}

/// Where a new couple went to live, in a [`ChronicleKind::Paired`] entry. Numeric in saves: append
/// only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moved {
    /// They set up a household of their own.
    NewHousehold = 0,
    /// The woman moved into the man's household.
    HerToHis = 1,
    /// The man moved into the woman's household.
    HisToHers = 2,
    /// They already lived together.
    Stayed = 3,
}

impl Moved {
    /// The value with this number.
    pub fn from_number(n: f64) -> Moved {
        match n.round() as i64 {
            1 => Moved::HerToHis,
            2 => Moved::HisToHers,
            3 => Moved::Stayed,
            _ => Moved::NewHousehold,
        }
    }
}

/// A couple, kept forever (research 04-08 §5.1: a union is its own record, not a household).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Union {
    /// The woman.
    pub woman: PermanentId,
    /// The man.
    pub man: PermanentId,
    /// When they became partners.
    pub since: SimTime,
    /// When it ended (one of them died), if it has.
    pub ended: Option<SimTime>,
}

/// A chronicle entry: structured facts, rendered to text when read (ADR-0003).
#[derive(Clone, Debug, PartialEq)]
pub struct ChronicleEvent {
    /// Sequence number, from 1.
    pub seq: u64,
    /// When it happened.
    pub at: SimTime,
    /// What happened.
    pub kind: ChronicleKind,
    /// The people involved.
    pub people: Vec<PermanentId>,
    /// The settlement involved.
    pub settlement: Option<PermanentId>,
    /// Where, metres.
    pub place: Option<(f32, f32)>,
    /// A number the entry reports.
    pub number: f64,
    /// A name the entry reports (for example a settlement's).
    pub name: String,
    /// The firm the entry is about (slice J).
    pub firm: Option<PermanentId>,
}

/// A find (ADR-0008 §3) that is the first anywhere: the `number` of a `TechniqueFound` entry.
pub const FOUND_FIRST_ANYWHERE: i64 = 2;
/// A find that is the first in the finder's settlement, of a technique known elsewhere.
pub const FOUND_FIRST_HERE: i64 = 1;
/// A find of a technique lost in the finder's settlement before.
pub const FOUND_AGAIN: i64 = 0;
/// A find of a technique others in the finder's settlement already knew.
pub const FOUND_KNOWN_HERE: i64 = 3;

/// A piece of rendered chronicle text.
#[derive(Clone, Debug, PartialEq)]
pub enum Span {
    /// Plain text.
    Text(String),
    /// A link to a person.
    Person(PermanentId, String),
    /// A link to a settlement.
    Settlement(PermanentId, String),
    /// A link to a firm (slice J).
    Firm(PermanentId, String),
}

/// Renders an entry. `name_of` gives a person's name (alive or dead).
pub fn render(event: &ChronicleEvent, name_of: &dyn Fn(PermanentId) -> String) -> Vec<Span> {
    let person = |i: usize| event.people.get(i).map(|&id| Span::Person(id, name_of(id)));
    match event.kind {
        ChronicleKind::Born => {
            let Some(child) = person(0) else {
                return vec![Span::Text("A child was born.".to_owned())];
            };
            let mut spans = vec![child, Span::Text(" was born".to_owned())];
            match (person(1), person(2)) {
                (Some(mother), Some(father)) => {
                    spans.push(Span::Text(" to ".to_owned()));
                    spans.push(mother);
                    spans.push(Span::Text(" and ".to_owned()));
                    spans.push(father);
                }
                (Some(mother), None) => {
                    spans.push(Span::Text(" to ".to_owned()));
                    spans.push(mother);
                }
                _ => {}
            }
            spans.push(Span::Text(".".to_owned()));
            spans
        }
        ChronicleKind::Died => {
            let Some(who) = person(0) else {
                return vec![Span::Text("Someone died.".to_owned())];
            };
            let age = age_text(event.number);
            let how = match Cause::from_key(&event.name) {
                Some(Cause::Starvation) => format!(" died of hunger, {age}."),
                Some(Cause::Childbirth) => format!(" died in childbirth, {age}."),
                Some(Cause::Collapse) => format!(" died when a building gave way, {age}."),
                Some(Cause::Violence) => format!(" died of a blow, {age}."),
                Some(Cause::Fell) => format!(" fell when a crossing gave way, and died, {age}."),
                Some(Cause::Disease) => match event.name.split_once(':') {
                    Some((_, what)) if !what.is_empty() => format!(" died of {what}, {age}."),
                    _ => format!(" died of a disease, {age}."),
                },
                _ => format!(" died, {age}."),
            };
            vec![who, Span::Text(how)]
        }
        ChronicleKind::Paired => {
            let (Some(woman), Some(man)) = (person(0), person(1)) else {
                return vec![Span::Text("Two people became partners.".to_owned())];
            };
            let mut spans = vec![
                woman.clone(),
                Span::Text(" and ".to_owned()),
                man.clone(),
                Span::Text(" became partners".to_owned()),
            ];
            match Moved::from_number(event.number) {
                Moved::NewHousehold => spans.push(Span::Text(
                    " and set up a household of their own".to_owned(),
                )),
                Moved::HerToHis => {
                    spans.push(Span::Text("; ".to_owned()));
                    spans.push(woman);
                    spans.push(Span::Text(" moved into his household".to_owned()));
                }
                Moved::HisToHers => {
                    spans.push(Span::Text("; ".to_owned()));
                    spans.push(man);
                    spans.push(Span::Text(" moved into her household".to_owned()));
                }
                Moved::Stayed => {}
            }
            // Partners of two settlements (M5a slice AM): where they settled is named.
            if !event.name.is_empty() {
                spans.push(Span::Text(" in ".to_owned()));
                spans.push(settlement(event));
            }
            spans.push(Span::Text(".".to_owned()));
            spans
        }
        ChronicleKind::Coalition => {
            let who = person(0).unwrap_or_else(|| Span::Text("a household".to_owned()));
            match CoalitionStep::from_number(event.number) {
                Some(CoalitionStep::Began) => vec![
                    Span::Text("The household of ".to_owned()),
                    who,
                    Span::Text(format!(
                        " began gathering households to found a settlement{}",
                        event.name
                    )),
                    settlement(event),
                    Span::Text(".".to_owned()),
                ],
                Some(step @ (CoalitionStep::LackedFood | CoalitionStep::LackedSeed)) => vec![
                    Span::Text("The households gathered by the household of ".to_owned()),
                    who,
                    Span::Text(format!(
                        " held too little {} to go and found their settlement yet.",
                        if step == CoalitionStep::LackedFood {
                            "food"
                        } else {
                            "seed"
                        }
                    )),
                ],
                Some(CoalitionStep::GaveUp) => vec![
                    Span::Text("The household of ".to_owned()),
                    who,
                    Span::Text(" gave up gathering households to found a settlement.".to_owned()),
                ],
                Some(CoalitionStep::Founded) => vec![
                    Span::Text("The household of ".to_owned()),
                    who,
                    Span::Text(event.name.clone()),
                    settlement(event),
                    Span::Text(".".to_owned()),
                ],
                None => vec![Span::Text(
                    "Households gathered to found a settlement.".to_owned(),
                )],
            }
        }
        ChronicleKind::Moved | ChronicleKind::Fled => {
            let fled = event.kind == ChronicleKind::Fled;
            let Some(eldest) = person(0) else {
                return vec![Span::Text(
                    if fled {
                        "A household fled raids."
                    } else {
                        "A household moved away."
                    }
                    .to_owned(),
                )];
            };
            let n = event.number.round() as i64;
            let verb = if fled { "fled raids to" } else { "moved to" };
            let mut spans = vec![Span::Text("The household of ".to_owned()), eldest];
            spans.push(Span::Text(if n > 1 {
                format!(" ({n} people) {verb} ")
            } else {
                format!(" {verb} ")
            }));
            spans.push(settlement(event));
            spans.push(Span::Text(".".to_owned()));
            spans
        }
        ChronicleKind::Left => {
            let Some(eldest) = person(0) else {
                return vec![Span::Text("A household left.".to_owned())];
            };
            let n = event.number.round() as i64;
            let mut spans = vec![Span::Text("The household of ".to_owned()), eldest];
            spans.push(Span::Text(if n > 1 {
                format!(" ({n} people) gave up and left ")
            } else {
                " gave up and left ".to_owned()
            }));
            // Entries made before 2026-10-07 kept no name: they left the valley.
            if event.name.is_empty() {
                spans.push(Span::Text("the valley".to_owned()));
            } else {
                spans.push(settlement(event));
            }
            spans.push(Span::Text(".".to_owned()));
            spans
        }
        ChronicleKind::Exiled => {
            let Some(who) = person(0) else {
                return vec![Span::Text("Someone was sent away by a finding.".to_owned())];
            };
            let mut spans = vec![who, Span::Text(" was sent from ".to_owned())];
            spans.push(settlement(event));
            spans.push(Span::Text(" by a finding and left the valley.".to_owned()));
            spans
        }
        ChronicleKind::Stayed => {
            let Some(eldest) = person(0) else {
                return vec![Span::Text("A hungry household stayed.".to_owned())];
            };
            let trapped = event.number.round() as i64 == 2;
            let mut spans = vec![Span::Text("The household of ".to_owned()), eldest];
            spans.push(Span::Text(if trapped {
                " would have left ".to_owned()
            } else {
                " weighed leaving ".to_owned()
            }));
            spans.push(settlement(event));
            spans.push(Span::Text(if trapped {
                " but could go nowhere, and stayed.".to_owned()
            } else {
                " and stayed.".to_owned()
            }));
            spans
        }
        ChronicleKind::LeftBehind => {
            let kg = event.number.max(0.0).round() as i64;
            let mut spans = match person(0) {
                Some(eldest) => vec![Span::Text("The household of ".to_owned()), eldest],
                None => vec![Span::Text("A household".to_owned())],
            };
            spans.push(Span::Text(format!(" left {kg} kg of goods behind")));
            if event.settlement.is_some() {
                spans.push(Span::Text(" on moving to ".to_owned()));
                spans.push(settlement(event));
                spans.push(Span::Text(".".to_owned()));
            } else {
                spans.push(Span::Text(" on leaving the valley.".to_owned()));
            }
            spans
        }
        ChronicleKind::TakenIn => {
            let Some(taker) = person(0) else {
                return vec![Span::Text("Children were taken in.".to_owned())];
            };
            let children: Vec<Span> = (1..event.people.len()).filter_map(person).collect();
            let mut spans = Vec::new();
            for (i, c) in children.iter().enumerate() {
                if i > 0 {
                    spans.push(Span::Text(
                        if i + 1 == children.len() {
                            " and "
                        } else {
                            ", "
                        }
                        .to_owned(),
                    ));
                }
                spans.push(c.clone());
            }
            spans.push(Span::Text(" went to live in the household of ".to_owned()));
            spans.push(taker);
            spans.push(Span::Text(".".to_owned()));
            spans
        }
        ChronicleKind::BandArrived => vec![Span::Text(format!(
            "A band of {} people arrived.",
            event.number as u64
        ))],
        ChronicleKind::SettlementFounded => {
            let mut spans = vec![Span::Text("They made camp at ".to_owned())];
            spans.push(settlement(event));
            spans.push(Span::Text(".".to_owned()));
            spans
        }
        ChronicleKind::FoodRanShort => vec![
            Span::Text("Food ran short at ".to_owned()),
            settlement(event),
            Span::Text(format!(": {} left.", days_text(event.number))),
        ],
        ChronicleKind::FoodRecovered => vec![
            Span::Text("There was enough food again at ".to_owned()),
            settlement(event),
            Span::Text(format!(": {} in store.", days_text(event.number))),
        ],
        ChronicleKind::FirstSowing => vec![
            Span::Text("The first field was sown at ".to_owned()),
            settlement(event),
            Span::Text(".".to_owned()),
        ],
        ChronicleKind::HarvestIn => vec![
            Span::Text("The harvest at ".to_owned()),
            settlement(event),
            Span::Text(format!(
                " was in: {} kg of grain.",
                thousands(event.number.round().max(0.0) as u64)
            )),
        ],
        ChronicleKind::FirstRoof => vec![
            Span::Text("The first hut at ".to_owned()),
            settlement(event),
            Span::Text(" was roofed.".to_owned()),
        ],
        ChronicleKind::FamilyArrived => {
            let (Some(woman), Some(man)) = (person(0), person(1)) else {
                return vec![Span::Text("The observer sent a family.".to_owned())];
            };
            let n = event.number.round() as i64;
            let mut spans = vec![
                woman,
                Span::Text(" and ".to_owned()),
                man,
                Span::Text(" came to ".to_owned()),
                settlement(event),
            ];
            spans.push(Span::Text(if n > 2 {
                format!(" with their family, {n} in all, sent by the observer.")
            } else {
                ", sent by the observer.".to_owned()
            }));
            spans
        }
        ChronicleKind::WorkshopOpened => {
            let what = workshop(&event.name);
            let link = match event.firm {
                Some(id) => Span::Firm(id, format!("a {what}")),
                None => Span::Text(format!("a {what}")),
            };
            match person(0) {
                Some(who) => vec![
                    who,
                    Span::Text(" set up ".to_owned()),
                    link,
                    Span::Text(".".to_owned()),
                ],
                None => vec![Span::Text(format!("A {what} was set up."))],
            }
        }
        ChronicleKind::WorkshopClosed => {
            let what = workshop(&event.name);
            let founder = event.people.first().map(|&id| name_of(id));
            let title = match founder {
                Some(n) => format!("{n}'s {what}"),
                None => format!("A {what}"),
            };
            let why = crate::firm::Exit::from_code(event.number.round() as u8)
                .map_or_else(String::new, |e| format!(": {}", e.text()));
            let link = match event.firm {
                Some(id) => Span::Firm(id, title),
                None => Span::Text(title),
            };
            vec![link, Span::Text(format!(" closed{why}."))]
        }
        ChronicleKind::TechniqueFound => {
            let what = event.name.to_lowercase();
            let first = match event.number.round() as i64 {
                FOUND_FIRST_ANYWHERE => ", the first anyone has",
                FOUND_FIRST_HERE => ", the first here",
                FOUND_KNOWN_HERE => ", which others here already knew",
                _ => ", lost here before",
            };
            match (person(0), person(1)) {
                (Some(who), Some(helper)) => vec![
                    who,
                    Span::Text(format!(" worked out {what}{first}, with what ")),
                    helper,
                    Span::Text(" showed them.".to_owned()),
                ],
                (Some(who), None) => vec![who, Span::Text(format!(" worked out {what}{first}."))],
                _ => vec![Span::Text(format!("Someone worked out {what}{first}."))],
            }
        }
        ChronicleKind::TechniqueLearned => {
            let what = event.name.to_lowercase();
            match (person(0), person(1)) {
                (Some(learner), Some(teacher)) => vec![
                    learner,
                    Span::Text(format!(" learnt {what} from ")),
                    teacher,
                    Span::Text(".".to_owned()),
                ],
                (Some(learner), None) => vec![learner, Span::Text(format!(" learnt {what}."))],
                _ => vec![Span::Text(format!("Someone learnt {what}."))],
            }
        }
        ChronicleKind::TechniqueLost => {
            let flags = event.number.round().max(0.0) as u32;
            let mut tail = String::from(": nobody else here knew it.");
            if flags & 1 != 0 {
                tail.push_str(" Some here still know of it.");
            }
            if flags & 2 != 0 {
                tail.push_str(" What was made with it remains.");
            }
            if flags & 4 != 0 {
                tail.push_str(" It is still known where some here have kin or friends.");
            }
            match person(0) {
                Some(last) => vec![
                    Span::Text(format!("{} was lost with ", event.name)),
                    last,
                    Span::Text(tail),
                ],
                None => vec![Span::Text(format!("{} was lost here{tail}", event.name))],
            }
        }
        ChronicleKind::TechniqueIntroduced => {
            let what = event.name.to_lowercase();
            let (before, after) = if event.number.round() as i64 == 1 {
                ("The observer told ", format!(" of {what}."))
            } else {
                ("The observer taught ", format!(" {what}."))
            };
            match person(0) {
                Some(who) => vec![Span::Text(before.to_owned()), who, Span::Text(after)],
                None => vec![Span::Text(format!("The observer introduced {what}."))],
            }
        }
        ChronicleKind::BuildingFailed => {
            let mut spans = match person(0) {
                Some(owner) => vec![owner, Span::Text(format!("'s {}.", event.name))],
                None => vec![Span::Text(format!("A {}.", event.name))],
            };
            let dead = event.number.round().max(0.0) as usize;
            if dead > 0 {
                let killed: Vec<Span> = (1..=dead).filter_map(person).collect();
                spans.push(Span::Text(" It killed ".to_owned()));
                let n = killed.len();
                for (k, p) in killed.into_iter().enumerate() {
                    if k > 0 {
                        spans.push(Span::Text(
                            if k + 1 == n { " and " } else { ", " }.to_owned(),
                        ));
                    }
                    spans.push(p);
                }
                spans.push(Span::Text(".".to_owned()));
            }
            spans
        }
        ChronicleKind::DepositFound => match person(0) {
            Some(finder) => vec![finder, Span::Text(format!(" found {}.", event.name))],
            None => vec![Span::Text(format!("Found {}.", event.name))],
        },
        ChronicleKind::DepositPlaced => {
            vec![Span::Text(format!(
                "The observer laid down {}.",
                event.name
            ))]
        }
        ChronicleKind::DepositRemoved => {
            vec![Span::Text(format!(
                "The observer took the {} out of the ground.",
                event.name
            ))]
        }
        ChronicleKind::DepositsGained => {
            let n = event.number.round().max(1.0) as u64;
            vec![Span::Text(format!(
                "{n} {} of {} came to lie in the ground when this older world was loaded, where a \
                 new world of its seed has them.",
                if n == 1 { "body" } else { "bodies" },
                event.name
            ))]
        }
        ChronicleKind::Equipped => vec![Span::Text(event.name.clone())],
        ChronicleKind::Influence => {
            let verb = match crate::influence::InfluenceKind::from_code(event.number.round() as u8)
            {
                Some(crate::influence::InfluenceKind::Whisper) => "whispered to ",
                Some(crate::influence::InfluenceKind::Ideology) => "told ",
                Some(
                    crate::influence::InfluenceKind::Agitator
                    | crate::influence::InfluenceKind::Wave,
                ) => "sent ",
                Some(crate::influence::InfluenceKind::Bless) => "blessed ",
                Some(crate::influence::InfluenceKind::Curse) => "cursed ",
                Some(crate::influence::InfluenceKind::Plague) => "brought a disease to ",
                // The rain held back reaches no one person (M6a slice BA, step five).
                Some(crate::influence::InfluenceKind::Drought) => {
                    return vec![Span::Text(format!(
                        "One recorded influence: the observer held back the rain{}",
                        event.name
                    ))];
                }
                // A building set alight (M6b slice BC): its words are the entry's.
                Some(crate::influence::InfluenceKind::Fire) => {
                    return vec![Span::Text(format!(
                        "One recorded influence: the observer set alight{}",
                        event.name
                    ))];
                }
                Some(crate::influence::InfluenceKind::Flood) => {
                    return vec![Span::Text(format!(
                        "One recorded influence: the observer raised the river{}",
                        event.name
                    ))];
                }
                Some(crate::influence::InfluenceKind::Storm) => {
                    return vec![Span::Text(format!(
                        "One recorded influence: the observer sent a storm{}",
                        event.name
                    ))];
                }
                // The climate forced (M9c slice DM): its words are the entry's.
                Some(crate::influence::InfluenceKind::Climate) => {
                    return vec![Span::Text(format!(
                        "One recorded influence: the observer changed the climate{}",
                        event.name
                    ))];
                }
                // The pace of finding set (slice B06): its words are the entry's.
                Some(crate::influence::InfluenceKind::Pace) => {
                    return vec![Span::Text(format!(
                        "One recorded influence: the observer set how fast things are found out{}",
                        event.name
                    ))];
                }
                // A deposit's remainder taken (told as its own kind, [`ChronicleKind::DepositRemoved`]).
                Some(crate::influence::InfluenceKind::DepositRemoved) => {
                    return vec![Span::Text(format!(
                        "One recorded influence: the observer took the {} out of the ground.",
                        event.name
                    ))];
                }
                // The ground shaken (M8d slice DA): its words are the entry's.
                Some(crate::influence::InfluenceKind::Earthquake) => {
                    return vec![Span::Text(format!(
                        "One recorded influence: the observer shook the ground{}",
                        event.name
                    ))];
                }
                None => "reached ",
            };
            let lead = format!("One recorded influence: the observer {verb}");
            match person(0) {
                Some(who) => vec![Span::Text(lead), who, Span::Text(event.name.clone())],
                None => vec![Span::Text(format!("{lead}someone{}", event.name))],
            }
        }
        ChronicleKind::InfluenceTurned => {
            let lead = "One recorded influence: ".to_owned();
            match person(0) {
                Some(who) => vec![Span::Text(lead), who, Span::Text(event.name.clone())],
                None => vec![Span::Text(format!("{lead}someone{}", event.name))],
            }
        }
        ChronicleKind::Weather => vec![Span::Text(event.name.clone())],
        ChronicleKind::LawProposed => match person(0) {
            Some(who) => vec![who, Span::Text(format!(" proposed {}.", event.name))],
            None => vec![Span::Text(format!("Someone proposed {}.", event.name))],
        },
        ChronicleKind::LawDecided
        | ChronicleKind::LawLapsed
        | ChronicleKind::Restitution
        | ChronicleKind::CaseHeard
        | ChronicleKind::CustomAmended
        | ChronicleKind::CustomTaken
        | ChronicleKind::RevoltFailed
        | ChronicleKind::CoupFailed
        | ChronicleKind::Encounter
        | ChronicleKind::Agreement
        | ChronicleKind::Crossing
        | ChronicleKind::Well
        | ChronicleKind::Outbreak
        | ChronicleKind::Fire
        | ChronicleKind::Flood
        | ChronicleKind::StormDamage
        | ChronicleKind::Ditch
        | ChronicleKind::Raid
        | ChronicleKind::Enclosure
        | ChronicleKind::PolityJoined
        | ChronicleKind::Seceded
        | ChronicleKind::LotDrawn
        | ChronicleKind::ElectionCalled
        | ChronicleKind::ElectionHeld
        | ChronicleKind::AllianceMade
        | ChronicleKind::CoinStruck
        | ChronicleKind::BoatMade
        | ChronicleKind::CartMade
        | ChronicleKind::TakenDown
        | ChronicleKind::LineLaid
        | ChronicleKind::StationsOpened
        | ChronicleKind::RecordWritten
        | ChronicleKind::RecordLost
        | ChronicleKind::Sewer
        | ChronicleKind::Way
        | ChronicleKind::ConveyanceLaid
        | ChronicleKind::VehicleTakenUp
        | ChronicleKind::LineTakenUp
        | ChronicleKind::RoadLine => {
            vec![Span::Text(event.name.clone())]
        }
        ChronicleKind::CaseBrought | ChronicleKind::RevoltCalled | ChronicleKind::CoupCalled => {
            match person(0) {
                Some(who) => vec![who, Span::Text(format!(" {}", event.name))],
                None => vec![Span::Text(format!("Someone {}", event.name))],
            }
        }
        ChronicleKind::Suspicion => match person(0) {
            Some(who) => vec![who, Span::Text(event.name.clone())],
            None => vec![Span::Text(format!("Someone{}", event.name))],
        },
        ChronicleKind::Taking => match person(0) {
            Some(who) => vec![who, Span::Text(format!(" {}", event.name))],
            None => vec![Span::Text(format!("Someone {}", event.name))],
        },
        ChronicleKind::FirstTrail => vec![
            Span::Text("The first trail out of ".to_owned()),
            settlement(event),
            Span::Text(format!(
                " was worn in, {} m long.",
                thousands(event.number.round().max(0.0) as u64)
            )),
        ],
    }
}

/// "12,345".
fn thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// "sickle workshop", or "workshop" when the good is not known.
fn workshop(good: &str) -> String {
    if good.is_empty() {
        "workshop".to_owned()
    } else {
        format!("{} workshop", good.to_lowercase())
    }
}

fn settlement(event: &ChronicleEvent) -> Span {
    match event.settlement {
        Some(id) => Span::Settlement(id, event.name.clone()),
        None => Span::Text(event.name.clone()),
    }
}

/// "aged 34", "aged 5 months", "aged 3 days".
pub fn age_text(years: f64) -> String {
    let days = (years * 365.0).floor().max(0.0);
    if days < 1.0 {
        "on the day of their birth".to_owned()
    } else if days < 60.0 {
        format!(
            "aged {} day{}",
            days as i64,
            if days < 2.0 { "" } else { "s" }
        )
    } else if years < 2.0 {
        format!("aged {} months", (years * 12.0).floor() as i64)
    } else {
        format!("aged {}", years.floor() as i64)
    }
}

fn days_text(days: f64) -> String {
    if days < 1.0 {
        "less than a day's food".to_owned()
    } else if days < 1.5 {
        "about a day's food".to_owned()
    } else {
        format!("about {} days' food", days.round() as i64)
    }
}

/// Plain text of rendered spans.
pub fn plain(spans: &[Span]) -> String {
    spans
        .iter()
        .map(|s| match s {
            Span::Text(t) => t.as_str(),
            Span::Person(_, n) | Span::Settlement(_, n) | Span::Firm(_, n) => n.as_str(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reason_codes_round_trip_and_are_unique() {
        let mut codes: Vec<u16> = Reason::ALL.iter().map(|r| *r as u16).collect();
        for r in Reason::ALL {
            assert_eq!(Reason::from_code(r as u16), Some(r));
            assert!(!r.label().is_empty());
        }
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), Reason::ALL.len());
    }

    #[test]
    fn chronicle_entries_render_with_links() {
        let id = PermanentId::from_raw(7).expect("non-zero");
        let e = ChronicleEvent {
            seq: 2,
            at: SimTime::ZERO,
            kind: ChronicleKind::SettlementFounded,
            people: Vec::new(),
            settlement: Some(id),
            place: Some((1.0, 2.0)),
            number: 0.0,
            name: "Alder Ford".to_owned(),
            firm: None,
        };
        let spans = render(&e, &|_| String::new());
        assert!(spans.contains(&Span::Settlement(id, "Alder Ford".to_owned())));
        assert_eq!(plain(&spans), "They made camp at Alder Ford.");
    }

    #[test]
    fn a_household_that_left_names_where_it_left() {
        let (village, eldest) = (
            PermanentId::from_raw(7).expect("non-zero"),
            PermanentId::from_raw(9).expect("non-zero"),
        );
        let left = |name: &str| ChronicleEvent {
            seq: 3,
            at: SimTime::ZERO,
            kind: ChronicleKind::Left,
            people: vec![eldest, PermanentId::from_raw(10).expect("non-zero")],
            settlement: Some(village),
            place: None,
            number: 2.0,
            name: name.to_owned(),
            firm: None,
        };
        let name_of = |_| "Iver".to_owned();
        let spans = render(&left("Hazelstead"), &name_of);
        assert!(spans.contains(&Span::Settlement(village, "Hazelstead".to_owned())));
        assert_eq!(
            plain(&spans),
            "The household of Iver (2 people) gave up and left Hazelstead."
        );
        // An entry saved before the name was kept.
        assert_eq!(
            plain(&render(&left(""), &name_of)),
            "The household of Iver (2 people) gave up and left the valley."
        );
    }

    #[test]
    fn someone_sent_away_with_nowhere_to_go_is_told_as_sent_away() {
        let (village, who) = (
            PermanentId::from_raw(7).expect("non-zero"),
            PermanentId::from_raw(9).expect("non-zero"),
        );
        let event = ChronicleEvent {
            seq: 4,
            at: SimTime::ZERO,
            kind: ChronicleKind::Exiled,
            people: vec![who],
            settlement: Some(village),
            place: None,
            number: 1.0,
            name: "Hazelstead".to_owned(),
            firm: None,
        };
        let spans = render(&event, &|_| "Iver".to_owned());
        assert!(spans.contains(&Span::Person(who, "Iver".to_owned())));
        assert!(spans.contains(&Span::Settlement(village, "Hazelstead".to_owned())));
        assert_eq!(
            plain(&spans),
            "Iver was sent from Hazelstead by a finding and left the valley."
        );
    }

    #[test]
    fn a_household_that_reconsidered_and_stayed_is_told_by_why() {
        let (village, who) = (
            PermanentId::from_raw(7).expect("non-zero"),
            PermanentId::from_raw(9).expect("non-zero"),
        );
        let stayed = |number: f64| ChronicleEvent {
            seq: 4,
            at: SimTime::ZERO,
            kind: ChronicleKind::Stayed,
            people: vec![who],
            settlement: Some(village),
            place: None,
            number,
            name: "Hazelstead".to_owned(),
            firm: None,
        };
        let name_of = |_| "Iver".to_owned();
        let chose = render(&stayed(1.0), &name_of);
        assert!(chose.contains(&Span::Person(who, "Iver".to_owned())));
        assert!(chose.contains(&Span::Settlement(village, "Hazelstead".to_owned())));
        assert_eq!(
            plain(&chose),
            "The household of Iver weighed leaving Hazelstead and stayed."
        );
        assert_eq!(
            plain(&render(&stayed(2.0), &name_of)),
            "The household of Iver would have left Hazelstead but could go nowhere, and stayed."
        );
    }

    /// The observer's removal of a deposit names the kilograms and the good taken.
    #[test]
    fn a_deposit_removed_by_the_observer_is_told_with_its_kilograms() {
        let e = ChronicleEvent {
            seq: 3,
            at: SimTime::ZERO,
            kind: ChronicleKind::DepositRemoved,
            people: Vec::new(),
            settlement: PermanentId::from_raw(7),
            place: Some((1.0, 2.0)),
            number: 4.0,
            name: "4200 kg of clay left near Heronbank".to_owned(),
            firm: None,
        };
        assert_eq!(
            plain(&render(&e, &|_| String::new())),
            "The observer took the 4200 kg of clay left near Heronbank out of the ground."
        );
    }

    /// Bodies an older world gained on loading (B18) are told with their number and good.
    #[test]
    fn bodies_an_older_world_gained_are_told_with_their_number() {
        let told = |number: f64| {
            let e = ChronicleEvent {
                seq: 3,
                at: SimTime::ZERO,
                kind: ChronicleKind::DepositsGained,
                people: Vec::new(),
                settlement: None,
                place: None,
                number,
                name: "iron ore".to_owned(),
                firm: None,
            };
            plain(&render(&e, &|_| String::new()))
        };
        assert_eq!(
            told(4.0),
            "4 bodies of iron ore came to lie in the ground when this older world was loaded, \
             where a new world of its seed has them."
        );
        assert!(told(1.0).starts_with("1 body of iron ore came"));
    }

    /// What a labelled scenario's founders found in place, or were not given (slice B10), is told
    /// in the sentence it was put down in.
    #[test]
    fn what_a_scenario_put_in_place_is_told_as_it_was_put_down() {
        let said = "No mill stood ready near Heronbank: no ground there would do.";
        let e = ChronicleEvent {
            seq: 3,
            at: SimTime::ZERO,
            kind: ChronicleKind::Equipped,
            people: Vec::new(),
            settlement: PermanentId::from_raw(7),
            place: None,
            number: 0.0,
            name: said.to_owned(),
            firm: None,
        };
        assert_eq!(plain(&render(&e, &|_| String::new())), said);
    }

    /// The twenty-sixth coverage pass: a move's goods left behind by a household with nobody left
    /// to name (every member who arrived died while waiting) are told of "a household"; one with
    /// a member names them, and an exit is "leaving the valley".
    #[test]
    fn what_a_household_with_nobody_left_left_behind_is_told() {
        let (village, who) = (
            PermanentId::from_raw(7).expect("non-zero"),
            PermanentId::from_raw(9).expect("non-zero"),
        );
        let left = |people: Vec<PermanentId>, settlement: Option<PermanentId>| ChronicleEvent {
            seq: 5,
            at: SimTime::ZERO,
            kind: ChronicleKind::LeftBehind,
            people,
            settlement,
            place: Some((1.0, 2.0)),
            number: 1239.6,
            name: "Heronbank".to_owned(),
            firm: None,
        };
        let name_of = |_| "Ama".to_owned();
        assert_eq!(
            plain(&render(&left(Vec::new(), Some(village)), &name_of)),
            "A household left 1240 kg of goods behind on moving to Heronbank."
        );
        assert_eq!(
            plain(&render(&left(Vec::new(), None), &name_of)),
            "A household left 1240 kg of goods behind on leaving the valley."
        );
        assert_eq!(
            plain(&render(&left(vec![who], Some(village)), &name_of)),
            "The household of Ama left 1240 kg of goods behind on moving to Heronbank."
        );
    }
}
