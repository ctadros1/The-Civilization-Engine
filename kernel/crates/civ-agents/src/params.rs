//! Authored parameters of people and their activities. Filled by `civ-content`; nothing here has
//! a default, so every number is visible in a content file with its source.

use civ_core::time::DAYS_PER_YEAR;
use civ_land::{CropParams, FieldTask};
use civ_world::nav::NavParams;

/// What an authored activity does: the verb the engine knows how to carry out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Behavior {
    /// Sleep at home.
    Sleep,
    /// Eat a meal from the household's store, at home.
    Eat,
    /// Walk to water, fill containers, carry them home.
    FetchWater,
    /// Walk to a patch, gather a wild resource, carry it home.
    Gather,
    /// Sit with others at the hearth.
    Socialize,
    /// Rest at home.
    Rest,
    /// Children's play near home.
    Play,
    /// Work a household field: the activity names the task (prepare, sow, tend, reap, thresh).
    Farm,
    /// Ask a household of the settlement that can spare food for some, when short.
    Ask,
    /// Work on the household's home: the stage under way, with the materials at hand.
    Build,
    /// Work a recipe at home: grind grain, bake, make a tool (M3a).
    Make,
    /// Go to another household of the settlement and exchange goods at its posted terms (M3a).
    Trade,
    /// Work for wages at a workshop of another household of the settlement (M3a).
    Hire,
    /// Spend spare hours at home trying toward a technique that would answer a household problem
    /// (M3b, ADR-0008 §3): the activity's target names the technique.
    Try,
    /// Walk to a deposit the settlement knows, dig its good from a pit there and carry it home
    /// (M3b slice Q, ADR-0010 §2): the activity names the good.
    Dig,
    /// Go to the hearth for the gathering called there, and have a say (M4a slice Z, ADR-0013
    /// §1).
    Attend,
    /// Go to another household's home and take food from its store, when short (M4b slice AA,
    /// ADR-0015 §2).
    Take,
    /// Walk a round of the settlement's homes at night and stand watch at each (M4b slice AC,
    /// ADR-0015 §6): only for the one a law names to keep watch.
    Watch,
    /// Go to the hearth to join a petition a faction has called there (M4c slice AH, ADR-0017
    /// §3): only for those who heard of it.
    Petition,
    /// Walk to the hearth of another settlement the household knows, keep company there and
    /// walk home within the day (M5a slice AM, ADR-0018 §2: presence, never residence).
    Visit,
    /// Walk to a seller's door in another settlement the household holds a price report of, buy
    /// there if its terms still serve, and walk home within the day (M5b slice AP, ADR-0019 §2).
    Fetch,
    /// Take up goods its polity's store set aside for a payment an agreement owes, walk them to
    /// the other settlement's hearth and hand them over, and walk home within the day (M5c slice
    /// AV, ADR-0020 §7): only for the one who is to carry them.
    Carry,
    /// Walk to the bank where the household is building a crossing, work on it, and walk home
    /// (M5c slice AW, step two): the activity's numbers, the crossing's labour.
    Bridge,
    /// Dig and line the well the household is making beside its home (M6a slice AY, step three):
    /// the activity's numbers, the well system's labour.
    Well,
    /// Sit with members of the household who are ill at home, bringing them water and food
    /// (M6a slice AZ, step three; ADR-0021 §5).
    Tend,
    /// Carry water to a roof a fire threatens and throw it on: drawn from the household's store
    /// at home when it holds one, else the nearest source (M6b slice BD, step three; ADR-0022 §6).
    Douse,
    /// Tear the covering from a roof a fire threatens, so that it has nothing to catch: their
    /// household's own, or another's with leave of one of its people there (M6b slice BD, step
    /// four; ADR-0022 §6).
    Strip,
    /// Carry a load of the household's goods out from under a roof of its that a fire threatens
    /// (M6b slice BD, step four; ADR-0022 §5: goods carried out survive).
    Salvage,
    /// Pull a threatened building down with its owner's leave and a crew (ADR-0022 §6).
    Pull,
    /// Walk to a flood bank the polity's gathering asked to be built, dig earth from its borrow
    /// pit, carry it a basket at a time, spread and tamp it, and walk home (M6b slice BG;
    /// ADR-0022 §11): the activity's numbers, the bank's earth.
    Levee,
    /// Walk to the irrigation ditch the household is digging to its field, dig and form its
    /// channel, and walk home (M6b slice BG): the activity's numbers, the ditch's earth.
    Ditch,
    /// Go with a band they joined: to the hearth for the muster, there, and home (M6c slice
    /// BJ, ADR-0023 §3).
    Band,
    /// Set posts on a palisade their polity is raising under a law they know of: walk to the
    /// first stretch still to stand, work, and walk home (M6c slice BK).
    Palisade,
    /// Go to the hearth on an election's polling day to name one's choices (M7a slice BO,
    /// ADR-0024 §3): only for one of its electorate who heard of it, once.
    Poll,
    /// Walk to the bank where the household is making a boat, work on it, and walk home (M8b
    /// slice CO, third part): the activity's numbers, the vehicle's labour.
    Boat,
    /// Work at home on the cart the household is making (M8b slice CP, third part): the
    /// activity's numbers, the vehicle's labour.
    Cart,
    /// Walk to the passing place the household is making on its carts' way, clear and level
    /// ground there, and walk home (M8b slice CQ, second part): the activity's numbers, the
    /// work's own labour.
    Way,
    /// Walk to the building the household's polity raises, help raise it, and walk home (M8d
    /// slice DC): the activity's numbers, the work's own labour.
    Raise,
    /// Carry grain to a neighbour's water mill, grind it there and carry the flour home, leaving
    /// the mill's toll (M10a slice DR, fourth part): the activity's numbers, its recipe's.
    Mill,
    /// Walk the round of the street lamps their polity's law sets, lighting each until dawn, and
    /// walk home (M10b slice DY, fourth part): only for the lamplighter it names, after dark.
    Light,
    /// Walk to the door of a household of kin or a tie and ask someone of it to come and tend
    /// the household's ill, leaving a fee in food for each day of care, none from kin (M10c slice
    /// DZ, second part; ADR-0035 §2): only where the ill at home are owed more care than its well
    /// members can give.
    Call,
    /// Hold a session of a technique they know at home for those enrolled to learn it from them
    /// (M10c slice EB, second part; ADR-0035 §5): credited to the learners at midnight.
    Teach,
    /// Walk to the home of the one they are enrolled to learn a technique from, study it there,
    /// and walk home (M10c slice EB, second part): credited at midnight, up to what was taught.
    Study,
    /// Write down at home a technique they know that no record their settlement holds keeps,
    /// where nobody else of it knows it (M10c slice EC; ADR-0035 §6): a record once the hours of
    /// one are written.
    Write,
    /// Read at home a record their household holds of a technique they do not know (M10c slice
    /// EC): aware of it, and learning toward it where it can be learnt from the page.
    Read,
    /// Walk the health officer's round in daylight (M10c slice EE, second part; ADR-0035 §7): a
    /// stand at each home on it, where they see who lies abed and enter the home in the register
    /// of the sick they keep.
    Rounds,
    /// Carry the household's midden from near the water to a place as far from every source, as
    /// a law clearing middens asks (M10c slice EE, third part).
    Midden,
    /// Walk to the household's own heap or its polity's open tip, sort what lies there and carry
    /// home the good the activity names, as much as the household wants (ADR-0044 §2): the
    /// activity names the good it `picks`.
    Pick,
    /// Move house: walk with the household to the settlement or the map's edge a household that
    /// gave up chose at midnight, carried or carrying (the giving-up brief §3.4). Never chosen
    /// among the day's options: a moving household's members take it at their first decision.
    Move,
    /// See to the household's beasts at home (slice B20d; content API 260): out and in, watched,
    /// milked, straw carried to them. Only while the household has any and care is owed them.
    Herd,
}

impl Behavior {
    /// Every behavior, in a fixed order (part of the boundary: never reorder).
    pub const ALL: [Behavior; 50] = [
        Behavior::Sleep,
        Behavior::Eat,
        Behavior::FetchWater,
        Behavior::Gather,
        Behavior::Socialize,
        Behavior::Rest,
        Behavior::Play,
        Behavior::Farm,
        Behavior::Ask,
        Behavior::Build,
        Behavior::Make,
        Behavior::Trade,
        Behavior::Hire,
        Behavior::Try,
        Behavior::Dig,
        Behavior::Attend,
        Behavior::Take,
        Behavior::Watch,
        Behavior::Petition,
        Behavior::Visit,
        Behavior::Fetch,
        Behavior::Carry,
        Behavior::Bridge,
        Behavior::Well,
        Behavior::Tend,
        Behavior::Douse,
        Behavior::Strip,
        Behavior::Salvage,
        Behavior::Pull,
        Behavior::Levee,
        Behavior::Ditch,
        Behavior::Band,
        Behavior::Palisade,
        Behavior::Poll,
        Behavior::Boat,
        Behavior::Cart,
        Behavior::Way,
        Behavior::Raise,
        Behavior::Mill,
        Behavior::Light,
        Behavior::Call,
        Behavior::Teach,
        Behavior::Study,
        Behavior::Write,
        Behavior::Read,
        Behavior::Rounds,
        Behavior::Midden,
        Behavior::Pick,
        Behavior::Move,
        Behavior::Herd,
    ];

    /// The authored name of a behavior.
    pub fn name(self) -> &'static str {
        match self {
            Behavior::Sleep => "sleep",
            Behavior::Eat => "eat",
            Behavior::FetchWater => "fetch_water",
            Behavior::Gather => "gather",
            Behavior::Socialize => "socialize",
            Behavior::Rest => "rest",
            Behavior::Play => "play",
            Behavior::Farm => "farm",
            Behavior::Ask => "ask",
            Behavior::Build => "build",
            Behavior::Make => "make",
            Behavior::Trade => "trade",
            Behavior::Hire => "hire",
            Behavior::Try => "try",
            Behavior::Dig => "dig",
            Behavior::Attend => "attend",
            Behavior::Take => "take",
            Behavior::Watch => "watch",
            Behavior::Petition => "petition",
            Behavior::Visit => "visit",
            Behavior::Fetch => "fetch",
            Behavior::Carry => "carry",
            Behavior::Bridge => "bridge",
            Behavior::Well => "well",
            Behavior::Tend => "tend",
            Behavior::Douse => "douse",
            Behavior::Strip => "strip",
            Behavior::Salvage => "salvage",
            Behavior::Pull => "pull",
            Behavior::Levee => "levee",
            Behavior::Ditch => "ditch",
            Behavior::Band => "band",
            Behavior::Palisade => "palisade",
            Behavior::Poll => "poll",
            Behavior::Boat => "boat",
            Behavior::Cart => "cart",
            Behavior::Way => "way",
            Behavior::Raise => "raise",
            Behavior::Mill => "mill",
            Behavior::Light => "light",
            Behavior::Call => "call",
            Behavior::Teach => "teach",
            Behavior::Study => "study",
            Behavior::Write => "write",
            Behavior::Read => "read",
            Behavior::Rounds => "rounds",
            Behavior::Midden => "midden",
            Behavior::Pick => "pick",
            Behavior::Move => "move",
            Behavior::Herd => "herd",
        }
    }

    /// The behavior with an authored name.
    pub fn from_name(name: &str) -> Option<Behavior> {
        Behavior::ALL.into_iter().find(|b| b.name() == name)
    }
}

/// An authored activity: a behavior with its numbers.
#[derive(Clone, Debug, PartialEq)]
pub struct ActivityDef {
    /// Content id, for example `core:activity/gather_plants`.
    pub id: String,
    /// Display name, for example "Gather plants".
    pub name: String,
    /// What the inspector says someone is doing, for example "gathering plants".
    pub doing: String,
    /// The behavior it uses.
    pub behavior: Behavior,
    /// For gathering: the land resource, by index in the land parameters.
    pub resource: Option<usize>,
    /// For farming: the field task.
    pub task: Option<FieldTask>,
    /// For making: the recipe, by index in the catalog's recipes.
    pub recipe: Option<usize>,
    /// For digging: the good dug, by index in the catalog's goods (M3b slice Q).
    pub digs: Option<usize>,
    /// For picking: the good sorted out of a heap or a tip, by index in the catalog's goods
    /// (ADR-0044 §2).
    pub picks: Option<usize>,
    /// Tools the work needs and wears, by index in the catalog's goods (a recipe's own tools are
    /// on the recipe).
    pub tools: Vec<usize>,
    /// Work done in an hour, as a share of what the task's authored rates assume (1 with the
    /// tools they assume; less by hand).
    pub rate: f64,
    /// Physical activity ratio of the work (energy use as a multiple of basal metabolism).
    pub par: f64,
    /// Youngest age that does it, years.
    pub min_age_years: f64,
    /// Oldest age that does it, years.
    pub max_age_years: f64,
    /// Shortest work time, minutes.
    pub min_minutes: u32,
    /// Longest work time, minutes.
    pub max_minutes: u32,
    /// Only done in daylight.
    pub daylight_only: bool,
    /// Longest one-way walk people will make for it, minutes.
    pub max_walk_minutes: u32,
    /// The technique the work needs, by index in the catalog's techniques (ADR-0008 §1); a
    /// `make` activity's is its recipe's.
    pub technique: Option<usize>,
}

/// What a good is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GoodUse {
    /// Eaten, as it is or once a recipe has made it ready.
    Food,
    /// Burned for cooking and warmth.
    Fuel,
    /// Built with, or made into something.
    Material,
    /// Worked with: counted in standard tools' worth of use (ADR-0006 §1).
    Tool,
    /// Keeps other goods in it (a pot): counted one by one, each giving room (M3b slice Q).
    Store,
    /// Kept alive (slice B20d): counted in heads, fed, and killed whole for its meat. Kept last,
    /// as a use is written into saves by its place here.
    Beast,
}

impl GoodUse {
    /// Every use, in a fixed order.
    pub const ALL: [GoodUse; 6] = [
        GoodUse::Food,
        GoodUse::Fuel,
        GoodUse::Material,
        GoodUse::Tool,
        GoodUse::Store,
        GoodUse::Beast,
    ];

    /// The authored name.
    pub fn name(self) -> &'static str {
        match self {
            GoodUse::Food => "food",
            GoodUse::Fuel => "fuel",
            GoodUse::Material => "material",
            GoodUse::Tool => "tool",
            GoodUse::Store => "store",
            GoodUse::Beast => "beast",
        }
    }

    /// The use with an authored name.
    pub fn from_name(name: &str) -> Option<GoodUse> {
        GoodUse::ALL.into_iter().find(|u| u.name() == name)
    }

    /// Goods of this use, in words: "tools" (M7c slice BV).
    pub fn plural_words(self) -> &'static str {
        match self {
            GoodUse::Food => "food",
            GoodUse::Fuel => "fuel",
            GoodUse::Material => "materials",
            GoodUse::Tool => "tools",
            GoodUse::Store => "pots and stores",
            GoodUse::Beast => "beasts",
        }
    }
}

