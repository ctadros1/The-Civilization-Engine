//! Who owns what (live-scale slice L04): a ledger that gives every field of the types holding
//! most of a world a class, checked by the compiler.
//!
//! # A new field did not build and sent you here
//!
//! Give it one line in the table of its type, `name: own!(Class, "why, if it is not plain")`:
//!
//! ```text
//! last_visit: own!(Household),
//! ```
//!
//! The class says whose state it is, so that a place's people can one day be lived apart from
//! another's ([`Owner`] lists them). If none fits, or the honest answer is "everybody's, and
//! anybody writes it", change the field rather than the ledger: new state belongs to a person, a
//! household or a settlement, and what one settlement does to another is a message
//! (`docs/briefs/live-scale.md` §8). The compiler also offers `..` and `name: _`: the ledger
//! takes neither.
//!
//! # What it is
//!
//! [`classed!`](crate::classed) makes each table and a pattern naming every field of the type from
//! the same lines, with no `..`, so the two cannot part. This crate classes the land's types
//! ([`tables`]), `civ_agents::population::ward` the people's, and `civ_sim::ward` the world's;
//! there a test prints the whole ledger and the types it does not look into:
//!
//! ```text
//! cargo test -p civ-sim --lib ward:: -- --nocapture
//! ```
//!
//! Nothing in a running world reads it.

use crate::{Building, Field, Land, Settlement};

/// Whose state a field is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Owner {
    /// A place's: a settlement, its polity, or a piece of ground or water and what stands there.
    Place,
    /// A household's, and its workshop's: it goes where the household goes.
    Household,
    /// A person's: it goes where they go.
    Person,
    /// The same for everyone while a day is lived: settings, content, the weather. Changed between
    /// days, or by the observer.
    ReadByAll,
    /// Between places: on its way from one to another, or a thing two of them hold together. Taken
    /// up at a boundary, never written into another place's state while its day is lived.
    Message,
    /// A running number that is only added to and that no decision reads: a tally, the last number
    /// handed out, or the mark by which something derived is known to be stale. Places lived apart
    /// each keep their own, added up (or leased in blocks) after; so a tally that a rule reads is
    /// not a count but its owner's.
    Count,
    /// Worked out from the rest, or held only within one step: nothing is lost by letting it go
    /// once the step ends.
    /// Places lived apart each need their own.
    Derived,
}

impl Owner {
    /// Every class.
    pub const ALL: [Owner; 7] = [
        Owner::Place,
        Owner::Household,
        Owner::Person,
        Owner::ReadByAll,
        Owner::Message,
        Owner::Count,
        Owner::Derived,
    ];

    /// In words.
    pub fn words(self) -> &'static str {
        match self {
            Owner::Place => "a place's",
            Owner::Household => "a household's",
            Owner::Person => "a person's",
            Owner::ReadByAll => "read by all",
            Owner::Message => "a message",
            Owner::Count => "a count",
            Owner::Derived => "derived",
        }
    }
}

/// One field and its class.
#[derive(Clone, Copy, Debug)]
pub struct Entry {
    /// The field.
    pub field: &'static str,
    /// Whose state it is. For a list or a map, whose each of its entries is.
    pub owner: Owner,
    /// Why, or what to mind; empty where the class says enough.
    pub note: &'static str,
    /// Its type, as the compiler names it.
    pub type_name: fn() -> &'static str,
}

/// Every field of one type.
#[derive(Clone, Copy, Debug)]
pub struct Table {
    /// The type, as the compiler names it.
    pub type_name: fn() -> &'static str,
    /// Its fields, each once: the compiler holds that none is missing.
    pub fields: &'static [Entry],
}

/// The type of what `_get` reads, as the compiler names it: for [`classed!`](crate::classed).
#[doc(hidden)]
pub fn type_of<T, F>(_get: impl Fn(&T) -> &F) -> &'static str {
    std::any::type_name::<F>()
}

/// A field's class in a [`classed!`](crate::classed) table: `own!(Class)` or `own!(Class, "why")`,
/// with a class of [`Owner`](crate::ward::Owner). To the compiler's check of the fields it is `_`.
#[macro_export]
macro_rules! own {
    ($($class:tt)*) => {
        _
    };
}

