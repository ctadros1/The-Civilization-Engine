//! Who owns what in a world (live-scale slice L04): the class of every field of [`Sim`], and the
//! whole ledger, with the land's and the people's. A field left out of its table does not build.
//! What to do then, and what the classes mean, is in [`civ_land::ward`].
//!
//! `cargo test -p civ-sim --lib ward:: -- --nocapture` prints it, with the types it does not look
//! into.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use civ_land::ward::{Owner, Table};
use civ_land::{classed, own};

use crate::Sim;

classed! {
    /// One world and everything the kernel knows about it.
    SIM: Sim = Sim { // A NEW FIELD? Class it below: `name: own!(ReadByAll),` (see civ_land::ward)
        meta: own!(ReadByAll),
        map: own!(ReadByAll),
        stats: own!(ReadByAll),
        scheduler: own!(Person, "mixed: a clock read by all; events are people's or a place's"),
        ids: own!(Count, "the last id handed out"),
        paused: own!(ReadByAll),
        speed: own!(ReadByAll),
        mode: own!(ReadByAll),
        mode_next: own!(ReadByAll),
        resolution_next: own!(ReadByAll),
        reconcile_due: own!(ReadByAll),
        focus_policy: own!(ReadByAll),
        followed: own!(ReadByAll),
        approximations: own!(ReadByAll),
        carry_seconds: own!(ReadByAll),
        stuck: own!(ReadByAll),
        content: own!(ReadByAll),
        content_changed: own!(ReadByAll),
        rules: own!(ReadByAll),
        regime: own!(ReadByAll),
        nav: own!(Derived, "read by all"),
        land: own!(Place, "mixed: classed field by field in its own table"),
        people: own!(Person, "mixed: classed field by field in its own table"),
        founding_problem: own!(ReadByAll),
        founding_names: own!(ReadByAll),
        last_snapshot: own!(ReadByAll),
        generation: own!(ReadByAll),
        dirty: own!(ReadByAll),
        banks_mended: own!(ReadByAll),
    }
}

/// Every table: the world's, the land's and the people's.
pub fn tables() -> Vec<&'static Table> {
    std::iter::once(&SIM)
        .chain(civ_land::ward::tables())
        .chain(civ_agents::population::ward::tables())
        .collect()
}

/// Containers and plain values, by name, which the ledger has nothing to say of: what they hold is
/// listed, and an id, a time or a rectangle is no state of its own.
const PLAIN: [&str; 6] = [
    "FastHasher",
    "GenTable",
    "Handle",
    "PermanentId",
    "RectCm",
    "SimTime",
];

/// The engine's own types that `type_name` mentions, as the compiler writes them, but for the plain
/// ones: `Vec<civ_land::fields::Field>` mentions `civ_land::fields::Field`.
fn engine_types(type_name: &str) -> impl Iterator<Item = &str> {
    type_name
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == ':'))
        .filter(|path| path.starts_with("civ_"))
        .filter(|path| !PLAIN.contains(&path.rsplit("::").next().unwrap_or(path)))
}

/// The types that fields in the ledger hold and that have no table of their own, each with the
/// fields holding it: whose state lies inside them, only the class of those fields says. One step
/// deep: what such a type holds in its turn is not looked into, nor listed.
pub fn not_covered() -> BTreeMap<&'static str, Vec<String>> {
    let tables = tables();
    let covered: BTreeSet<&str> = tables.iter().map(|t| (t.type_name)()).collect();
    let mut out: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for table in tables {
        for entry in table.fields {
            for path in engine_types((entry.type_name)()) {
                if !covered.contains(path) {
                    let holder = format!("{}.{}", short((table.type_name)()), entry.field);
                    out.entry(path).or_default().push(holder);
                }
            }
        }
    }
    out
}

/// A type's name without its path.
fn short(type_name: &str) -> &str {
    type_name.rsplit("::").next().unwrap_or(type_name)
}

/// The ledger in words: every table, how many fields are of each class, and the types not covered.
pub fn ledger() -> String {
    let mut out = String::new();
    let mut classes: BTreeMap<Owner, usize> = BTreeMap::new();
    for table in tables() {
        let _ = writeln!(out, "{}", short((table.type_name)()));
        for entry in table.fields {
            *classes.entry(entry.owner).or_default() += 1;
            let _ = write!(out, "  {:<24} {}", entry.field, entry.owner.words());
            let _ = match entry.note {
                "" => writeln!(out),
                note => writeln!(out, ": {note}"),
            };
        }
    }
    let _ = writeln!(out, "\nFields by class");
    for owner in Owner::ALL {
        let n = classes.get(&owner).copied().unwrap_or(0);
        let _ = writeln!(out, "  {:<24} {n}", owner.words());
    }
    let not = not_covered();
    let _ = writeln!(
        out,
        "\nNot covered: {} types that these fields hold and that have no table, nor what they hold",
        not.len()
    );
    for (path, holders) in not {
        let _ = writeln!(out, "  {path} (in {})", holders.join(", "));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Prints the ledger, and holds that it covers what it says and owns up to what it does not.
    #[test]
    fn the_ledger_covers_the_types_that_hold_most_and_lists_the_rest() {
        println!("{}", ledger());
        let names: Vec<&str> = tables().iter().map(|t| short((t.type_name)())).collect();
        for held_most in [
            "Sim",
            "Land",
            "Settlement",
            "Building",
            "Field",
            "Population",
            "Person",
            "Household",
            "Firm",
            "Market",
            "Polity",
            "Law",
        ] {
            let tables = names.iter().filter(|&&n| n == held_most).count();
            assert_eq!(tables, 1, "{held_most} has a table, and one only");
        }
        let not = not_covered();
        // A book the ledger names by one class and does not look into is listed as such.
        let fires = not
            .get("civ_agents::fire::Fires")
            .expect("fires are not covered");
        assert_eq!(fires, &["Population.fires"]);
        // One inside containers is found, and a type with a table is not listed.
        assert!(not.contains_key("civ_agents::places::Coalition"));
        for table in tables() {
            assert!(!not.contains_key((table.type_name)()));
        }
    }

    /// The types a field holds are read out of its type's name, containers and plain values left
    /// aside.
    #[test]
    fn a_fields_own_types_are_read_from_its_types_name() {
        let found: Vec<&str> = engine_types(
            "alloc::collections::btree::map::BTreeMap<civ_core::ids::PermanentId, \
             alloc::vec::Vec<(civ_agents::uses::Place, civ_agents::polity::Tip)>>",
        )
        .collect();
        assert_eq!(
            found,
            ["civ_agents::uses::Place", "civ_agents::polity::Tip"]
        );
    }
}