/// How a good is eaten.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Eaten {
    /// As it is.
    Raw,
    /// Cooked over a fire: only while the household has firewood.
    Cooked,
    /// Not at all: a recipe must make it into food first (grain is ground or pounded).
    Never,
}

impl Eaten {
    /// Every way, in a fixed order.
    pub const ALL: [Eaten; 3] = [Eaten::Raw, Eaten::Cooked, Eaten::Never];

    /// The authored name.
    pub fn name(self) -> &'static str {
        match self {
            Eaten::Raw => "raw",
            Eaten::Cooked => "cooked",
            Eaten::Never => "never",
        }
    }

    /// The way with an authored name.
    pub fn from_name(name: &str) -> Option<Eaten> {
        Eaten::ALL.into_iter().find(|e| e.name() == name)
    }
}

/// What a tool good adds to being a good (ADR-0006 §1).
#[derive(Clone, Debug, PartialEq)]
pub struct ToolDef {
    /// Hours of use a standard tool lasts: the good's unit. An hour's use takes `1 / life_h` of
    /// a unit.
    pub life_h: f64,
    /// Tools a household wants for each member old enough for the work that needs one.
    pub per_worker: f64,
    /// It stays where it was made (an oven): never carried off.
    pub fixed: bool,
    /// The tool whose work it does as well, by good index (a copper axe for an axe): work that
    /// needs that tool may be done with this one (M7d slice CE).
    pub serves: Option<usize>,
    /// The fewest hands that must be at it together for it to run (M10a slice DT; ADR-0033 §8):
    /// 1 for a tool one person works; more for a machine, which a missing hand idles.
    pub crew: u8,
    /// What a whole one leaves as it wears away (ADR-0044 §1): a good by index and kilograms a
    /// whole tool, its share of them left with each share worn; `None` for a tool that leaves
    /// nothing worth naming.
    pub scrap: Option<(usize, f64)>,
}

/// What a good paid by weight as money adds to being a good (M7d slice CD, ADR-0027 §5).
#[derive(Clone, Debug, PartialEq)]
pub struct MoneyDef {
    /// Hours a holder spends weighing and testing a unit before it takes it (research 08-06
    /// §1.3: what verifying it costs).
    pub verify_h: f64,
    /// It is counted in pieces of issues a mint struck (coin), whose purses are kept (M7d
    /// slice CE); else it is weighed (metal).
    pub coin: bool,
    /// It is a note, counted in pieces of issues their issuers wrote, whose purses are kept (M10d
    /// slice EH): a claim on its issuer for a good.
    pub note: bool,
    /// For coin: the metal it is struck of, by index in the catalog's goods (M7d slice CE4a).
    pub metal: Option<usize>,
    /// For coin: the technique whose knowers can tell how much metal a piece holds, by index in
    /// the catalog's techniques (M7d slice CE4a, ADR-0027 §6: those who know smelting assay).
    pub assay: Option<usize>,
    /// For coin: the share off what the metal in a piece of another polity's issue is worth that
    /// one who cannot assay takes it at (M7d slice CE4c, ADR-0027 §6: foreign coin by weight at a
    /// discount).
    pub foreign_discount: f64,
    /// For coin: hours one who cannot assay spends weighing and testing a foreign piece.
    pub foreign_assay_h: f64,
    /// For notes: hours one who knows the technique of `assay`, the note's making, takes to make
    /// a false piece of an issue that holders count as the real one (M10d slice EK; brief
    /// m10-money §7); 0 where none can be made.
    pub forge_h: f64,
}

/// What a store good adds to being a good (M3b slice Q): the room each one gives.
#[derive(Clone, Debug, PartialEq)]
pub struct StoreDef {
    /// Kilograms of goods one holds, keeping them as a raised store's floor does.
    pub keeps_kg: f64,
}

/// An authored good: something people carry home and keep.
#[derive(Clone, Debug, PartialEq)]
pub struct GoodDef {
    /// Content id, for example `core:good/meat`.
    pub id: String,
    /// Display name.
    pub name: String,
    /// What it is for.
    pub purpose: GoodUse,
    /// Food energy, kcal per kilogram (0 for goods that are not eaten).
    pub kcal_per_kg: f64,
    /// Days for half of a stored amount to spoil; 0 means it keeps.
    pub half_life_days: f64,
    /// The same under a roof; 0 means a roof makes no difference.
    pub sheltered_half_life_days: f64,
    /// How it is eaten.
    pub eaten: Eaten,
    /// Firewood by heat a kilogram of it takes cooked, kilograms (§8 20, eleventh; research 08-24
    /// §2: a dish's wood on an open fire); 0 for food that needs no fire or whose fire is not
    /// counted apart. The hearth's daily burn holds it: a household short of fuel that skips the
    /// dish burns less by it.
    pub cook_wood_kg: f64,
    /// When brought home it is shared among every household of the settlement.
    pub shared: bool,
    /// Kept back from another good (seed grain from grain), by index in the goods: used in its
    /// place only in hunger.
    pub reserve_for: Option<usize>,
    /// For a tool: its life and how many a household wants.
    pub tool: Option<ToolDef>,
    /// For a material built with as timber: what it carries (ADR-0009 §5).
    pub timber: Option<crate::structure::Timber>,
    /// For a store (a pot): the room each one gives.
    pub store: Option<StoreDef>,
    /// How it burns (M6b slice BC; content API 81): `None` for a good fire does not touch.
    /// It is paid by weight as money (M7d slice CD): its worth to a holder is what a unit
    /// bought in its recent purchases.
    pub money: Option<MoneyDef>,
    pub fire: Option<GoodFire>,
    /// What it gives burned (M10a slice DP, ADR-0033 §1; content API 158): `None` for a good not
    /// burned for heat.
    pub fuel: Option<GoodFuel>,
    /// The power it delivers as a station (M10a slice DR, ADR-0033 §5; content API 160): `None`
    /// for a good that is not a wheel or an engine.
    pub power: Option<GoodPower>,
    /// The light it gives (M10b slice DU, ADR-0034 §9; content API 165): `None` for a good that
    /// is not a lamp.
    pub light: Option<GoodLight>,
    /// What it holds as a gas holder (M10b slice DY, ADR-0034 §8; content API 172): `None` for a
    /// good that holds nothing apart.
    pub holder: Option<GoodHolder>,
    /// What it sends as a telegraph instrument (M11c, ADR-0036 §8; content API 206): `None` for
    /// a good that is not one.
    pub telegraph: Option<GoodTelegraph>,
    /// What it does as a passenger lift (ADR-0042 §2; content API 215); a fixed tool only.
    pub lift: Option<GoodLift>,
    /// What it eats, asks and gives alive, and what it leaves killed (slice B20d; content API
    /// 260): `None` for a good that is not a beast.
    pub beast: Option<BeastDef>,
}

/// What a beast gives of a good, alive or killed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BeastYield {
    /// The good, by index in the catalog's goods; `None` until the content is resolved.
    pub good: Option<usize>,
    /// Kilograms a head: a year for what it gives alive, once for what it leaves killed.
    pub kg: f64,
}

/// A beast a household keeps (slice B20d): a mean head of a herd of all ages and both sexes, as
/// the count of its good is of heads alike. Every number is a guess or a reading of research 08-02
/// §5, said where it is authored.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BeastDef {
    /// What a head weighs alive, kilograms.
    pub live_kg: f64,
    /// Dry matter a head eats a day where there is enough, kilograms.
    pub feed_kg_day: f64,
    /// Hours of someone's work a head asks a day.
    pub care_h_day: f64,
    /// Milk people take of a head a year, beyond what its young drink.
    pub milk: Option<BeastYield>,
    /// Wool of a head a year.
    pub wool: Option<BeastYield>,
    /// Meat a killed head leaves that people eat.
    pub meat: BeastYield,
    /// Hide a killed head leaves.
    pub hide: Option<BeastYield>,
    /// Nitrogen of a head's dung that reaches its household's heap in a year, kilograms.
    pub dung_n_kg_year: f64,
    /// Young born a head a year, and heads that die, the young among them, a head a year, where
    /// there is enough to eat.
    pub births_year: f64,
    pub deaths_year: f64,
    /// Days of eating nothing in which a herd dies away to about a third.
    pub starve_days: f64,
}

/// What a passenger lift does (ADR-0042 §2): a car of `rated_kg` running at `speed_ms`, driven by
/// `drive_kw`, stopping `stop_s` at each landing, its shaft and landing taking `shaft_m2` of floor
/// on every storey it serves. Design priors in the core content.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GoodLift {
    pub rated_kg: f64,
    pub speed_ms: f64,
    pub drive_kw: f64,
    pub stop_s: f64,
    pub shaft_m2: f64,
}

/// What a telegraph instrument sends (M11c; ADR-0036 §8): the messages its operator sends an
/// hour (a design prior in the core content: some twenty words at ten a minute, with handling).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GoodTelegraph {
    pub messages_h: f64,
}

/// What a holder keeps (M10b slice DY; ADR-0034 §8): a good that keeps only in it, and how many
/// kilograms it holds. Gas is accounted by its energy, its kilograms times its heat (brief §2.1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GoodHolder {
    /// The good it holds, by index in the goods (resolved once the goods are known).
    pub good: Option<usize>,
    /// Kilograms of it held when full.
    pub kg: f64,
}

/// What drives a powered station (M10a slice DR).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerSource {
    /// Falling water at an installation (ADR-0033 §5).
    Water,
    /// A fuel burned in it (an engine, slice DS).
    Fuel,
    /// The shaft of a wheel or an engine it is set beside (a dynamo, M11a; ADR-0036 §2).
    Shaft,
    /// The day's wind or sun, a share of its rating (content API 249; breadth first, slice B17).
    Sky,
    /// Current, from a dynamo or a line: a motor (content API 249; slice B17).
    Current,
}

/// The power a wheel or an engine delivers (M10a slice DR; research 07-06 §2.2): its source, the
/// most it delivers and the share of its source's power it turns into work.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GoodPower {
    pub source: PowerSource,
    pub rated_kw: f64,
    pub efficiency: f64,
    /// The one fuel an engine burns, by good index (M11b, first part; research 07-13 §1.5: fuels
    /// are not interchangeable across engines); `None` for one that burns any fuel by its heat.
    pub fuel: Option<usize>,
    /// The share of its rating a day's sky gives a drive of the sky's, through the year (content
    /// API 249); 1 for any other, which reads it nowhere.
    pub share: f64,
}

/// The light a lamp gives (M10b slice DU; ADR-0034 §9): the fuel it burns and how fast. Light's
/// cost is its fuel, its tending and its fixture by the burning hour (research 11-13 §2.2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GoodLight {
    /// The good it burns, by index in the goods (resolved once the goods are known).
    pub fuel: Option<usize>,
    /// Kilograms of it burned an hour lit.
    pub kg_per_hour: f64,
    /// Content API 172 (M10b slice DY): its fuel comes by a main, not from its holder's stores, so
    /// it is no lamp a household fills (ADR-0034 §8).
    pub piped: bool,
}

/// What a good gives burned (M10a slice DP, ADR-0033 §1): heat, and the smoke that comes with it.
/// Fitness for a process is not here: a recipe names the fuels it takes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GoodFuel {
    /// Heat, megajoules a kilogram (research 07-06 §2.3).
    pub mj_per_kg: f64,
    /// Smoke a kilogram makes, against firewood's 1.
    pub smoke: f64,
    /// The technique a household must know to want it for its hearth, by index in the
    /// techniques (M10a slice DS: burning coal is a technique of its own, ADR-0033 §1); `None`
    /// for a fuel anyone burns.
    pub technique: Option<usize>,
    /// Kilograms of ash a kilogram burned leaves (ADR-0038 §2; research 12-10 §2.1: coal about
    /// 0.11, wood 0.003-0.01); 0 for none.
    pub ash_share: f64,
}

/// What a kilogram of `goods[g]` stands for at the hearth, in kilograms of the first fuel among
/// `goods` that asks no technique (firewood, the measure a household's need is given in), by their
/// heat (M10a slice DP): exactly 1 for that fuel itself, and for any fuel whose heat is not given.
pub fn fuel_ratio(goods: &[GoodDef], g: usize) -> f64 {
    let heat = |d: &GoodDef| d.fuel.map_or(1.0, |f| f.mj_per_kg);
    let reference = goods
        .iter()
        .find(|d| d.purpose == GoodUse::Fuel && d.fuel.is_none_or(|f| f.technique.is_none()))
        .map_or(1.0, heat);
    goods.get(g).map_or(1.0, |d| heat(d) / reference)
}

/// How a good burns (M6b slice BC; ADR-0022 §4, §5). Design priors: the reports give no
/// covering's catching heat or share of a store a burning roof takes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GoodFire {
    /// As a roof's covering: the exposure, kW/m², above which it catches at the fire's
    /// `reference_moisture`; 0 for one that does not catch from a neighbour's heat.
    pub catch_kw_m2: f64,
    /// The share of what lies under a roof that burns when the building is fully involved.
    pub burns: f64,
}

impl GoodDef {
    /// It is eaten only cooked over a fire.
    pub fn cooked(&self) -> bool {
        self.eaten == Eaten::Cooked
    }

    /// It can be eaten as it is or cooked, without a recipe first.
    pub fn edible(&self) -> bool {
        self.purpose == GoodUse::Food && self.eaten != Eaten::Never && self.kcal_per_kg > 0.0
    }

    /// It is kept back from another good (seed).
    pub fn kept_back(&self) -> bool {
        self.reserve_for.is_some()
    }
}

/// A skill: a domain people get better at with practice (ADR-0006 §2).
#[derive(Clone, Debug, PartialEq)]
pub struct SkillDef {
    /// Content id, for example `core:skill/knapping`.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Hours of practice that close 80 % of the gap to mastery (research 06-08 §5.2).
    pub t80_h: f64,
    /// Work speed by level: `(level, factor)`, ascending.
    pub speed: Vec<(f64, f64)>,
    /// Life of the tools made, by level: `(level, factor)`, ascending.
    pub quality: Vec<(f64, f64)>,
    /// Levels a grown founder brings: drawn evenly between the two.
    pub founder_level: [f64; 2],
}

impl SkillDef {
    /// The level after `hours` more practice from `level`: s′ = s + (1 − s)(1 − e^(−kE)) with
    /// k = ln 5 / T80 (research 06-08 §5.2), mastery being level 1.
    pub fn practised(&self, level: f64, hours: f64) -> f64 {
        let k = 5f64.ln() / self.t80_h.max(1e-6);
        let s = level.clamp(0.0, 1.0);
        (s + (1.0 - s) * (1.0 - (-k * hours.max(0.0)).exp())).clamp(0.0, 1.0)
    }
}

/// Who holds ground once it is broken (ADR-0007 §2; research 08-09 §1.2: claims form by first
/// cultivation, or by membership and allocation).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LandHolder {
    /// The household that broke it.
    Breaker,
    /// The settlement it lies by.
    Settlement,
}