/// Classes every field of a type: `NAME: Type = Type { field: own!(Class, "why"), ... }`. The lines
/// are read twice, as a [`Table`](crate::ward::Table) and as the pattern that must name every
/// field. The pattern keeps the caller's own lines, so that the compiler's error for a field left
/// out names the field and shows the line that says what to do.
#[macro_export]
macro_rules! classed {
    (@table $type:ty, $same:ident {
        $($field:ident: own!($owner:ident $(, $note:literal)?)),* $(,)?
    }) => {
        $crate::ward::Table {
            type_name: || ::std::any::type_name::<$type>(),
            fields: &[$($crate::ward::Entry {
                field: stringify!($field),
                owner: $crate::ward::Owner::$owner,
                note: concat!($($note)?),
                type_name: || $crate::ward::type_of(|all: &$type| &all.$field),
            }),*],
        }
    };
    (@table $($other:tt)*) => {
        ::std::compile_error!(
            "every field needs a class of its own, as `name: own!(Household),` or \
             `name: own!(Place, \"why\"),`: never `..`, `name` or `name: _`. The classes \
             are Place, Household, Person, ReadByAll, Message, Count and Derived: see \
             kernel/crates/civ-land/src/ward.rs"
        )
    };
    (@every_field $type:ty, $pattern:pat) => {
        const _: fn(&$type) = |$pattern| {};
    };
    ($(#[$doc:meta])* $name:ident: $type:ty = $($pattern:tt)*) => {
        $(#[$doc])*
        pub static $name: $crate::ward::Table = $crate::classed!(@table $type, $($pattern)*);
        $crate::classed!(@every_field $type, $($pattern)*);
    };
}

/// The land's tables.
pub fn tables() -> [&'static Table; 4] {
    [&LAND, &SETTLEMENT, &BUILDING, &FIELD]
}

classed! {
    /// All land state. The ground is shared: people of several places may cut one wood, draw from
    /// one river and wear one path.
    LAND: Land = Land { // A NEW FIELD? Class it below: `name: own!(Place),` (see civ_land::ward)
        patches: own!(ReadByAll, "laid out once, when the world is made"),
        stocks: own!(Place, "wild stocks by patch; places may gather in one patch"),
        stock_day: own!(ReadByAll),
        weather: own!(ReadByAll, "one weather for the map"),
        climatology: own!(Derived),
        settlements: own!(Place),
        fields: own!(Household),
        plots: own!(Household),
        buildings: own!(Household, "or its polity's"),
        wear: own!(Place, "ground worn by walkers of any place"),
        deposits: own!(Place, "bodies in the ground; places may dig one body"),
        deposit_rules: own!(ReadByAll, "how many deposit rules have laid down bodies; changed only as a world is made or loaded"),
        earthworks: own!(Place, "ground reshaped; each names the household that began it"),
        banks: own!(Place),
        ditches: own!(Place),
        installations: own!(Household, "or a polity's; each at a reach whose water others use"),
        pit_water: own!(Place),
        engines: own!(Household),
        pit_bailing: own!(Place),
        ditch_flows: own!(Message, "water taken from a reach, passed on to those down the river"),
        ground: own!(Place),
        crossings: own!(Place, "may join two places' ground"),
        enclosures: own!(Place),
        ways: own!(Place, "worn and worked by any place's people"),
        boats: own!(Household),
        carts: own!(Household),
        wagons: own!(Household),
        runs: own!(Message, "mixed: runs are under way; lines and road lines are their keepers'"),
        gas: own!(Place),
        wires: own!(Place, "lines of current; the telegraph's join two places"),
        water: own!(Place, "the heads under the ground and one runoff store for the map"),
        wells: own!(Place, "a household's or its polity's"),
        tips: own!(Place),
        floodplain: own!(Derived),
        rivers: own!(Derived),
        reach_discharges: own!(Derived),
        flood_depths: own!(Derived),
        flood_revision: own!(Count),
        river_forcings: own!(ReadByAll, "the observer's"),
        storm_checks: own!(Household, "by building"),
    }
}

classed! {
    /// A settlement's own record.
    SETTLEMENT: Settlement = Settlement { // A NEW FIELD? Class it below: `name: own!(Place),`
        id: own!(Place),
        name: own!(Place),
        founded: own!(Place),
        hearth_m: own!(Place),
        food_short: own!(Place),
        harvest_kg: own!(Place),
        parent: own!(Place),
        founding: own!(Place),
        abandoned: own!(Place),
    }
}

classed! {
    /// A building: its household's, or its polity's where one raised it.
    BUILDING: Building = Building { // A NEW FIELD? Class it below: `name: own!(Household),`
        id: own!(Household),
        household: own!(Household),
        plot: own!(Household),
        spec: own!(Household),
        stage: own!(Household),
        work_h: own!(Household),
        started: own!(Household),
        stage_since: own!(Household),
        firm: own!(Household),
        skill_h: own!(Household),
        condition: own!(Household),
        state: own!(Household),
        repair: own!(Household),
        style_from: own!(Household, "may name a building of another place"),
        last_flood_depth_cm: own!(Household),
        days_wet: own!(Household),
        demolition: own!(Household),
        polity: own!(Place),
        settlement: own!(Place, "where it stands, whoever owns it"),
    }
}

classed! {
    /// A field: the household's that works it.
    FIELD: Field = Field { // A NEW FIELD? Class it below: `name: own!(Household),`
        id: own!(Household),
        household: own!(Household),
        holder: own!(Household, "or its settlement's, by the world's regime"),
        lease: own!(Household),
        rect: own!(Place, "its ground stays where it is"),
        crop: own!(Household),
        stage: own!(Household),
        stage_since: own!(Household),
        work_h: own!(Household),
        tended_h: own!(Household),
        ground: own!(Place),
        clear_h_per_ha: own!(Place),
        broken: own!(Place),
        sown_day: own!(Household),
        sown_share: own!(Household),
        sheaves_kg: own!(Household),
        home_kg: own!(Household),
        harvests: own!(Place),
        water_mm: own!(Place),
        need_mm: own!(Household, "its crop's"),
        got_mm: own!(Household, "its crop's"),
        soil: own!(Place),
        last_flood_depth_cm: own!(Place),
        submerged_days: own!(Household, "its crop's"),
        reserved: own!(Place, "by a law of its polity"),
        left_by: own!(Household, "one that moved away and comes back to reap"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_table_gives_each_field_its_class_its_note_and_its_type() {
        let of = |field: &str| {
            *LAND
                .fields
                .iter()
                .find(|e| e.field == field)
                .expect("a field of the land")
        };
        assert_eq!(of("weather").owner, Owner::ReadByAll);
        assert_eq!(of("banks").note, "");
        assert!(!of("weather").note.is_empty());
        assert!((of("fields").type_name)().ends_with("Vec<civ_land::fields::Field>"));
        assert_eq!(
            (LAND.type_name)().rsplit("::").next(),
            Some("Land"),
            "a table is of the type it says"
        );
    }
}