/// How the use of broken ground is given (ADR-0007 §2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LandUse {
    /// Its holder works it, or lets it where leasing is allowed.
    Holder,
    /// Its settlement gives each household fields to work by how many it feeds, at a yearly
    /// review and when households form or end (research 08-09 §5.2).
    Need,
}

/// What becomes of a household's holdings when it is no more (ADR-0007 §2; research 08-09 §1.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Succession {
    /// All of it goes to one heir: the household its people joined, or its nearest kin's.
    Heir,
    /// Its fields are shared out among its heirs' households, whole fields as near equal in
    /// area as they can be.
    Divided,
    /// It returns to the settlement.
    Settlement,
}

macro_rules! named {
    ($t:ty, $($v:path => $n:literal),+ $(,)?) => {
        impl $t {
            /// Every value, in a fixed order.
            pub const ALL: &'static [$t] = &[$($v),+];

            /// The authored name.
            pub fn name(self) -> &'static str {
                match self {
                    $($v => $n),+
                }
            }

            /// The value with an authored name.
            pub fn from_name(name: &str) -> Option<$t> {
                Self::ALL.iter().copied().find(|v| v.name() == name)
            }
        }
    };
}

named!(LandHolder, LandHolder::Breaker => "breaker", LandHolder::Settlement => "settlement");
named!(LandUse, LandUse::Holder => "holder", LandUse::Need => "need");
named!(
    Succession,
    Succession::Heir => "heir",
    Succession::Divided => "divided",
    Succession::Settlement => "settlement",
);

/// What a lease is, where a regime allows one (ADR-0007 §3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LeaseRules {
    /// The share of the grain threshed from a let field that goes to its holder.
    pub holder_share: f64,
    /// Crop years a lease runs before it is renewed or ends.
    pub term_years: u32,
}

/// A property regime: who holds, works, lets and inherits land (ADR-0007 §2). Chosen for a
/// world when it is created; its name is content, not a state the engine switches between.
#[derive(Clone, Debug, PartialEq)]
pub struct RegimeDef {
    /// Content id, for example `core:regime/household`.
    pub id: String,
    /// Display name.
    pub name: String,
    /// What it means for the people who live under it, in a sentence or two.
    pub description: String,
    /// The regime a new world gets unless another is chosen.
    pub is_default: bool,
    /// Who holds ground once it is broken.
    pub holder: LandHolder,
    /// How its use is given.
    pub land_use: LandUse,
    /// Under [`LandUse::Need`], the day of the year (0 = 1 January) of the yearly review.
    pub review_day: u16,
    /// What becomes of a household's holdings when it is no more.
    pub succession: Succession,
    /// A new couple's household takes a share of its families' fields, as of their stores.
    pub union_share: bool,
    /// Whether use may be let, and on what terms.
    pub lease: Option<LeaseRules>,
}

impl RegimeDef {
    /// The rules every world lived by before regimes (M1 to M3a slice J): the household that
    /// breaks ground holds and works it, and when a household is no more everything goes to one
    /// heir. For content with no regimes, and worlds whose regime the content no longer has.
    pub fn legacy() -> RegimeDef {
        RegimeDef {
            id: String::new(),
            name: "Household fields".to_owned(),
            description: "A household holds the ground it breaks and leaves it to one heir."
                .to_owned(),
            is_default: true,
            holder: LandHolder::Breaker,
            land_use: LandUse::Holder,
            review_day: 45,
            succession: Succession::Heir,
            union_share: false,
            lease: None,
        }
    }
}

/// A recipe: what goes in, what comes out, the work and the tools (ADR-0006 §2).
#[derive(Clone, Debug, PartialEq)]
pub struct RecipeDef {
    /// Content id, for example `core:recipe/grind_grain`.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Inputs per unit made: `(good, amount in its unit)`.
    pub inputs: Vec<(usize, f64)>,
    /// Outputs per unit made.
    pub outputs: Vec<(usize, f64)>,
    /// Inputs per session, whatever its size (the fuel to heat an oven).
    pub session_inputs: Vec<(usize, f64)>,
    /// Labour per unit, hours of a capable adult of middling skill.
    pub unit_h: f64,
    /// Labour per session, hours.
    pub session_h: f64,
    /// Most units one session makes; 0 for no limit beyond time and inputs.
    pub max_units: f64,
    /// Tools it needs and wears, by index in the goods.
    pub tools: Vec<usize>,
    /// The skill it uses and trains, by index in the skills.
    pub skill: Option<usize>,
    /// The technique working it needs, by index in the techniques (ADR-0008 §1).
    pub technique: Option<usize>,
    /// Days a batch runs once started, unattended (a charcoal burn, a smelt): 0 for a recipe
    /// whose outputs come at the end of the session (M10a slice DP, ADR-0033 §2). Its inputs are
    /// taken when the batch is started and its outputs given when it is opened, on a visit once
    /// its days are past.
    pub elapsed_days: f64,
    /// Kilowatt-hours a unit takes from a powered station (M10a slice DR, ADR-0033 §5; content
    /// API 160): a session makes no more than the station's power over its hours allows. 0 for
    /// work done by hand.
    pub kwh_per_unit: f64,
}

/// A harm that comes on a household (slice B06).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hazard {
    Fire,
    Flood,
    Illness,
    Hunger,
}

impl Hazard {
    /// Every hazard, in the order content lists them.
    pub const ALL: [Hazard; 4] = [Hazard::Fire, Hazard::Flood, Hazard::Illness, Hazard::Hunger];

    /// Its name in content.
    pub fn name(self) -> &'static str {
        match self {
            Hazard::Fire => "fire",
            Hazard::Flood => "flood",
            Hazard::Illness => "illness",
            Hazard::Hunger => "hunger",
        }
    }
}

/// The troubles trying toward a technique might ease, beside food spoiling: what someone who has
/// one of them would be busy with when they came upon it. It says what the trouble is, never what
/// they would find: nobody who tries knows that.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Answers {
    /// Works that eat a household's hours, by index in the activities.
    pub activities: Vec<usize>,
    /// Goods a household needs and goes without, by index in the goods.
    pub goods: Vec<usize>,
    /// Harms that come on it.
    pub hazards: Vec<Hazard>,
    /// Wants of theirs that go unmet, by index in the wants (slice B05).
    pub wants: Vec<usize>,
}

impl Answers {
    /// Whether it eases none.
    pub fn is_empty(&self) -> bool {
        self.activities.is_empty()
            && self.goods.is_empty()
            && self.hazards.is_empty()
            && self.wants.is_empty()
    }
}

/// How the way of working a technique's recipes gets better with a place's practice (slice B14a;
/// content API 257): the hours its hands need fall from the first toward `least_hours` of them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Better {
    /// Hours of practice in one place that bring it half of the way.
    pub half_h: f64,
    /// The share of the first hours that endless practice would leave, at least
    /// [`crate::better::LEAST_HOURS`] and under 1.
    pub least_hours: f64,
}

/// A technique: a practical capability people know, learn and can lose (ADR-0008 §1). What it
/// gates is named by the work: recipes, activities and building programs name the technique
/// they need.
#[derive(Clone, Debug, PartialEq)]
pub struct TechniqueDef {
    /// Content id, for example `core:technique/emmer_growing`.
    pub id: String,
    /// Display name, for example "Growing emmer".
    pub name: String,
    /// What a competent person can do, completing "A competent person can …".
    pub can: String,
    /// The skill whose practice it is, by index in the skills.
    pub domain: Option<usize>,
    /// Prerequisites: alternative routes, each a set of techniques by index; empty for none.
    pub requires: Vec<Vec<usize>>,
    /// Activities whose practice counts toward finding it, by index in the activities.
    pub tried_in: Vec<usize>,
    /// Goods a household must hold to try it (the feasibility gate), by index in the goods.
    pub needs: Vec<usize>,
    /// Goods its settlement must know a deposit of, with some left, to try it (M10a slice DS:
    /// coal burned where it shows at the surface), by index in the goods.
    pub needs_known: Vec<usize>,
    /// Qualified hours of experiment to a median find (E50, research 07-01 §5.3).
    pub e50_h: f64,
    /// Hours of work beside someone who knows it that teach it.
    pub learn_h: f64,
    /// Children brought up in a household that knows it learn it at the work's age.
    pub upbringing: bool,
    /// The household problem it answers, which draws people to try toward it (ADR-0008 §3):
    /// goods lost to spoilage, by index in the goods.
    pub answers_spoilage: Vec<usize>,
    /// The other troubles trying toward it might ease (slice B06).
    pub answers: Answers,
    /// The share of each complication's deaths in childbirth an attendant who knows it prevents
    /// (M10c slice EA; content API 179), by [`Complication`]; all nought for most.
    pub birth: [f64; COMPLICATIONS],
    /// How many learners one teacher's session serves whole (M10c slice EB, second part; content
    /// API 180; research 06-08 §5.3: 1-3 for crafts, 15-40 for elementary group work); beyond it,
    /// each learner's share of the session falls.
    pub group: u16,
    /// How many times its `learn_h` learning it from a record alone takes (M10c slice EC;
    /// content API 182; research 07-09 §1.10: codifiability); 0: it cannot be learnt from the
    /// page, only heard of there.
    pub codified: f64,
    /// The share of its chances of a child a couple who know it escape while they are wholly minded
    /// to wait (slice B13a; content API 252); 0 for what has nothing to do with it.
    pub spares_births: f64,
    /// How its recipes' work gets better with a place's practice; none by default, and a place
    /// then becomes no better at it however long it works.
    pub better: Option<Better>,
}

/// The authored activities, goods and crops.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Catalog {
    /// Activities, in content id order. Their index is how people and saves refer to them.
    pub activities: Vec<ActivityDef>,
    /// Goods, in content id order. Their index is how stores refer to them.
    pub goods: Vec<GoodDef>,
    /// Crops, in content id order. Their index is how fields refer to them.
    pub crops: Vec<CropParams>,
    /// Building programs, in content id order.
    pub buildings: Vec<BuildingDef>,
    /// Recipes, in content id order.
    pub recipes: Vec<RecipeDef>,
    /// Skills, in content id order. Their index is how people's skills refer to them.
    pub skills: Vec<SkillDef>,
    /// Property regimes, in content id order (ADR-0007). A world keeps its regime's id.
    pub regimes: Vec<RegimeDef>,
    /// Techniques, in content id order (ADR-0008). Their index is how people's knowledge
    /// refers to them.
    pub techniques: Vec<TechniqueDef>,
    /// Policy templates, in content id order (ADR-0013 §3). Laws refer to them by index, saves
    /// by content id.
    pub policies: Vec<crate::polity::PolicyDef>,
    /// Norm templates, in content id order (ADR-0016 §4). People's states refer to them by
    /// index, saves by content id.
    pub norms: Vec<crate::norm::NormDef>,
    /// Values, in content id order (M4c slice AG, ADR-0016 §4). What people hold refers to them
    /// by index, saves by content id.
    pub values: Vec<crate::values::ValueDef>,
    /// Ideologies, in content id order (M4c slice AG, ADR-0016 §4). Holdings refer to them by
    /// index, saves by content id.
    pub ideologies: Vec<crate::ideology::IdeologyDef>,
    /// Bridge systems, in content id order (M5c slice AW). Crossings refer to them by index,
    /// saves by content id.
    pub bridges: Vec<BridgeDef>,
    /// Vehicles, in content id order (M8b slice CO). Boats refer to them by index, saves by
    /// content id.
    pub vehicles: Vec<VehicleDef>,
    /// Well systems, in content id order (M6a slice AY, step three). Wells refer to them by
    /// index, saves by content id.
    pub wells: Vec<WellDef>,
    /// Diseases, in content id order (M6a slice AZ). Episodes refer to them by index, saves by
    /// content id.
    pub diseases: Vec<DiseaseDef>,
    /// What goods do by effect, and the wants they meet: side tables, so a good without an effect
    /// costs nothing (slice B02).
    pub effects: crate::effects::Effects,
}

/// A well system (content kind `well`, M6a slice AY, step three; ADR-0021 §3; research 03-02
/// §1.4, 12-01 §2.2): the shaft dug and how it is lined, the work a metre of it takes, how
/// deep its builders will go, and what rots its lining. What a well of it yields is worked out
/// from its own depth and the ground's water, never authored.
#[derive(Clone, Debug, PartialEq)]
pub struct WellDef {
    pub id: String,
    pub name: String,
    /// The technique its diggers need, by index, if any.
    pub technique: Option<usize>,
    /// The skill its diggers practise, by index, from which its lining's quality is drawn
    /// (ADR-0009 §6), if any.
    pub skill: Option<usize>,
    /// The radius dug, metres: earth taken out is the circle of it, deep as the shaft.
    pub dig_radius_m: f64,
    /// The radius inside the lining, metres: the water column's.
    pub radius_m: f64,
    /// Labour to line a metre of shaft, hours (the digging is the people profile's rate).
    pub lining_h_per_m: f64,
    /// How far below the water table its diggers expect to go, metres: the column they want.
    pub water_m: f64,
    /// The deepest its diggers will go, metres.
    pub max_depth_m: f64,
    /// The distance at which drawing from it no longer lowers the water table, metres (the
    /// radius of influence of 03-02 §1.4's inflow).
    pub influence_m: f64,
    /// Minutes to haul a load up a metre from the water to the ground, beyond filling the
    /// vessels: the lift at the source (ADR-0021 §1).
    pub lift_min_per_m: f64,
    /// The share of its lining rot takes in a year, on ground of wetness 1.
    pub loss_per_year: f64,
    /// How many may begin a session of work on one in a day: the room in its shaft.
    pub crew: u32,
    /// Labour to make one a lid and curb, hours (M6a slice BA).
    pub cover_h: f64,
    /// The share of what an open mouth would take of the runoff from the ground round it that a
    /// covered one takes (ADR-0021 §4: "far less into a covered, curbed well").
    pub covered_runoff: f64,
}

impl WellDef {
    /// Labour to dig and line a metre of shaft at `dig_h_per_m3` hours a cubic metre, hours.
    pub fn h_per_m(&self, dig_h_per_m3: f64) -> f64 {
        std::f64::consts::PI * self.dig_radius_m.powi(2) * dig_h_per_m3 + self.lining_h_per_m
    }

    /// The water column's area, square metres.
    pub fn area_m2(&self) -> f64 {
        std::f64::consts::PI * self.radius_m.powi(2)
    }
}

impl Catalog {
    /// The index of the vehicle with content id `id`, if any.
    pub fn vehicle_index(&self, id: &str) -> Option<usize> {
        self.vehicles.iter().position(|v| v.id == id)
    }

    /// The well system with content id `id`, by index.
    pub fn well_index(&self, id: &str) -> Option<usize> {
        self.wells.iter().position(|w| w.id == id)
    }
}

/// The routes a disease passes by (ADR-0021 §5; research 05-03 §1.2). Codes are part of content:
/// append only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiseaseRoute {
    /// Water drunk that carries it (M6a slice AZ, step two).
    Water,
    /// Living under one roof with someone shedding it: hands, food and shared vessels.
    Household,
    /// Company at the hearth with someone shedding it (M10c slice ED; ADR-0035 §4): breath and
    /// touch among those met.
    Company,
}

impl DiseaseRoute {
    /// Its key in content.
    pub fn key(self) -> &'static str {
        match self {
            DiseaseRoute::Water => "water",
            DiseaseRoute::Household => "household",
            DiseaseRoute::Company => "company",
        }
    }

    /// The route with a key.
    pub fn from_key(key: &str) -> Option<DiseaseRoute> {
        [
            DiseaseRoute::Water,
            DiseaseRoute::Household,
            DiseaseRoute::Company,
        ]
        .into_iter()
        .find(|r| r.key() == key)
    }
}

/// Inoculation with a disease (M10c slice ED, second part; research 05-05 §2.1): the technique
/// that gives it, by index in the catalog's techniques; the share of a natural infection's severe
/// share an inoculated course has (Jurin's 2.1% against 16.6% died); and the chance a household
/// believes those of it would take it where it is near (a design prior), against which it weighs
/// the inoculated course's deaths.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InoculationDef {
    pub technique: usize,
    pub deaths: f64,
    pub believed_take: f64,
}

/// Vaccination against a disease (M10c slice ED, third part; research 05-05 §2.1, §4): the
/// technique that gives it, by index in the catalog's techniques; the good it is given from, by
/// index in the goods, and the kilograms of it a person takes; the share of the disease's hazards
/// it turns away while whole; how long it stays whole, years, drawn evenly between the two; and
/// the years over which what it turns away then falls by a factor of e.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VaccinationDef {
    pub technique: usize,
    pub good: usize,
    pub dose_kg: f64,
    pub efficacy: f64,
    pub full_years: [f64; 2],
    pub waning_years: f64,
}

/// A duration a disease's clock draws, days: lognormal with this arithmetic mean and standard
/// deviation (research 05-03 §7.3); a standard deviation of 0 is the mean exactly.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Days {
    pub mean: f64,
    pub sd: f64,
}

impl Days {
    /// The duration for a standard normal draw `z`, days: 05-03 §7.3's lognormal with
    /// `σ² = ln(1 + s²/m²)` and `μ = ln m − σ²/2`.
    pub fn at(self, z: f64) -> f64 {
        if self.mean <= 0.0 {
            return 0.0;
        }
        if self.sd <= 0.0 {
            return self.mean;
        }
        let var = (1.0 + (self.sd / self.mean).powi(2)).ln();
        (self.mean.ln() - var / 2.0 + var.sqrt() * z).exp()
    }
}

/// A disease (content kind `disease`, M6a slice AZ; ADR-0021 §5; research 05-03 §1.1, §2.1,
/// §3.2, §7.2-§7.6): the routes it passes by, its own clocks (infection to symptoms, to
/// shedding, how long people are ill and shed), who has symptoms and who is severely ill, the
/// chance a day of dying while severely ill, and how long an infection protects. Nothing about
/// it is a rate of cases or deaths: those come from who meets it.
#[derive(Clone, Debug, PartialEq)]
pub struct DiseaseDef {
    pub id: String,
    pub name: String,
    pub routes: Vec<DiseaseRoute>,
    /// Infection to symptoms (and to the time shedding is reckoned from), days.
    pub incubation: Days,
    /// How many days before symptoms shedding begins (0: with them; never before infection).
    pub shed_lead_days: f64,
    /// How long shedding lasts from its start, days; and how long it goes on after illness
    /// ends (05-03 §2.1: Shigella's up to two weeks).
    pub shed: Days,
    pub shed_after: Days,
    /// The share of infections with symptoms, and how long those are ill, days.
    pub symptomatic: f64,
    pub ill: Days,
    /// Of those with symptoms, the share severely ill, by age `(years, share)`, interpolated.
    pub severe_by_age: Vec<(f64, f64)>,
    /// The chance a day of dying while severely ill (05-03 §7.6: a hazard by stage, never a
    /// fate drawn at infection).
    pub severe_death_per_day: f64,
    /// How long an infection protects against another, years: drawn evenly between the two.
    pub immunity_years: [f64; 2],
    /// The hazard a day each member shedding it puts on each other member of a household
    /// (05-03 §7.2: summed over routes, drawn once a day).
    pub household_hazard: f64,
    /// The hazard an hour in company at the hearth with one shedding it puts on each they meet
    /// (M10c slice ED; content API 184), summed with the day's other hazards.
    pub company_hazard: f64,
    /// How it may be given on purpose to protect from it, mildly (M10c slice ED, second part;
    /// content API 185), if it may.
    pub inoculation: Option<InoculationDef>,
    /// How it may be prevented by vaccination (M10c slice ED, third part; content API 186), if
    /// it may.
    pub vaccination: Option<VaccinationDef>,
    /// What someone sheds of it a day while ill, and while shedding without symptoms, in doses: a
    /// dose drunk is a hazard of 1 (12-02 §5.4's exponential dose-response with its rate folded
    /// into the unit).
    pub shed_ill_per_day: f64,
    pub shed_silent_per_day: f64,
    /// The share of it outside a body that dies a day, in heaps, the ground and water.
    pub decay_per_day: f64,
    /// The hours of care a day that count as tending someone ill of it, and what a severe day
    /// with that much care does to the chance of dying that day, as a relative risk (05-05
    /// §2.2: organized supportive care 0.95, a low-confidence prior).
    pub care_h_per_day: f64,
    pub care_rr: f64,
    /// Techniques a carer may know that bring that relative risk lower still, by index in the
    /// catalog's techniques: the least of those any carer that day knew holds (05-03 §3.2:
    /// rehydration brings cholera's fatality "below 1%").
    pub treatments: Vec<(usize, f64)>,
}

impl DiseaseDef {
    /// Whether it passes by `route`.
    pub fn passes_by(&self, route: DiseaseRoute) -> bool {
        self.routes.contains(&route)
    }
}

impl Catalog {
    /// The disease with content id `id`, by index.
    pub fn disease_index(&self, id: &str) -> Option<usize> {
        self.diseases.iter().position(|d| d.id == id)
    }
}

/// How a vehicle goes (M8b slice CO; ADR-0029 §2), by its name in content.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VehicleMode {
    /// On water, paddled.
    Boat,
    /// On wheels, pulled by a person (M8b slice CP).
    Cart,
    /// On track, pushed by people (M10b slice DV; ADR-0034 §3).
    Rail,
}

impl VehicleMode {
    /// Its name in content.
    pub fn name(self) -> &'static str {
        match self {
            VehicleMode::Boat => "boat",
            VehicleMode::Cart => "cart",
            VehicleMode::Rail => "rail",
        }
    }

    /// The mode named `name`, if any.
    pub fn from_name(name: &str) -> Option<VehicleMode> {
        match name {
            "boat" => Some(VehicleMode::Boat),
            "cart" => Some(VehicleMode::Cart),
            "rail" => Some(VehicleMode::Rail),
            _ => None,
        }
    }
}

/// A vehicle (M8b slice CO; ADR-0029 §2): a made thing that carries more than a person can.
/// Using one needs no technique; making one does.
#[derive(Clone, Debug, PartialEq)]
pub struct VehicleDef {
    pub id: String,
    pub name: String,
    pub mode: VehicleMode,
    /// The technique its makers need, by index, if any.
    pub technique: Option<usize>,
    /// The skill its makers practise, by index, if any.
    pub skill: Option<usize>,
    /// A tool its makers need, by good index, if any.
    pub tool: Option<usize>,
    /// The good it is made from, by index, and how many kilograms of it one takes.
    pub good: usize,
    pub material_kg: f64,
    /// Hours of work to make one, and how many may work on one at once.
    pub labour_h: f64,
    pub crew: u32,
    /// What it carries besides its crew, kilograms.
    pub payload_kg: f64,
    /// Water it needs under it loaded, metres.
    pub draft_m: f64,
    /// Its paddlers' speed through still water, metres a second.
    pub paddle_m_s: f64,
    /// Its beam, metres.
    pub width_m: f64,
    /// Years it lasts.
    pub life_years: f64,
    /// Kilograms a person loads or unloads a minute (ADR-0029 §5: handling is people's work).
    pub handling_kg_min: f64,
    /// The share of a reach's mean velocity it meets going upstream, keeping to the slack water
    /// along the banks (ADR-0029 §5 as amended).
    pub slack_share: f64,
    /// Minutes to board, push off, land and draw up on a crossing (the ferry brief §7.1; 0 for
    /// a cart or a wagon).
    pub board_min: f64,
    /// A cart's own mass, kilograms (M8b slice CP; 0 for a boat).
    pub tare_kg: f64,
    /// A cart's rolling resistance on a way that serves carts, and on a worn trail.
    pub way_resistance: f64,
    pub trail_resistance: f64,
    /// The most a person pulling a cart can pull, newtons, and their sustained power, watts.
    pub pull_n: f64,
    pub power_w: f64,
    /// The steepest grade down, rise over run, a cart's puller can hold it back on.
    pub brake_grade: f64,
    /// A wagon's rolling resistance on its track, and the gauge of track it runs on, metres
    /// (M10b slice DV; 0 for a boat or cart).
    pub rail_resistance: f64,
    pub gauge_m: f64,
    /// A rail vehicle's engine (M10b slice DW; content API 170): `None` for a wagon pushed by
    /// people, and for every boat and cart.
    pub engine: Option<RailEngine>,
}

/// The engine of a rail vehicle that pulls (M10b slice DW; ADR-0034 §3, ADR-0033 §7): the fuel it
/// burns, by good index, the share of the fuel's heat it turns into work at the wheels, and the
/// fastest it runs, metres a second. Its pull and power are the vehicle's `pull_n` (the most its
/// driven wheels hold before they slip) and `power_w`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RailEngine {
    pub fuel: usize,
    pub efficiency: f64,
    pub top_speed_m_s: f64,
}

impl VehicleDef {
    /// How the ground sees a cart of this vehicle carrying `load_kg`, pulled by someone who walks
    /// at `walk_m_s` (M8b slice CP), or driven by its engine, no faster than its top speed (M11b,
    /// second part).
    pub fn wheels(&self, load_kg: f64, walk_m_s: f64) -> civ_land::carting::Wheels {
        civ_land::carting::Wheels {
            mass_kg: self.tare_kg + load_kg.max(0.0),
            width_m: self.width_m,
            way_c: self.way_resistance,
            trail_c: self.trail_resistance,
            pull_n: self.pull_n,
            power_w: self.power_w,
            walk_m_s: self.engine.map_or(walk_m_s, |e| e.top_speed_m_s),
            brake_grade: self.brake_grade,
        }
    }

    /// The fuel a motor cart of this vehicle burns on a trip of `travel_min` minutes (M11b,
    /// second part; ADR-0036 §7): its engine running at its power the whole way, over its
    /// efficiency and its fuel's heat (research 07-06 §2.3), by good index and kilograms. `None`
    /// for a vehicle without an engine, or a rail vehicle (whose runs burn by their work).
    pub fn trip_fuel(&self, goods: &[GoodDef], travel_min: f64) -> Option<(usize, f64)> {
        let e = self.engine.filter(|_| self.mode == VehicleMode::Cart)?;
        let mj = goods.get(e.fuel)?.fuel?.mj_per_kg;
        let kwh = self.power_w / 1000.0 * travel_min.max(0.0) / 60.0;
        Some((e.fuel, civ_land::power::fuel_kg(kwh, mj, e.efficiency)))
    }

    /// How its track sees a wagon of this vehicle carrying `load_kg`, pushed by someone who
    /// walks at `walk_m_s` (M10b slice DV): wheels whose ground is the rail's.
    pub fn rail_wheels(&self, load_kg: f64, walk_m_s: f64) -> civ_land::carting::Wheels {
        civ_land::carting::Wheels {
            mass_kg: self.tare_kg + load_kg.max(0.0),
            width_m: self.width_m,
            way_c: self.rail_resistance,
            trail_c: self.rail_resistance,
            pull_n: self.pull_n,
            power_w: self.power_w,
            walk_m_s,
            brake_grade: self.brake_grade,
        }
    }

    /// How the river sees it.
    pub fn hull(&self) -> civ_land::boating::Hull {
        civ_land::boating::Hull {
            draft_m: self.draft_m,
            paddle_m_s: self.paddle_m_s,
            slack_share: self.slack_share,
        }
    }
}

impl VehicleDef {
    /// Whether it is a wagon: a rail vehicle with no engine, pushed by people (M10b slice DW).
    pub fn is_wagon(&self) -> bool {
        self.mode == VehicleMode::Rail && self.engine.is_none()
    }

    /// Days it lasts, at 365.25 a year.
    pub fn life_days(&self) -> f64 {
        self.life_years * 365.25
    }
}

/// A bridge system (content kind `bridge`, M5c slice AW; research 11-07 §2.1): the clear spans
/// it may be proposed for, the members it is made of, the work it takes, and what wears and
/// fails it. What a bridge of it can carry is worked out from its own members and condition
/// (11-07 §1.3), never authored.
#[derive(Clone, Debug, PartialEq)]
pub struct BridgeDef {
    pub id: String,
    pub name: String,
    /// The technique its builders need, by index, if any.
    pub technique: Option<usize>,
    /// The skill its builders practise, by index, from which its members' quality is drawn
    /// (ADR-0009 §6), if any.
    pub skill: Option<usize>,
    /// The good its members are made of, by index: one with `[timber]` strengths.
    pub good: usize,
    /// The members' density, kg/m³, for their own weight.
    pub density_kg_m3: f64,
    /// Clear spans it may be proposed for, metres (11-07 §2.1's envelope).
    pub span_m: (f64, f64),
    /// Main members side by side, and the diameters they may be cut to, centimetres.
    pub members: u32,
    pub diameter_cm: (f64, f64),
    /// How far each end rests on a bank beyond the channel, metres.
    pub bearing_m: f64,
    /// Walking speed on it, as a share of dry ground's.
    pub deck_factor: f64,
    /// Labour, hours for each metre of member length (11-07 §2.3's guardrails).
    pub labour_h_per_m: f64,
    /// The share of the members' effective section lost to rot in a year.
    pub loss_per_year: f64,
    /// The margin builders size its members to, over its own weight and one walker.
    pub margin: f64,
    /// The chance someone on it dies when it gives way under them.
    pub fall_kills: f64,
    /// How many may begin a session of work on one in a day: the room to work on it (M5c slice
    /// AX; research 11-07 §2.3, 11-11 §1.3).
    pub crew: u32,
}

impl Catalog {
    /// The bridge system with content id `id`, by index.
    pub fn bridge_index(&self, id: &str) -> Option<usize> {
        self.bridges.iter().position(|b| b.id == id)
    }
}

impl Catalog {
    /// The regime with content id `id`.
    pub fn regime(&self, id: &str) -> Option<&RegimeDef> {
        self.regimes.iter().find(|r| r.id == id)
    }

    /// The default regime (content validation guarantees exactly one), if there are any.
    pub fn default_regime(&self) -> Option<&RegimeDef> {
        self.regimes
            .iter()
            .find(|r| r.is_default)
            .or(self.regimes.first())
    }
}

/// An authored building program with what people decide when they design one (ADR-0004 §2,
/// ADR-0009 §1): a hut, or a frame building in bays.
#[derive(Clone, Debug, PartialEq)]
pub struct BuildingDef {
    /// Content id, for example `core:building/hut`.
    pub id: String,
    /// Display name.
    pub name: String,
    /// What its buildings are for: a dwelling, a store or a workshop.
    pub use_: civ_land::PlotUse,
    /// Its grammar's rules: every dimension, labour and material figure.
    pub rules: civ_grammar::ProgramRules,
    /// The good each material slot is made of, by index in the goods.
    pub materials: Vec<usize>,
    /// Wall height people build to, centimetres.
    pub eave_cm: i32,
    /// Roof pitch people build to, hundredths of a degree.
    pub pitch_centideg: i32,
    /// The day of the year a household wants to be under a roof by.
    pub roof_by_day: u16,
    /// The technique building it needs, by index in the techniques (ADR-0008 §1).
    pub technique: Option<usize>,
    /// The sizes people build a frame program's bays and members to (`None` for a hut).
    pub design: Option<FrameDesign>,
    /// Every shape people would build it in, with what each gives and costs, cheapest first
    /// ([`crate::build::shapes`]; derived from the rest when the content is compiled).
    pub shapes: Vec<crate::build::ShapeCost>,
    /// The skill building it uses and trains, by index in the skills (ADR-0009 §6).
    pub skill: Option<usize>,
    /// How its parts wear and decay (ADR-0009 §4).
    pub upkeep: Upkeep,
    /// The technique that opens each of frame version 3's systems, by index in the techniques:
    /// a trussed roof, storeyed posts and wall ties (ADR-0031 §2), and version 4's steel skeleton
    /// (ADR-0037 §3), and version 5's concrete frame (ADR-0037, amendment of 2026-11-01); `None`
    /// where none does.
    pub systems: [Option<usize>; 5],
    /// Who weighs building one at all (slice B21).
    pub when: BuildingWhen,
}

/// What a household must have for it to weigh a building program (slice B21), beside knowing how.
/// The default asks nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BuildingWhen {
    /// A dwelling weighed only by a household whose spare floor would let, by the lets begun and
    /// the roofless in its settlement (ADR-0040 §5).
    pub to_let: bool,
    /// A house for drives, of the `work` use: weighed only by a household whose drives, its firms'
    /// among them and water's apart, are rated at more kilowatts than this together, and no firm's
    /// workplace. 0 for any other building.
    pub drive_kw: f64,
}

impl BuildingWhen {
    /// Whether it is a house for drives.
    pub fn houses_drives(&self) -> bool {
        self.drive_kw > 0.0
    }
}

/// How one kind of a building's parts wears or decays (ADR-0009 §4).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wear {
    /// Share of its section or covering lost a year.
    pub per_year: f64,
    /// The share lost at which it shows.
    pub shows_at: f64,
}

/// How a building program's parts wear and decay (ADR-0009 §4), by kind of component group.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Upkeep {
    /// A covering in the weather: it leaks once it shows.
    pub covering: Wear,
    /// Posts set in the ground, at their foot, on ground of wetness 1.
    pub posts: Wear,
    /// Wattle and daub, at a wall's foot.
    pub infill: Wear,
    /// Timber under a covering, at a full leak (and not at all under a sound one).
    pub under_leak: Wear,
}

/// The sizes people build a frame program to (ADR-0009 §2): its bays' length and width, its
/// posts', walls', joists' and eaves' sizes, and how high its floor is raised. What varies between buildings of it is how many bays,
/// storeys and lofts they have.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameDesign {
    /// Length of a bay, centimetres.
    pub bay_cm: i32,
    /// Width between the long walls, centimetres.
    pub width_cm: i32,
    /// Diameter of a post, centimetres.
    pub post_cm: i32,
    /// Thickness of a wall, centimetres.
    pub wall_cm: i32,
    /// How far the roof reaches beyond the walls, centimetres.
    pub overhang_cm: i32,
    /// Diameter of a joist, centimetres.
    pub joist_cm: i32,
    /// Height of a raised floor above the ground, centimetres (0 for a floor on the ground).
    pub floor_raise_cm: i32,
}

impl BuildingDef {
    /// The grammar its buildings are expanded by.
    pub fn grammar(&self) -> civ_grammar::Grammar {
        self.rules.grammar()
    }

    /// Its rules, if it is a hut program.
    pub fn hut(&self) -> Option<&civ_grammar::HutRules> {
        match &self.rules {
            civ_grammar::ProgramRules::Hut(r) => Some(r),
            civ_grammar::ProgramRules::Frame(_) => None,
        }
    }
}

impl Catalog {
    /// The activity with this content id.
    pub fn index_of(&self, id: &str) -> Option<usize> {
        self.activities.iter().position(|a| a.id == id)
    }

    /// The good with this content id.
    pub fn good_index(&self, id: &str) -> Option<usize> {
        self.goods.iter().position(|g| g.id == id)
    }

    /// The crop with this content id.
    pub fn crop_index(&self, id: &str) -> Option<usize> {
        self.crops.iter().position(|c| c.id == id)
    }

    /// The building program with this content id.
    pub fn building_index(&self, id: &str) -> Option<usize> {
        self.buildings.iter().position(|b| b.id == id)
    }

    /// Whether program `id` is a home: a dwelling, not a store or a workshop.
    pub fn is_dwelling(&self, id: &str) -> bool {
        self.use_of(id) == Some(civ_land::PlotUse::Dwelling)
    }

    /// What program `id`'s buildings are for, if the content has it.
    pub fn use_of(&self, id: &str) -> Option<civ_land::PlotUse> {
        self.building_index(id).map(|i| self.buildings[i].use_)
    }

    /// Whether program `id` is a house for drives, and so no workshop (slice B21).
    pub fn houses_drives(&self, id: &str) -> bool {
        self.building_index(id)
            .is_some_and(|i| self.buildings[i].when.houses_drives())
    }

    /// The skill with this content id.
    pub fn skill_index(&self, id: &str) -> Option<usize> {
        self.skills.iter().position(|s| s.id == id)
    }

    /// The technique with this content id.
    pub fn technique_index(&self, id: &str) -> Option<usize> {
        self.techniques.iter().position(|t| t.id == id)
    }

    /// The technique an activity's work needs: its own, or its recipe's (ADR-0008 §1). Building
    /// work needs the technique of the building it works on, which the activity does not name.
    pub fn technique_of(&self, def: &ActivityDef) -> Option<usize> {
        def.technique.or_else(|| {
            def.recipe
                .and_then(|r| self.recipes.get(r))
                .and_then(|r| r.technique)
        })
    }

    /// The youngest age at which anyone does work that technique `t` gates, years: the age a
    /// child brought up with it learns it (ADR-0008 §4). Building programs are worked by the
    /// `build` activities, well systems by the `well` ones, and a disease's treatments by the
    /// `tend` ones; a technique no work gates but a vehicle's making, by that work.
    pub fn work_age(&self, t: usize) -> Option<f64> {
        let builds = self.buildings.iter().any(|b| b.technique == Some(t));
        let digs = self.wells.iter().any(|w| w.technique == Some(t));
        let treats = self
            .diseases
            .iter()
            .any(|d| d.treatments.iter().any(|&(x, _)| x == t));
        let age = |gates: &dyn Fn(&ActivityDef) -> bool| {
            self.activities
                .iter()
                .filter(|a| gates(a))
                .map(|a| a.min_age_years)
                .reduce(f64::min)
        };
        age(&|a| {
            self.technique_of(a) == Some(t)
                || (builds && a.behavior == Behavior::Build)
                || (digs && a.behavior == Behavior::Well)
                || (treats && a.behavior == Behavior::Tend)
        })
        .or_else(|| {
            // A technique only a vehicle's making needs is learnt for the work on one (M8b slice
            // CP, third part): wheels on an axle for a cart.
            let makes = |mode: VehicleMode| {
                self.vehicles
                    .iter()
                    .any(|v| v.mode == mode && v.technique == Some(t))
            };
            let (boats, carts) = (makes(VehicleMode::Boat), makes(VehicleMode::Cart));
            age(&|a| {
                (boats && a.behavior == Behavior::Boat) || (carts && a.behavior == Behavior::Cart)
            })
        })
    }

    /// The tools an activity needs: its own, or its recipe's, each once (its own first, in no
    /// particular order). Asked for every decision, so it allocates nothing.
    pub fn tools_of<'a>(&'a self, def: &'a ActivityDef) -> impl Iterator<Item = usize> + 'a {
        let own = def.tools.as_slice();
        let recipe = def
            .recipe
            .and_then(|r| self.recipes.get(r))
            .map_or(&[][..], |r| r.tools.as_slice());
        let first = |list: &'a [usize]| {
            list.iter()
                .enumerate()
                .filter(move |&(i, t)| !list[..i].contains(t))
                .map(|(_, &t)| t)
        };
        first(own).chain(first(recipe).filter(move |t| !own.contains(t)))
    }
}

/// Basal metabolism and body size (research 05-02 §2.1–2.2; FAO/WHO/UNU Schofield equations).
#[derive(Clone, Debug, PartialEq)]
pub struct EnergyParams {
    /// Basal metabolic rate per age band, `(slope kcal/kg/day, intercept kcal/day)`, for males.
    /// Bands start at [`EnergyParams::bmr_band_starts`].
    pub bmr_male: Vec<(f64, f64)>,
    /// The same for females.
    pub bmr_female: Vec<(f64, f64)>,
    /// First age of each BMR band, years.
    pub bmr_band_starts: Vec<f64>,
    /// Body mass by age: `(age years, male kg, female kg)`, ascending.
    pub mass_by_age: Vec<(f64, f64, f64)>,
    /// Physical activity ratio while walking.
    pub walk_par: f64,
    /// Physical activity ratio between activities (standing about).
    pub idle_par: f64,
    /// Hours a meal keeps someone full.
    pub satiety_hours: f64,
    /// Hours from the end of satiety to full hunger.
    pub hunger_ramp_hours: f64,
    /// Energy deficit that adds one unit of hunger, kcal.
    pub deficit_unit_kcal: f64,
    /// Largest energy surplus the body banks, kcal.
    pub max_surplus_kcal: f64,
    /// Energy the body can draw on in a shortage, kcal per kilogram of body mass: the floor of
    /// the energy balance.
    pub reserve_kcal_per_kg: f64,
    /// Food kept back (seed) is eaten only once a person has drawn this share of that reserve:
    /// people go hungry for days before they eat next year's sowing.
    pub eat_reserve_at_deficit: f64,
    /// Minutes a meal takes.
    pub meal_minutes: u32,
}

/// Sleep pressure, two-process model (research 04-02 §2.2, 01-09).
#[derive(Clone, Debug, PartialEq)]
pub struct SleepParams {
    /// Time constant of pressure building while awake, hours.
    pub tau_awake_h: f64,
    /// Time constant of pressure falling while asleep, hours.
    pub tau_asleep_h: f64,
    /// Pressure at which a sleeper wakes.
    pub wake_pressure: f64,
    /// Shortest night's sleep, hours.
    pub min_hours: f64,
    /// Longest night's sleep, hours.
    pub max_hours: f64,
    /// Shortest daytime nap, minutes.
    pub nap_min_minutes: f64,
    /// Longest daytime nap, minutes.
    pub nap_max_minutes: f64,
    /// Weight of sleep pressure in daylight, relative to night (circadian factor).
    pub day_factor: f64,
    /// Usual bedtime, hours after sunset. The weight keeps its daylight value until an hour
    /// before, then rises to its night value: alertness holds through the evening and the sleep
    /// gate opens near habitual bedtime (research 04-02: sleep onset about 3.3 h after sunset).
    pub bedtime_after_sunset_hours: f64,
}

/// Relatedness: closeness to others, eased toward the quality of present company
/// (research 04-01 §2.3).
#[derive(Clone, Debug, PartialEq)]
pub struct SocialParams {
    /// Time constant, hours.
    pub tau_h: f64,
    /// Quality gained per companion present when sitting together.
    pub quality_per_companion: f64,
    /// Quality of time spent among one's household without sitting together.
    pub household_quality: f64,
}

/// What a household keeps and carries.
#[derive(Clone, Debug, PartialEq)]
pub struct HouseholdParams {
    /// Water used per person per day, litres (research 10-01 §2.1).
    pub water_l_per_person_day: f64,
    /// Litres one person carries per trip.
    pub carry_water_l: f64,
    /// What a person uses a day by the walk to the water (M6a slice AY, ADR-0021 §1): pairs of
    /// one-way minutes and litres, minutes rising, interpolated between and held beyond the
    /// ends. Empty: `water_l_per_person_day` whatever the walk.
    pub water_use_by_walk: Vec<(f64, f64)>,
    /// Days of water a household tries to keep.
    pub water_target_days: f64,
    /// Days of food a household tries to keep.
    pub food_target_days: f64,
    /// Days of food ready to eat (bread, porridge meal) a household tries to keep in hand.
    pub ready_food_days: f64,
    /// Days of food beyond its next harvest a household wants in store to see it through.
    pub harvest_margin_days: f64,
    /// How many times as long goods keep on a raised store's floor as elsewhere under a roof
    /// (ADR-0009 §5; research 08-02 §7.1).
    pub raised_store_factor: f64,
    /// Days of each food that is a step from ready (flour) a household tries to keep.
    pub processed_food_days: f64,
    /// What one person carries home, kilograms.
    pub carry_kg: f64,
    /// Firewood a household burns per member per day, by month, January first, kilograms.
    pub fuel_kg_per_person_day: [f64; 12],
    /// Days of firewood a household tries to keep.
    pub fuel_target_days: f64,
    /// Days of food in a settlement's stores below which the chronicle notes a shortage.
    pub short_food_days: f64,
    /// Days of food above which the chronicle notes that a shortage is over.
    pub recovered_food_days: f64,
    /// Food energy a person needs per day on average, kcal (for days-of-supply arithmetic).
    pub daily_kcal_per_person: f64,
    /// A household out of food whose members have drawn on average this share of their bodies'
    /// reserve may give up and leave the valley...
    pub leave_at_depletion: f64,
    /// ...with at most this chance a day...
    pub leave_per_day: f64,
    /// ...unless a crop of theirs ripens within this many days.
    pub leave_unless_ripe_within_days: f64,
    /// The day's chance is weighed (M4a slice Z): points toward going for the whole of the wait to
    /// its next harvest that its food, what others could spare it and any relief it may ask for
    /// would not cover...
    pub leave_w_gap: f64,
    /// ...points toward staying for a whole year's food its fields should bring, what leaving
    /// gives up...
    pub leave_w_stake: f64,
    /// ...and points toward staying before either; the day's chance is `leave_per_day` times the
    /// logistic of going's points less staying's.
    pub leave_stay: f64,
}

impl HouseholdParams {
    /// Litres a person uses a day when the water is `walk_min` minutes' walk away, one way
    /// (ADR-0021 §1): `water_use_by_walk` interpolated, held beyond its ends.
    /// The one-way walk to water, minutes, from which a household's walk is far (M6a slice BA,
    /// step four): where its people begin to use less water for the walk, the first point of
    /// `water_use_by_walk`. None without the curve: then no walk is far.
    pub fn far_walk_min(&self) -> Option<f64> {
        self.water_use_by_walk.first().map(|p| p.0)
    }

    pub fn water_use_l(&self, walk_min: f64) -> f64 {
        let curve = &self.water_use_by_walk;
        let (Some(&first), Some(&last)) = (curve.first(), curve.last()) else {
            return self.water_l_per_person_day;
        };
        if walk_min <= first.0 {
            return first.1;
        }
        if walk_min >= last.0 {
            return last.1;
        }
        for w in curve.windows(2) {
            let ((m0, l0), (m1, l1)) = (w[0], w[1]);
            if walk_min <= m1 {
                let t = if m1 > m0 {
                    (walk_min - m0) / (m1 - m0)
                } else {
                    1.0
                };
                return l0 + (l1 - l0) * t;
            }
        }
        last.1
    }
}

/// How choices are scored and sampled (research 01-09 §4.3, 04-07 §2.3).
#[derive(Clone, Debug, PartialEq)]
pub struct DecisionParams {
    /// Softmax temperature as a fraction of the spread (standard deviation) of the candidates'
    /// utilities.
    pub temperature_sd_fraction: f64,
    /// Lowest temperature, utility points.
    pub min_temperature: f64,
    /// Points per unit of hunger.
    pub w_hunger: f64,
    /// Hunger beyond this adds nothing to the drive to find food: someone long hungry is not
    /// ever more driven, only weaker (a saturating response curve).
    pub max_hunger_drive: f64,
    /// Points per unit of sleep drive.
    pub w_sleep: f64,
    /// Points per unit of loneliness in the evening.
    pub w_social: f64,
    /// Points per unit of food shortage times the share of a day's food a trip brings.
    pub w_food: f64,
    /// Points per unit of the shortfall of stores against what will see the household through
    /// to its next harvest, times the worth of a trip for wild food.
    pub w_lean: f64,
    /// Points for useful work regardless of shortage (purpose).
    pub w_work: f64,
    /// Points per unit of firewood shortage times the worth of a trip.
    pub w_fuel: f64,
    /// Points per unit of the worth of field work: food for the year ahead.
    pub w_farm: f64,
    /// Points per unit of urgency: field work left over the work the household can still do
    /// before the season closes.
    pub w_deadline: f64,
    /// Points for building a household's roof, and for gathering what it is built of.
    pub w_shelter: f64,
    /// Points for making a tool the household lacks, and for gathering what it is made of.
    pub w_tools: f64,
    /// Days of household food a gathering trip must bring to be worth half as much as a very
    /// large haul.
    pub trip_half_worth_days: f64,
    /// Points per unit of water shortage.
    pub w_water: f64,
    /// Points lost per hour of walking.
    pub w_walk_hour: f64,
    /// Points lost per hour of hard work when tired, per unit of PAR above resting.
    pub w_effort: f64,
    /// Points lost by outdoor work that would run into darkness.
    pub w_dark: f64,
    /// Points for resting.
    pub w_rest: f64,
    /// Points for children's play.
    pub w_play: f64,
    /// Points for tending members of the household who are severely ill and still owed a day's
    /// care; half as much for those ill but not severely (M6a slice AZ, step three).
    pub w_tend: f64,
    /// Points for holding a session of a technique for each learner enrolled with them, up to
    /// its group (M10c slice EB, second part).
    pub w_teach: f64,
    /// Points for a session of study with the one they are enrolled to learn from (M10c slice
    /// EB, second part).
    pub w_study: f64,
    /// Points for a session writing down a technique only they of their settlement know (M10c
    /// slice EC).
    pub w_write: f64,
    /// Points for a session reading a record their household holds of a technique they do not
    /// know (M10c slice EC).
    pub w_read: f64,
}

/// The first people of a new world (research 05-01 §4.5).
#[derive(Clone, Debug, PartialEq)]
pub struct BandParams {
    /// People in a founding band unless the player chooses otherwise.
    pub default_size: u32,
    /// Smallest band the new-world dialog allows.
    pub min_size: u32,
    /// Largest band the new-world dialog allows.
    pub max_size: u32,
    /// Fewest unrelated families in a band.
    pub min_families: u32,
    /// Candidate camp sites scored when a band arrives.
    pub camp_candidates: u32,
    /// Distance within which people judge a camp site's surroundings, metres.
    pub site_radius_m: f64,
    /// Days of food each household carries in.
    pub provisions_days: f64,
    /// The good they carry it as, by index in the catalog's goods.
    pub provisions_good: usize,
    /// Seed each person brings, kilograms of the crop's seed good.
    pub seed_kg_per_person: f64,
    /// Chance that a family brings an elder.
    pub elder_chance: f64,
    /// Chance that a family brings an unmarried young adult.
    pub young_adult_chance: f64,
    /// Months between births when building founding families.
    pub birth_spacing_months: f64,
    /// Steepest ground a camp is made on, rise over run.
    pub site_max_slope: f64,
    /// Points per natural-log unit of the wild food around a site, measured in years of the
    /// band's needs.
    pub site_w_food: f64,
    /// Points per natural-log unit of the arable land within a field walk of a site, measured
    /// in the area the band means to crop (`farm.max_walk_minutes` of off-trail walking).
    pub site_w_arable: f64,
    /// Points lost per 100 m from fresh water.
    pub site_w_water_per_100m: f64,
    /// Points lost per percent of slope.
    pub site_w_slope_per_pct: f64,
    /// Points lost by a site lower than [`BandParams::site_flood_hand_m`] above the nearest
    /// stream.
    pub site_w_flood: f64,
    /// Height above the nearest stream below which a site floods, metres.
    pub site_flood_hand_m: f64,
    /// The beasts its families bring (slice B20d): none by the people profile, those of its start
    /// in a world made with one that brings some. A world whose founders bring none never has any,
    /// and nothing of beasts is reckoned there.
    pub beasts: Vec<BroughtBeast>,
}

/// A beast founding families bring, few and uneven (slice B20d).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BroughtBeast {
    /// The good it is, by index in the catalog's goods.
    pub good: usize,
    /// The share of families that bring any, 0 to 1.
    pub share: f64,
    /// The most a family brings: one that brings any brings from one to this, all alike likely.
    pub most: u32,
}

/// A crop households grow beside their grain, on ground the grain has borne (slice B20c): a pulse,
/// say.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SecondCrop {
    /// The crop, by index in the catalog's crops.
    pub crop: usize,
    /// The share of the food a household plans to grow that it means to grow of this crop, in whole
    /// fields and never more.
    pub share: f64,
}

/// How households farm: the crop they know, how much of their food they plan to grow, and where
/// their fields go (research 08-02 §10, 10-01 §2.3).
#[derive(Clone, Debug, PartialEq)]
pub struct FarmParams {
    /// The crop, by index in the catalog's crops.
    pub crop: usize,
    /// The crops they grow beside it: none by the people profile, those of its start in a world
    /// made with one that brings some (slice B20c).
    pub second: Vec<SecondCrop>,
    /// Share of a year's food a household plans to grow.
    pub grain_share: f64,
    /// Share of the crop's yield a household counts on when planning (a cautious harvest).
    pub plan_yield_share: f64,
    /// Share of the grain grown that is lost before it is eaten: in store, at the quern, and as
    /// food made ready goes off. A household grows its food over one less this.
    pub loss_share: f64,
    /// Days of grain a household aims to hold: beyond this a harvest is worth less.
    pub grain_target_days: f64,
    /// Hours of field work a capable adult gives a day, for planning what can be done in time.
    pub work_hours_per_day: f64,
    /// Hours of field work a capable adult gives at a peak, on a day the ground can be worked:
    /// what makes up the days the weather takes from a sowing window (ADR-0012 §5).
    pub peak_work_hours_per_day: f64,
    /// Side of a new field, metres.
    pub field_m: f64,
    /// Longest walk to a field, minutes.
    pub max_walk_minutes: f64,
    /// Sites sampled when marking out a new field.
    pub site_candidates: u32,
    /// Minutes to load a load of sheaves at the field and set it down at home, besides the walk
    /// there and back (content API 243; a design prior): what carrying costs beside the home.
    pub carry_load_min: f64,
}

impl FarmParams {
    /// The crops these people grow, by index in the catalog's crops: the grain they live by, then
    /// those they grow beside it.
    pub fn grown(&self) -> impl Iterator<Item = usize> + '_ {
        std::iter::once(self.crop).chain(self.second.iter().map(|s| s.crop))
    }

    /// Hectares of a new field.
    pub fn field_ha(&self) -> f64 {
        self.field_m * self.field_m / 10_000.0
    }
}

/// Siler mortality hazard per year at age `x` years: `A·e^(−Bx) + C + D·e^(Ex)`
/// (research 05-01 §1.2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Siler {
    /// Infant hazard scale.
    pub a: f64,
    /// Infant hazard decay.
    pub b: f64,
    /// Constant adult hazard.
    pub c: f64,
    /// Senescent hazard scale.
    pub d: f64,
    /// Senescent hazard growth.
    pub e: f64,
}

impl Siler {
    /// Hazard per year at `age` years.
    pub fn hazard(&self, age: f64) -> f64 {
        self.a * (-self.b * age).exp() + self.c + self.d * (self.e * age).exp()
    }

    /// Probability of surviving from birth to `age` years.
    pub fn survival(&self, age: f64) -> f64 {
        // ∫ h = A/B (1 − e^(−Bx)) + C x + D/E (e^(Ex) − 1)
        let cum = self.a / self.b * (1.0 - (-self.b * age).exp())
            + self.c * age
            + self.d / self.e * ((self.e * age).exp() - 1.0);
        (-cum).exp()
    }
}

/// Mortality: an all-cause baseline by age, what hunger adds to it, and childbirth (research
/// 05-01 §1.2–1.3, 05-02 §1.6 and §2.7). Hunger modifies the hazard; it is not a second copy of
/// it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MortalityParams {
    /// The baseline hazard by age.
    pub siler: Siler,
    /// How many times as likely to die a person is who has drawn half their body's reserve; the
    /// ratio is `ratio^(4·d²)` for a share `d` drawn, up to `hunger_ratio_max`.
    pub hunger_ratio_at_half: f64,
    /// The most hunger multiplies the baseline hazard by.
    pub hunger_ratio_max: f64,
    /// Hazard per day of a body that has drawn all its reserve.
    pub exhaustion_per_day: f64,
    /// How steeply that hazard rises toward the end of the reserve: `exhaustion_per_day · d^power`.
    pub exhaustion_power: f64,
    /// Mothers' deaths per live birth, with nobody attending who knows a technique of birth
    /// care.
    pub maternal_death_per_birth: f64,
    /// How those deaths divide among the complications, and the harm of an attendant fresh from
    /// the fevered (M10c slice EA).
    pub birth: BirthParams,
}

/// The complications that kill a mother in childbirth (M10c slice EA; ADR-0035 §3; research
/// 05-05 §1.5: maternal deaths split by cause, each answered by different care).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Complication {
    Bleeding = 0,
    Infection = 1,
    Obstructed = 2,
}

/// Number of complications.
pub const COMPLICATIONS: usize = 3;

impl Complication {
    /// Every complication, in order.
    pub const ALL: [Complication; COMPLICATIONS] = [
        Complication::Bleeding,
        Complication::Infection,
        Complication::Obstructed,
    ];

    /// Its key, as content and the chronicle name it.
    pub fn key(self) -> &'static str {
        match self {
            Complication::Bleeding => "bleeding",
            Complication::Infection => "infection",
            Complication::Obstructed => "obstructed",
        }
    }

    /// In words: "bleeding", "fever after the birth", "a labour that would not end".
    pub fn words(self) -> &'static str {
        match self {
            Complication::Bleeding => "bleeding",
            Complication::Infection => "fever after the birth",
            Complication::Obstructed => "a labour that would not end",
        }
    }
}

/// How mothers' deaths in childbirth divide among the complications, shares summing to one, and
/// how many times as likely an attendant who tended someone ill within `fever_harm_days` and
/// knows nothing against infection makes fever after the birth (M10c slice EA; research 05-05
/// §1.6: care can harm through its own routes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BirthParams {
    pub shares: [f64; COMPLICATIONS],
    pub fever_harm: f64,
    pub fever_harm_days: i64,
}

impl MortalityParams {
    /// Whether a mother dies in childbirth by draw `u` (uniform in [0, 1)), and of what: with
    /// nobody attending (`care` `None`), below the maternal rate, as ever; attended by someone
    /// whose techniques prevent the share `e` of each complication's deaths, and `harmed` if
    /// they come fresh from the fevered without a technique against infection, below what is
    /// left of each complication's part of the rate, fever's multiplied by the harm, never more
    /// than certain (M10c slice EA). The complication is the part the draw falls in.
    pub fn childbirth(
        &self,
        u: f64,
        care: Option<([f64; COMPLICATIONS], bool)>,
    ) -> Option<Complication> {
        let p = self.maternal_death_per_birth;
        let (e, harmed) = care.unwrap_or(([0.0; COMPLICATIONS], false));
        let mut below = 0.0;
        for c in Complication::ALL {
            let i = c as usize;
            let mut width = p * self.birth.shares[i] * (1.0 - e[i].clamp(0.0, 1.0));
            if harmed && c == Complication::Infection {
                width *= self.birth.fever_harm.max(1.0);
            }
            below = (below + width).min(1.0);
            if u < below {
                // With nobody attending, death is the authored rate exactly, as it always was.
                return (care.is_some() || u < p).then_some(c);
            }
        }
        (care.is_none() && u < p).then_some(Complication::Obstructed)
    }
}

impl MortalityParams {
    /// Hazards per year at `age` for a body that has drawn the share `depleted` (0–1) of its
    /// reserve: the baseline, and what hunger adds to it.
    pub fn hazards(&self, age: f64, depleted: f64) -> (f64, f64) {
        let base = self.siler.hazard(age.max(0.0));
        let d = depleted.clamp(0.0, 1.0);
        let ratio = self
            .hunger_ratio_at_half
            .max(1.0)
            .powf(4.0 * d * d)
            .min(self.hunger_ratio_max.max(1.0));
        let exhaustion =
            self.exhaustion_per_day * DAYS_PER_YEAR as f64 * d.powf(self.exhaustion_power);
        (base, base * (ratio - 1.0) + exhaustion)
    }
}

/// Conception, pregnancy and the months after a birth (research 05-01 §1.4–1.5 and §2.2, 04-08
/// §1.5 and §2.3): a state machine whose output, not its input, is a fertility schedule.
#[derive(Clone, Debug, PartialEq)]
pub struct FertilityParams {
    /// Chance a fecund woman living with her partner conceives in a month, at her most fecund
    /// ages.
    pub conception_per_month: f64,
    /// Fecundability relative to that, from each age (years) until the next: `(age, factor)`,
    /// ascending; nothing below the first age.
    pub age_factor: Vec<(f64, f64)>,
    /// Standard deviation of the logarithm of each woman's lasting fecundability factor (mean 1).
    pub fecundity_sd: f64,
    /// Fecundability halves for each this share of the body's reserve drawn.
    pub hunger_halving: f64,
    /// Days from conception to a birth at term: mean and standard deviation.
    pub pregnancy_days: f64,
    /// Standard deviation of `pregnancy_days`.
    pub pregnancy_sd_days: f64,
    /// Chance a pregnancy is lost, from each age of the mother at conception until the next.
    pub loss_by_age: Vec<(f64, f64)>,
    /// Days after conception a loss comes: from, to.
    pub loss_days: [f64; 2],
    /// Months after a live birth before the mother can conceive: mean.
    pub recovery_months: f64,
    /// Standard deviation of `recovery_months`.
    pub recovery_sd_months: f64,
    /// Fewest months of `recovery_months`.
    pub recovery_min_months: f64,
    /// Months after a loss before she can conceive.
    pub loss_recovery_months: f64,
    /// Months after a nursing child dies before its mother can conceive.
    pub weaned_recovery_months: f64,
    /// Boys born per 100 girls.
    pub boys_per_100_girls: f64,
    /// Extra energy a pregnancy costs its mother in each trimester, kcal a day.
    pub pregnancy_kcal_day: [f64; 3],
    /// What minds a couple to wait before another child (slice B13a).
    pub plans: BirthPlans,
}

/// How far a couple who know how to put off a child are minded to (slice B13a; content API 252): by
/// their living children, and then by a part of its own for each of what they weigh. Nothing here is
/// a number of children anyone wants or may have: each more minds them more, and none ends it. All
/// nought, the default, is a couple who never wait.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BirthPlans {
    /// Living children at which their minding is half of what it could come to with many.
    pub children_half: f64,
    /// The part of it that is theirs whatever their food and her age.
    pub w_always: f64,
    /// The part that grows as their food falls short of lasting until the next harvest.
    pub w_food: f64,
    /// The part that grows with her age, from none at `age_from` to the whole of it at `age_until`.
    pub w_age: f64,
    /// Her age, years, from which it counts.
    pub age_from: f64,
    /// Her age, years, at which it counts whole.
    pub age_until: f64,
}

/// Where a new couple lives (research 06-01 §1.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Residence {
    /// A household of their own.
    NewHousehold,
    /// The man's household.
    HisHousehold,
    /// The woman's household.
    HerHousehold,
}

impl Residence {
    /// Every residence rule, in a fixed order.
    pub const ALL: [Residence; 3] = [
        Residence::NewHousehold,
        Residence::HisHousehold,
        Residence::HerHousehold,
    ];

    /// The authored name of a residence rule.
    pub fn name(self) -> &'static str {
        match self {
            Residence::NewHousehold => "new_household",
            Residence::HisHousehold => "his_household",
            Residence::HerHousehold => "her_household",
        }
    }

    /// The residence rule with an authored name.
    pub fn from_name(name: &str) -> Option<Residence> {
        Residence::ALL.into_iter().find(|r| r.name() == name)
    }
}

/// Couples and households (research 04-08 §1.1, §1.4 and §2.1; 06-01 §1.3–1.4 and §2.4).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FamilyParams {
    /// Ages from which women and men look for a partner: `[female, male]`.
    pub seek_min_age: [f64; 2],
    /// Ages after which they no longer look: `[female, male]`.
    pub seek_max_age: [f64; 2],
    /// Chance an unpartnered woman or man of those ages looks in a month: `[female, male]`.
    pub seek_per_month: [f64; 2],
    /// How much older than the woman the man of a couple may be, years: from (negative: younger)
    /// and to.
    pub age_gap_years: [f64; 2],
    /// The gap people look for, years (the man older).
    pub preferred_gap_years: f64,
    /// Points a candidate loses per year away from that gap.
    pub w_gap_per_year: f64,
    /// No couple shares an ancestor within this many generations, or has one partner descend from
    /// the other within them (2: parents, siblings, half-siblings, first cousins, aunts and
    /// uncles).
    pub kin_exclusion_generations: u32,
    /// Where a new couple lives.
    pub residence: Residence,
    /// Age from which someone can keep a household without an older member.
    pub independent_age: f64,
    /// How much of the mean of its parents' personality a child inherits (the regression of
    /// offspring on mid-parent).
    pub trait_heritability: f64,
}

impl FamilyParams {
    /// Index of a sex in the `[female, male]` pairs.
    pub fn of(sex: crate::needs::Sex) -> usize {
        match sex {
            crate::needs::Sex::Female => 0,
            crate::needs::Sex::Male => 1,
        }
    }

    /// Whether someone of `sex` and `age` looks for a partner (and can be one).
    pub fn seeks_at(&self, sex: crate::needs::Sex, age: f64) -> bool {
        let i = Self::of(sex);
        age >= self.seek_min_age[i] && age < self.seek_max_age[i]
    }
}

/// The value of a step table at `x`: the factor of the last age at or below it, 0 below the
/// first.
pub fn step_at(table: &[(f64, f64)], x: f64) -> f64 {
    table
        .iter()
        .take_while(|(age, _)| *age <= x)
        .last()
        .map_or(0.0, |(_, v)| *v)
}

/// Names (research 06-07): given names by sex, and parts for place names.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NameParams {
    /// Given names for males.
    pub male: Vec<String>,
    /// Given names for females.
    pub female: Vec<String>,
    /// First parts of place names.
    pub place_first: Vec<String>,
    /// Second parts of place names.
    pub place_second: Vec<String>,
}

/// How households trade (slice I, ADR-0006 §4).
#[derive(Clone, Debug, PartialEq)]
pub struct MarketParams {
    /// Days between a household's reviews of what it offers and on what terms.
    pub review_days: u32,
    /// What a seller asks over its own cost, a share of it.
    pub margin: f64,
    /// The largest change of an ask in one review, a share of it.
    pub max_change: f64,
    /// How strongly a seller's ask for food answers what it holds beyond its needs: its anchor
    /// is its cost and margin times `exp(-this × s)`, `s` the years of its own need it can spare,
    /// at most one (research 08-04 §1.2: a cost anchor with modest inventory feedback).
    pub stock_response: f64,
    /// Half-life of what a market remembers of sales, payments and demand, days.
    pub memory_days: f64,
    /// The share of the payments' worth one good must settle for it to be the settlement's
    /// money.
    pub money_share: f64,
    /// Trades a market must remember before one good can be its money.
    pub money_min_trades: f64,
    /// A seller accepts a good in payment when it wants at least this much more of it (1 when
    /// it is short of it), or when the good is its settlement's money.
    pub accept_want: f64,
    /// Trades a market keeps in its list of the latest.
    pub recent_trades: usize,
    /// A holder's desired balance of a weighed money (metal, coin), days of its spending in it:
    /// what it holds beyond is worth less to it (M7d slice CD, ADR-0027 §5; research 08-06
    /// §2.3: 7-30 days).
    pub money_days: f64,
    /// What striking the metal brought to a mint is worth to its minter as the duty of their
    /// office, decision points (M7d slice CE2b), as carrying an agreement's payment is.
    pub strike_points: f64,
    /// What a keeper takes each 30 days of what it keeps for another, a share of it (M10d slice
    /// EG, second part; a design prior: the research gives no custody fee).
    pub custody_fee_share: f64,
    /// What a keeper keeps behind its notes, at least, of what the pieces out pay, when it lends
    /// in them (M10d slice EI; ADR-0035 §10: a content prior, 08-07 §2.3's prudence 10-40 %).
    pub note_coverage: f64,
}

/// Household workshops (slice J, ADR-0006 §5).
#[derive(Clone, Debug, PartialEq)]
pub struct FirmParams {
    /// Days without a sale after which a workshop's owners give it up.
    pub idle_close_days: f64,
    /// Entries a firm's books keep in full (its monthly statements are kept for its life).
    pub book_entries: usize,
    /// The share of what an hour's work adds that a workshop first offers for it.
    pub wage_share: f64,
    /// Days between reviews of a workshop's wage.
    pub wage_review_days: u32,
    /// The largest change of a wage in one review, a share of it.
    pub wage_max_change: f64,
    /// Most hours of work a workshop hires between two of its reviews.
    pub max_hire_hours: f64,
    /// Hours of a works' shift from its bell, by daylight (M10a slice DT; ADR-0033 §8): a
    /// workshop whose machines need a crew rings a bell at sunrise and hires for the shift.
    pub shift_h: f64,
    /// How many distinct farm employers a household seeking field work weighs at a decision, its
    /// attention budget (content API 238; bounded hiring, the owner's decisions of 2026-11-26): a
    /// provisional design setting, not a limit on whom it can know. At most twice as many offers
    /// are worked out, retries included.
    pub hire_search: u32,
    /// Of those, the most that go to its contacts (kin and ties); the rest, and any they leave,
    /// go to the employers within reach it has not weighed (a provisional design setting).
    pub hire_contacts: u32,
}

/// What households build (ADR-0009 §1, §7).
#[derive(Clone, Debug, PartialEq)]
pub struct BuildParams {
    /// The programs households may build, by index in the catalog's buildings, in the profile's
    /// order: homes, stores and workshops. A household builds one someone in it knows how to.
    pub programs: Vec<usize>,
    /// Days over which a household reckons what a storehouse would save of the goods it holds:
    /// what they would lose in the open over these days less what they would lose in it.
    pub store_horizon_days: f64,
    /// People who can work at a craft at once in a household's home, beside living there: a firm
    /// that has more working for it at once builds a workshop.
    pub home_work_places: u32,
    /// Years over which a household reckons what a plot for a home would cost it in walking
    /// (M8c slice CS, ADR-0030 §1): its members' walks a year from there to where they go, times
    /// these, beside the levelling it would take once.
    pub site_years: f64,
    /// How unevenly the parts of a building are made, by a novice and by a master builder: a
    /// group's quality is one less this times the size of a normal draw (ADR-0009 §6).
    pub quality_spread: [f64; 2],
    /// How builders answer the failures their settlement has seen (ADR-0009 §6).
    pub caution: crate::caution::CautionParams,
    /// How households level a plot on sloping ground (ADR-0010 §2).
    pub levelling: Levelling,
}

/// How households level the plot of a building on sloping ground (ADR-0010 §2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Levelling {
    /// Ground that drops more than this across a plot, metres, is levelled before building.
    pub from_m: f64,
    /// Ground that drops more than this across a plot, metres, is not built on.
    pub most_m: f64,
    /// Hours of a capable adult to cut a cubic metre of earth and place it where it is wanted.
    pub h_per_m3: f64,
    /// A platform's sides' run, metres across for each metre up or down.
    pub side_run: f64,
}

/// How people dig at a deposit (M3b slice Q, ADR-0010 §2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Digging {
    /// Hours of a capable adult to dig a cubic metre of earth as it lay in the ground and lift it
    /// out.
    pub h_per_m3: f64,
    /// The side of a pit, and of the spoil heap beside it, metres.
    pub pit_side_m: f64,
    /// A person's sustained power lifting water out of a pit by hand, watts (M10a slice DS;
    /// research 07-06 §1.3: 50-100 W, 75 W the FAO example).
    pub bail_w: f64,
    /// The share of that power that lifts water, bucket and rope (07-06 §2.2's 50 %).
    pub bail_efficiency: f64,
    /// The distance from a pit at which the water it takes in no longer draws down the water
    /// table, metres (03-02 §1.4's radius of influence, as a well's).
    pub influence_m: f64,
}

/// A taste in building, or the traits of a building (M3b slice R): the roof pitch, the height to
/// the eaves and the roof's overhang beyond the walls a household would build to, and from frame
/// version 3 its front's four (M8d slice DD; ADR-0031 §7): the share of its walls left open, its
/// ornament, its walls' finish and its symmetry. Each is held to what a program allows when it
/// builds.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Taste {
    /// Roof pitch, hundredths of a degree.
    pub pitch_centideg: f32,
    /// Height of the walls to the eaves, centimetres.
    pub eave_cm: f32,
    /// How far the roof reaches beyond the walls, centimetres.
    pub overhang_cm: f32,
    /// The share of each storey's walls left open, thousandths.
    pub openings_permille: f32,
    /// Ornament, tenths of an hour of craft a square metre of front.
    pub ornament_dh: f32,
    /// The walls' finish: 0 bare, 1 daubed, 2 lime-washed.
    pub finish: f32,
    /// Symmetry: 0 none, 1 a front set out about its middle.
    pub symmetry: f32,
}

impl Taste {
    /// How many traits it has.
    pub const TRAITS: usize = 7;
    /// How many of them are the roof's and walls' height, which every program has (the rest are
    /// version 3's front).
    pub const ROOF_TRAITS: usize = 3;

    /// Its traits in order: pitch, eaves, overhang, openings, ornament, finish, symmetry.
    pub fn traits(&self) -> [f32; Taste::TRAITS] {
        [
            self.pitch_centideg,
            self.eave_cm,
            self.overhang_cm,
            self.openings_permille,
            self.ornament_dh,
            self.finish,
            self.symmetry,
        ]
    }

    /// The taste with traits `t` in that order.
    pub fn from_traits(t: [f32; Taste::TRAITS]) -> Taste {
        Taste {
            pitch_centideg: t[0],
            eave_cm: t[1],
            overhang_cm: t[2],
            openings_permille: t[3],
            ornament_dh: t[4],
            finish: t[5],
            symmetry: t[6],
        }
    }
}

/// How households' taste in building moves (M3b slice R; research 11-02 §1.1, §2.2): toward the
/// buildings their settlement admires, a little at a time, with now and then something new.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StyleParams {
    /// How far a household's taste moves toward a new building of its settlement's that it
    /// admires most, as a share of the way (11-02 §2.2: 0.02-0.20 a meaningful encounter).
    pub alpha: f64,
    /// How many times more the most admired new building of a settlement's weighs than the least
    /// admired (11-02 §2.2: 1-3 times a neutral exemplar).
    pub prestige_most: f64,
    /// The chance a building has one trait new to its builders, drawn within what its program
    /// allows (11-02 §2.2: 0.1-3 % a commission).
    pub innovation: f64,
    /// The way of building a founding band's is drawn around: the content's.
    pub tradition_mean: Taste,
    /// How far a founding band's shared way of building lies from the content's, each trait's
    /// standard deviation in its units.
    pub tradition_spread: Taste,
    /// How far each founding household's taste lies from its band's, likewise.
    pub personal_spread: Taste,
    /// Buildings of other settlements a person keeps in mind until their household's next
    /// review, newest first (M5b slice AR; research 11-02 §5.5: 5-20 salient exemplars).
    pub seen_most: usize,
    /// How far a person at another settlement's hearth or a seller's door there sees its new
    /// buildings, metres (a design prior).
    pub sight_m: f64,
}

/// Everything authored about people.
#[derive(Clone, Debug, PartialEq)]
pub struct PeopleParams {
    /// Walking (research 01-08).
    pub nav: NavParams,
    /// Walking speed multiplier by age: `(age years, factor)`, ascending.
    pub walk_speed_by_age: Vec<(f64, f64)>,
    /// Work efficiency by age: `(age years, factor)`, ascending.
    pub capacity_by_age: Vec<(f64, f64)>,
    /// Latitude, degrees north, for day length.
    pub latitude_deg: f64,
    /// Energy and body.
    pub energy: EnergyParams,
    /// Sleep.
    pub sleep: SleepParams,
    /// Company.
    pub social: SocialParams,
    /// Household stores.
    pub household: HouseholdParams,
    /// Choice.
    pub decision: DecisionParams,
    /// Founding bands.
    pub band: BandParams,
    /// Farming.
    pub farm: FarmParams,
    /// Building.
    pub build: BuildParams,
    /// Mortality.
    pub mortality: MortalityParams,
    /// Conception, pregnancy and birth.
    pub fertility: FertilityParams,
    /// Couples and households.
    pub family: FamilyParams,
    /// Trade.
    pub market: MarketParams,
    /// Workshops.
    pub firm: FirmParams,
    /// What founders know and how people learn.
    pub knowledge: KnowledgeParams,
    /// How people dig at a deposit (M3b slice Q).
    pub digging: Digging,
    /// Taste in building and how it moves (M3b slice R).
    pub style: StyleParams,
    /// The midden and carrying it to the fields (M3c slice V).
    pub midden: MiddenParams,
    /// Ties between people (M4a slice Y, ADR-0014).
    pub ties: crate::ties::TieParams,
    /// Standing and notables (M4a slice Y, ADR-0014 §3-4).
    pub standing: crate::standing::StandingParams,
    /// The polity: its gathering, forecasts and compliance (M4a slice Z, ADR-0013).
    pub polity: crate::polity::PolityParams,
    /// Taking, what is seen of it and what is owed for it (M4b slice AA, ADR-0015).
    pub crime: crate::crime::CrimeParams,
    /// How word travels and grievances are held (M4c slice AE, ADR-0016).
    pub word: crate::word::WordParams,
    /// How opinion moves (M4c slice AG, ADR-0016 §4).
    pub opinion: crate::opinion::OpinionParams,
    /// How factions are founded, joined and kept (M4c slice AH, ADR-0017 §2).
    pub faction: crate::faction::FactionParams,
    /// How households come to know other places (M5a slice AM, ADR-0018 §4).
    pub places: crate::places::PlacesParams,
    /// What moving to another settlement is worth to a household (M5a slice AN, ADR-0018 §5).
    pub moving: crate::places::MovingParams,
    /// Where a household that gives up goes (the giving-up brief, slice 1; content API 239).
    pub giving_up: crate::giving_up::GivingUpParams,
    /// What founding a settlement of its own is worth to a household, and what a coalition must
    /// hold to go (M5a slice AO).
    pub founding: crate::places::FoundingParams,
    /// How price reports of other settlements' markets are held and passed on (M5b slice AP,
    /// ADR-0019 §1).
    pub reports: crate::reports::ReportParams,
    /// How views of other polities are held (M5c slice AT, ADR-0020 §3).
    pub relations: crate::views::RelationsParams,
    /// How people tally a source of water (M6a slice BA, ADR-0021 §6).
    pub suspicion: crate::suspicion::SuspicionParams,
    /// How buildings burn and fire passes between them (M6b slice BC, ADR-0022 §4).
    pub fire: crate::fire::FireParams,
    /// How people lay out and build flood banks, and remember what floods cost them (M6b slice
    /// BG, ADR-0022 §11).
    pub levees: crate::levees::LeveeParams,
    /// How a household lays out and digs an irrigation ditch to its field (M6b slice BG).
    pub ditches: crate::irrigation::DitchPlanParams,
    /// How people weigh a rule for building (M6b slice BH).
    pub rules: crate::rules::RuleParams,
    /// Who calls a band, who joins it and how encounters run (M6c slice BJ).
    pub bands: crate::war::BandParams,
    /// How seated bodies' elections run (M7a slice BO; content API 106).
    pub elections: crate::seats::ElectionParams,
    /// How people lay out and weigh an enclosure (M6c slice BK; content API 100).
    pub enclosures: crate::enclose::EnclosureParams,
    /// How households borrow and lend food (M7d slice CA, ADR-0027 §2; content API 119).
    pub credit: crate::credit::CreditParams,
    /// How households let spare floor and seek a room (ADR-0040; content API 212).
    pub letting: crate::letting::LettingParams,
    /// How long people take to climb to the storeys they live on (ADR-0042 §1; content API 214).
    pub climbing: crate::climb::ClimbParams,
    /// Names.
    pub names: NameParams,
}

/// A household's midden, the heap of ash, food waste, sweepings and dung beside its home, and
/// carrying it to the fields (M3c slice V; the people profile's `[midden]`, content API 29).
#[derive(Clone, Debug, PartialEq)]
pub struct MiddenParams {
    /// Kilograms a member adds to the heap a day.
    pub kg_per_person_day: f64,
    /// Kilograms of nitrogen a member's share of the heap holds a year.
    pub n_kg_per_person_year: f64,
    /// Days the heap takes to lose half of itself, and of its nitrogen, to the air and the rain.
    pub half_life_days: f64,
    /// Kilograms carried to a field in one load.
    pub load_kg: f64,
    /// Hours a capable adult takes to dig a tonne out of the heap and spread it, besides carrying
    /// it.
    pub spread_h_per_t: f64,
    /// Kilograms of a heap or a tip a capable adult sorts through in an hour by hand, taking out
    /// what it wants (ADR-0044 §2): picking a good yields this times the good's share of what
    /// lies there.
    pub sort_kg_h: f64,
}

impl MiddenParams {
    /// Kilograms of nitrogen in a kilogram of the heap.
    pub fn n_per_kg(&self) -> f64 {
        let kg_year = self.kg_per_person_day * 365.0;
        if kg_year > 0.0 {
            self.n_kg_per_person_year / kg_year
        } else {
            0.0
        }
    }

    /// Hours of a capable adult's work to dig out, carry and spread a kilogram on a field
    /// `walk_min` minutes' walk from home, a load at a time there and back.
    pub fn h_per_kg(&self, walk_min: f64) -> f64 {
        let trips = 1000.0 / self.load_kg.max(1.0);
        (self.spread_h_per_t.max(0.0) + trips * 2.0 * walk_min.max(0.0) / 60.0) / 1000.0
    }

    /// The heap of `members` people `days` after it held `kg`: what they add, less what it loses
    /// at its half-life (exact for a steady household).
    pub fn after(&self, kg: f64, members: usize, days: f64) -> f64 {
        let (kg, days) = (kg.max(0.0), days.max(0.0));
        let added = members as f64 * self.kg_per_person_day.max(0.0);
        if self.half_life_days <= 0.0 {
            return kg + added * days;
        }
        let rate = std::f64::consts::LN_2 / self.half_life_days;
        let keep = (-rate * days).exp();
        kg * keep + added / rate * (1.0 - keep)
    }
}

/// What turns people to trying and how often (slice B06; `docs/briefs/breadth-first.md` §3).
/// Tuning values: no research says what share of a trouble moves anyone to look for a way out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TryingParams {
    /// The least share of a household's life a trouble must take for anyone to try at it: one
    /// nobody has gets no attention.
    pub least_share: f64,
    /// The same for the hours one kind of work takes, as a share of all the household's work.
    /// Work is what people do anyway, and a chore of an hour a day is felt long before it is a
    /// twentieth of all they do.
    pub least_work_share: f64,
    /// The share at which a trouble is as pressing as any can be.
    pub hard_share: f64,
    /// Least days between one person's sessions at a trouble as pressing as any; `try_gap_days` at
    /// one just felt, and between by its share.
    pub hard_gap_days: f64,
    /// Utility points of a session at a trouble just felt; `w_try` at one as pressing as any.
    pub w_least: f64,
    /// What going without a good it needs all season is, as a share of a household's life.
    pub lack_share: f64,
    /// The share of sessions given to nothing but curiosity: to anything that might be found at the
    /// work the household did last season, each as likely.
    pub curious_share: f64,
    /// The share of the rest aimed at what cannot be found yet, for want of something known or had:
    /// nothing comes of them.
    pub blind_share: f64,
}

impl Default for TryingParams {
    fn default() -> TryingParams {
        TryingParams {
            least_share: 0.05,
            least_work_share: 0.02,
            hard_share: 0.5,
            hard_gap_days: 2.0,
            w_least: 1.4,
            lack_share: 0.3,
            curious_share: 0.25,
            blind_share: 0.2,
        }
    }
}

/// What founders know and how people learn from one another (ADR-0008).
#[derive(Clone, Debug, PartialEq)]
pub struct KnowledgeParams {
    /// The share of founders old enough for the work who know each technique:
    /// `(technique index, share 0-1)`. A band always brings at least one knower of a technique
    /// with a share above zero.
    pub founders: Vec<(usize, f64)>,
    /// Learners one person teaches at once (research 07-02 §2.3: 1-3).
    pub max_learners: u32,
    /// Utility points for working beside someone to learn what they know.
    pub w_learn: f64,
    /// The share of a session of routine work that counts as experiment toward the techniques
    /// its practice can find (research 07-01 §2.3: 1 %, tested 0-5 %).
    pub experiment_share: f64,
    /// How many times its hours a session spent trying counts for someone already aware of the
    /// technique: reconstruction is easier than invention (research 07-02 §1.7).
    pub aware_try_factor: f64,
    /// Utility points for a session of trying at a trouble as pressing as any
    /// ([`TryingParams::hard_share`]).
    pub w_try: f64,
    /// Least days between one person's sessions of trying at a trouble just felt: what keeps
    /// trying to a small share of their time (research 07-01 §2.3; 07-11 §2.2).
    pub try_gap_days: f64,
    /// What turns people to trying, and how much oftener the harder it presses.
    pub trying: TryingParams,
    /// How far, metres, someone at another settlement's hearth or a seller's door there sees its
    /// people at work well enough to know of a technique the work needs (M5b slice AR; 0: never).
    pub watch_m: f64,
    /// Hours of writing that make a record of a technique (M10c slice EC; content API 182;
    /// research 07-09 §2.2: 20-90 worker-minutes a complex document, a technique many).
    pub record_h: f64,
    /// The skill levels a world's start gives (brief `start-technology.md`; 2026-12-17):
    /// `(skill index, [from, to])`, a level drawn for each grown founder who brings a technique
    /// of that skill. Empty unless the world was created with a start that names one.
    pub start_skills: Vec<(usize, [f64; 2])>,
    /// How many times over every hour of trying counts toward a find (slice B06): divides every
    /// technique's `e50_h`, in one place, so that the hours authored stay as research gives them.
    pub find_scale: f64,
}

/// [`interpolate`] in a table of `len` rows read through `row`, nothing gathered: the same
/// arithmetic on the same rows.
pub fn interpolate_rows(len: usize, row: impl Fn(usize) -> (f64, f64), x: f64) -> f64 {
    match len {
        0 => 0.0,
        1 => row(0).1,
        _ => {
            let first = row(0);
            if x <= first.0 {
                return first.1;
            }
            for i in 0..len - 1 {
                let ((x0, y0), (x1, y1)) = (row(i), row(i + 1));
                if x <= x1 {
                    let t = if x1 > x0 { (x - x0) / (x1 - x0) } else { 1.0 };
                    return y0 + t * (y1 - y0);
                }
            }
            row(len - 1).1
        }
    }
}

/// Linear interpolation in an ascending `(x, y)` table, clamped at its ends.
pub fn interpolate(table: &[(f64, f64)], x: f64) -> f64 {
    match table {
        [] => 0.0,
        [only] => only.1,
        _ => {
            if x <= table[0].0 {
                return table[0].1;
            }
            for w in table.windows(2) {
                let ((x0, y0), (x1, y1)) = (w[0], w[1]);
                if x <= x1 {
                    let t = if x1 > x0 { (x - x0) / (x1 - x0) } else { 1.0 };
                    return y0 + t * (y1 - y0);
                }
            }
            table[table.len() - 1].1
        }
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn hadza_siler_gives_the_published_life_table() {
        // Research 05-01 §1.2: A .351, B .895, C .011, D 6.70e-6, E .125 gives 1q0 ≈ 216 ‰.
        let s = Siler {
            a: 0.351,
            b: 0.895,
            c: 0.011,
            d: 6.70e-6,
            e: 0.125,
        };
        let q0 = 1.0 - s.survival(1.0);
        assert!((q0 - 0.216).abs() < 0.03, "1q0 = {q0}");
        let q5 = 1.0 - s.survival(5.0);
        assert!((q5 - 0.358).abs() < 0.04, "5q0 = {q5}");
        assert!(s.survival(80.0) < s.survival(40.0));
    }

    #[test]
    fn interpolation_clamps_and_blends() {
        let t = [(0.0, 1.0), (10.0, 3.0)];
        assert_eq!(interpolate(&t, -5.0), 1.0);
        assert_eq!(interpolate(&t, 5.0), 2.0);
        assert_eq!(interpolate(&t, 50.0), 3.0);
        assert_eq!(interpolate(&[], 1.0), 0.0);
    }

    #[test]
    fn practice_closes_eighty_percent_of_the_gap_in_t80_hours() {
        let skill = SkillDef {
            id: "s".into(),
            name: "s".into(),
            t80_h: 100.0,
            speed: vec![(0.0, 0.5), (1.0, 1.5)],
            quality: vec![(0.0, 1.0), (1.0, 1.0)],
            founder_level: [0.0, 0.0],
        };
        assert!((skill.practised(0.0, 100.0) - 0.8).abs() < 1e-9);
        assert!((skill.practised(0.5, 100.0) - 0.9).abs() < 1e-9);
        // Practice in pieces comes to the same.
        let pieces = (0..10).fold(0.0, |s, _| skill.practised(s, 10.0));
        assert!((pieces - 0.8).abs() < 1e-9);
        assert_eq!(skill.practised(1.0, 50.0), 1.0);
        assert_eq!(skill.practised(0.3, 0.0), 0.3);
    }

    #[test]
    fn behaviors_round_trip_by_name() {
        for b in Behavior::ALL {
            assert_eq!(Behavior::from_name(b.name()), Some(b));
        }
        assert_eq!(Behavior::from_name("fly"), None);
    }
}
