//! Rows of facts for the pages of a person, a household, a workshop and a settlement (wire
//! 1.124; breadth first, slice B04). A page shows any row it is given, so a later slice's new
//! fact is a [`Row`] added here and no wire change. A row's `key` never changes once used; the
//! words are the kernel's. Everything is read from the world as it is and changes nothing.

use civ_agents::effects::{Per, Target, Verb};
use civ_agents::params::{ActivityDef, Behavior, PowerSource, TechniqueDef};
use civ_agents::person::{Household, KnowSource, Person};
use civ_agents::population::{DriveBy, MillWeighed, stores_now};
use civ_core::PermanentId;
use civ_schema::flatbuffers::{FlatBufferBuilder, ForwardsUOffset, Vector, WIPOffset};
use civ_schema::wire;

use super::{QueryError, response};
use crate::{Sim, look};

/// One fact: what it is, its value, the value's unit and why it is so.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Row {
    /// Names the fact for tests and styling: "trying.hours".
    pub key: String,
    /// "Hours put into trying".
    pub label: String,
    /// "34".
    pub value: String,
    /// "h"; empty for a value in words.
    pub unit: String,
    /// How it was reckoned, or why it is so; empty for nothing to add.
    pub why: String,
}

/// A row on the wire.
pub(super) fn fact<'a>(fbb: &mut FlatBufferBuilder<'a>, r: &Row) -> WIPOffset<wire::Fact<'a>> {
    let key = fbb.create_string(&r.key);
    let label = fbb.create_string(&r.label);
    let value = fbb.create_string(&r.value);
    let unit = fbb.create_string(&r.unit);
    let why = fbb.create_string(&r.why);
    wire::Fact::create(
        fbb,
        &wire::FactArgs {
            key: Some(key),
            label: Some(label),
            value: Some(value),
            unit: Some(unit),
            why: Some(why),
        },
    )
}

/// Rows on the wire, in their order.
pub(super) fn facts<'a>(
    fbb: &mut FlatBufferBuilder<'a>,
    rows: &[Row],
) -> WIPOffset<Vector<'a, ForwardsUOffset<wire::Fact<'a>>>> {
    let list: Vec<_> = rows.iter().map(|r| fact(fbb, r)).collect();
    fbb.create_vector(&list)
}

/// How fast things are found out in the world, and who set it so (slice B06).
pub(super) fn pace_row(sim: &Sim) -> Row {
    let pace = sim.finding_pace();
    let kind = civ_agents::influence::InfluenceKind::Pace;
    let set = sim.people.influences.list.iter().find(|i| i.kind == kind);
    let why = match set {
        Some(i) => format!(
            "set by the observer, last {}; it scales the chance that hours of work or trying find \
             something, and nothing else",
            civ_agents::polity::day_words(i.last)
        ),
        None => "times the content's own; it scales the chance that hours of work or trying find \
                 something, and nothing else"
            .to_owned(),
    };
    Row {
        key: "finding.pace".to_owned(),
        label: "Pace of finding".to_owned(),
        value: pace.words(),
        unit: "×".to_owned(),
        why,
    }
}

/// Hours in words: "0", "0.4", "12".
fn hours(h: f64) -> String {
    if h > 0.0 && h < 9.95 {
        format!("{h:.1}")
    } else {
        format!("{h:.0}")
    }
}

/// The hours put into trying, each counted once, and toward what, the most first: those `of`
/// people living, or for `None` everyone's, the dead and those who left among them.
fn trying_row(sim: &Sim, of: Option<&[PermanentId]>) -> Row {
    let mut by: Vec<f64> = vec![0.0; sim.rules.catalog.techniques.len()];
    let mut add = |t: u16, h: f64| {
        if let Some(x) = by.get_mut(usize::from(t)) {
            *x += h;
        }
    };
    let trying = &sim.people.trying;
    let total: f64 = match of {
        Some(people) => {
            for p in people {
                trying.of(*p).for_each(|(t, h)| add(t, h));
            }
            people.iter().map(|p| trying.hours_of(*p)).sum()
        }
        None => {
            trying.all().for_each(|(t, h)| add(t, h));
            trying.hours()
        }
    };
    let mut toward: Vec<(usize, f64)> = by
        .into_iter()
        .enumerate()
        .filter(|(_, h)| *h > 0.0)
        .collect();
    toward.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let most: Vec<String> = toward
        .iter()
        .take(3)
        .map(|&(t, h)| {
            let name = sim.rules.catalog.techniques[t].name.to_lowercase();
            format!("{} h toward {name}", hours(h))
        })
        .collect();
    let since = "counted since this world was opened: sessions of trying, and the share of \
                 everyday work that counts as experiment";
    let shared = if toward.len() > 1 {
        " (an hour of work that could find several counts toward each)"
    } else {
        ""
    };
    Row {
        key: "trying.hours".to_owned(),
        label: "Hours put into trying".to_owned(),
        value: hours(total),
        unit: "h".to_owned(),
        why: if most.is_empty() {
            since.to_owned()
        } else {
            format!("{}{shared}; {since}", most.join(", "))
        },
    }
}

/// The activities by which a person of household `h`, `age` years old, could come upon technique
/// `d`: trying, where it answers a trouble or the household has lately done the work it is tried
/// in, which is what curiosity turns to; and that everyday work itself.
fn ways_to_find<'s>(
    sim: &'s Sim,
    h: &'s Household,
    d: &'s TechniqueDef,
    age: f64,
) -> impl Iterator<Item = &'s ActivityDef> + 's {
    let day = sim.now().day_index();
    let worked = |&a: &usize| h.tallies.hours_at(day, a as u16) > 0.0;
    let tried =
        !d.answers_spoilage.is_empty() || !d.answers.is_empty() || d.tried_in.iter().any(worked);
    sim.rules
        .catalog
        .activities
        .iter()
        .enumerate()
        .filter(move |(a, def)| {
            let way = if def.behavior == Behavior::Try {
                tried
            } else {
                d.tried_in.contains(a)
            };
            way && age >= def.min_age_years && age <= def.max_age_years
        })
        .map(|(_, def)| def)
}

/// Each technique household `h` could find now, with the hours of trying it is expected to take
/// (the hours to an even chance over ln 2, the mean of a chance that does not change by the hour;
/// ADR-0008 §3): somebody of an age to do the work it is found by does not know it, knows a route
/// to it, and has at home and in the ground what it needs, or for trying, knows where to fetch it.
/// What they could find only with someone of another home who shows them a part of it (slice B19)
/// says who.
fn could_find_rows(sim: &Sim, h: &Household) -> Vec<Row> {
    let now = sim.now();
    let (catalog, params) = (&sim.rules.catalog, &sim.rules.people);
    let k = &params.knowledge;
    let ease = sim.people.find_ease(k);
    let stores = stores_now(h, now, params, &catalog.goods);
    let members: Vec<&Person> = h
        .members
        .iter()
        .filter_map(|m| sim.people.person(*m))
        .collect();
    let ground = (&sim.land, &sim.rules.land, &*sim.map);
    // What each could find by trying only in company, and in whose.
    let all: Vec<usize> = (0..catalog.techniques.len()).collect();
    let in_company: Vec<Vec<(usize, PermanentId)>> = members
        .iter()
        .map(|p| {
            sim.people
                .could_try_with((params, catalog, now), ground, p, &all, &stores)
        })
        .collect();
    let mut rows = Vec::new();
    for (t, d) in catalog.techniques.iter().enumerate() {
        if d.e50_h <= 0.0 {
            continue;
        }
        let mut who: Vec<&str> = Vec::new();
        let mut by: Vec<&str> = Vec::new();
        let mut tries = false;
        let mut aware = false;
        let mut helpers: Vec<PermanentId> = Vec::new();
        for (p, company) in members.iter().zip(&in_company) {
            let helper = company.iter().find(|c| c.0 == t).map(|c| c.1);
            let by_trying =
                helper.is_some() || sim.people.could_try(ground, catalog, p, t, &stores);
            let at_work = sim.people.could_find_now(catalog, &sim.land, p, t, &stores);
            let mut any = false;
            for def in ways_to_find(sim, h, d, p.age_years(now)) {
                if !(if def.behavior == Behavior::Try {
                    by_trying
                } else {
                    at_work
                }) {
                    continue;
                }
                any = true;
                if def.behavior == Behavior::Try {
                    tries = true;
                    aware |= p.know(t).is_some();
                    if let Some(q) = helper
                        && !helpers.contains(&q)
                    {
                        helpers.push(q);
                    }
                } else if !by.contains(&def.name.as_str()) {
                    by.push(&def.name);
                }
            }
            if any {
                who.push(&p.given);
            }
        }
        if who.is_empty() {
            continue;
        }
        let mut why = format!("{} could find it", and_list(&who));
        if tries {
            why.push_str(" by trying in spare hours");
        }
        if !helpers.is_empty() {
            let names: Vec<String> = helpers.iter().map(|&q| sim.people.name_of(q)).collect();
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            why.push_str(&format!(
                " together with {}, who knows what they do not",
                or_list(&names)
            ));
        }
        if !by.is_empty() {
            why.push_str(&format!(
                "{} in the course of {}, where an hour's work counts as {} of an hour's trying",
                if tries { ", or" } else { "" },
                or_list(&by),
                k.experiment_share
            ));
        }
        if aware && k.aware_try_factor > 1.0 {
            why.push_str(&format!(
                "; an hour spent trying by someone who has heard of it counts {} times",
                k.aware_try_factor
            ));
        }
        rows.push(Row {
            key: format!("find.{}", d.id),
            label: format!("Expected hours to find {}", d.name.to_lowercase()),
            value: hours(civ_agents::knowledge::mean_find_h(d.e50_h, ease)),
            unit: "h".to_owned(),
            why,
        });
    }
    rows
}

/// "a, b or c".
fn or_list(items: &[&str]) -> String {
    joined(items, "or")
}

/// "a, b and c".
fn and_list(items: &[&str]) -> String {
    joined(items, "and")
}

fn joined(items: &[&str], last: &str) -> String {
    match items {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [rest @ .., end] => format!("{} {last} {end}", rest.join(", ")),
    }
}

/// How many of a workshop's machines are in use now, by kind, as a row; `None` for no machine.
/// What it holds its page lists already.
fn in_use_row(list: &[look::Installed]) -> Option<Row> {
    let used: Vec<String> = list
        .iter()
        .filter_map(|m| {
            m.in_use
                .map(|n| format!("{n} of {} {}", m.standing, m.many))
        })
        .collect();
    let mut why: Vec<&str> = list
        .iter()
        .filter(|m| m.in_use.is_some())
        .map(|m| m.why)
        .collect();
    why.sort_unstable();
    why.dedup();
    (!used.is_empty()).then(|| Row {
        key: "machines.in_use".to_owned(),
        label: "Machines in use".to_owned(),
        value: used.join(", "),
        unit: String::new(),
        why: why.join("; "),
    })
}

/// The machines `list` stands for as a row, how many of each are in use where that is known;
/// `None` for no machine.
fn machines_row(list: &[look::Installed]) -> Option<Row> {
    (!list.is_empty()).then(|| Row {
        key: "machines".to_owned(),
        label: "Machines".to_owned(),
        value: look::list_words(list),
        unit: String::new(),
        why: list
            .iter()
            .filter_map(|m| {
                m.in_use
                    .map(|n| format!("{} of {} {} in use", n, m.standing, m.many))
            })
            .collect::<Vec<_>>()
            .join(", "),
    })
}

/// The most learners of one craft named in a row.
const NAMED: usize = 6;

/// What people `of` taught to those who live now and are of none of the households `but`, by the
/// craft (slice B19), as a row; `None` for nothing. Whoever learnt it says who taught them, so
/// nothing is kept for this.
fn taught_row(sim: &Sim, of: &[PermanentId], but: Option<PermanentId>) -> Option<Row> {
    let techniques = &sim.rules.catalog.techniques;
    let mut learners: Vec<Vec<&Person>> = vec![Vec::new(); techniques.len()];
    for (_, q) in sim.people.people.iter() {
        if Some(q.household) == but {
            continue;
        }
        for k in q.knows.iter().filter(|k| k.known) {
            if let KnowSource::Taught(by) = k.source
                && of.contains(&by)
                && let Some(l) = learners.get_mut(usize::from(k.technique))
            {
                l.push(q);
            }
        }
    }
    let said: Vec<String> = learners
        .iter_mut()
        .zip(techniques)
        .filter(|(l, _)| !l.is_empty())
        .map(|(l, d)| {
            l.sort_by_key(|q| q.id);
            let more = l.len().saturating_sub(NAMED);
            let more_words = format!("{more} more");
            let mut names: Vec<&str> = l.iter().take(NAMED).map(|q| q.given.as_str()).collect();
            if more > 0 {
                names.push(&more_words);
            }
            format!("{} to {}", d.name.to_lowercase(), and_list(&names))
        })
        .collect();
    (!said.is_empty()).then(|| Row {
        key: "taught".to_owned(),
        label: "Taught".to_owned(),
        value: said.join("; "),
        unit: String::new(),
        why: if but.is_some() {
            "those of other homes, living now, who learnt a craft of someone here".to_owned()
        } else {
            "those living now who learnt a craft of them".to_owned()
        },
    })
}

/// What the drives of `holder`, a household or a workshop, have given today and what fuel they
/// burned for it (B17), as rows; none for one whose drives have turned nothing.
fn drive_rows(sim: &Sim, holder: PermanentId) -> Vec<Row> {
    let Some(day) = sim.people.drive_day(holder, sim.now().day_index()) else {
        return Vec::new();
    };
    let goods = &sim.rules.catalog.goods;
    let kwh = |v: f64| {
        if v < 9.95 {
            format!("{v:.1}")
        } else {
            format!("{v:.0}")
        }
    };
    let is_dynamo = |g: usize| {
        goods[g]
            .power
            .is_some_and(|p| p.source == PowerSource::Shaft)
    };
    let (mut water, mut pits, mut work, mut current) = (0.0, 0.0, 0.0, 0.0);
    let mut by: Vec<String> = Vec::new();
    for (d, &v) in day.given.iter().filter(|(_, v)| **v > 0.0) {
        match *d {
            DriveBy::Site(_) => water += v,
            DriveBy::Good(g) if is_dynamo(usize::from(g)) => current += v,
            DriveBy::Good(g) => {
                let d = &goods[usize::from(g)];
                if d.power
                    .is_some_and(|p| p.source == PowerSource::Fuel && p.fuel.is_none())
                {
                    pits += v;
                }
                work += v;
                by.push(format!("{} kWh by its {}", kwh(v), d.name.to_lowercase()));
            }
        }
    }
    let given = water + work;
    if water > 0.0 {
        by.insert(0, format!("{} kWh by falling water", kwh(water)));
    }
    if pits > 0.0 {
        by.push("an engine at a pit pumps it".to_owned());
    }
    if current > 0.0 {
        by.push(format!("{} kWh of it left as current", kwh(current)));
    }
    let mut rows = Vec::new();
    if given > 0.0 {
        rows.push(Row {
            key: "drives.given".to_owned(),
            label: "Work its drives gave today".to_owned(),
            value: kwh(given),
            unit: "kWh".to_owned(),
            why: by.join(", "),
        });
    }
    let burned: Vec<String> = day
        .burned
        .iter()
        .filter(|(_, kg)| **kg > 0.0)
        .map(|(&g, kg)| {
            let name = goods[usize::from(g)].name.to_lowercase();
            format!("{} kg of {name}", kwh(*kg))
        })
        .collect();
    if !burned.is_empty() {
        rows.push(Row {
            key: "drives.burned".to_owned(),
            label: "Fuel its engines burned today".to_owned(),
            value: burned.join(", "),
            unit: String::new(),
            why: "by the heat it holds and the engine's efficiency".to_owned(),
        });
    }
    rows
}

/// A quantity in words, to a tenth where it is not whole: "5", "2.7".
fn tenths(v: f64) -> String {
    if (v - v.round()).abs() < 0.05 {
        format!("{v:.0}")
    } else {
        format!("{v:.1}")
    }
}

/// How far each want is met among `homes`, and by what (slice B05): a row for each want any of them
/// has, counting the people served, or the homes for a want each has but once. What is worn counts
/// for as much less, as it does to its holders.
fn want_rows(sim: &Sim, homes: &[&Household]) -> Vec<Row> {
    let (catalog, now) = (&sim.rules.catalog, sim.now());
    let effects = &catalog.effects;
    if effects.wants.is_empty() {
        return Vec::new();
    }
    let stores: Vec<Vec<f64>> = homes
        .iter()
        .map(|h| stores_now(h, now, &sim.rules.people, &catalog.goods))
        .collect();
    let mut rows = Vec::new();
    for (w, want) in effects.wants.iter().enumerate() {
        let mut serving: Vec<(usize, f64)> = effects
            .goods
            .iter()
            .filter(|e| e.verb == Verb::Serve && e.target == Target::Want(w))
            .map(|e| (e.good, 0.0))
            .collect();
        serving.dedup_by_key(|x| x.0);
        let (mut have, mut served) = (0.0, 0.0);
        for (h, stores) in homes.iter().zip(&stores) {
            let known = |t: usize| {
                let who = |m: &PermanentId| sim.people.person(*m).is_some_and(|p| p.knows(t));
                h.members.iter().any(who)
            };
            if h.members.is_empty() || !want.needs.iter().all(|&t| known(t)) {
                continue;
            }
            let here = match want.per {
                Per::Person => h.members.len() as f64,
                Per::Household => 1.0,
            };
            let held = |g: usize| stores.get(g).copied().unwrap_or(0.0).max(0.0);
            have += here;
            served += effects.met(w, &held).people.min(here);
            for (g, n) in &mut serving {
                *n += held(*g);
            }
        }
        if have <= 0.0 {
            continue;
        }
        let by: Vec<String> = serving
            .iter()
            .filter(|(_, n)| *n >= 0.05)
            .map(|&(g, n)| format!("{} {}", catalog.goods[g].name.to_lowercase(), tenths(n)))
            .collect();
        let by = if by.is_empty() {
            "nothing held there meets it".to_owned()
        } else {
            format!("met by what is held there: {}", by.join(", "))
        };
        rows.push(Row {
            key: format!("want.{}", want.id),
            label: format!("{}, met for", want.name),
            value: format!("{} of {}", tenths(served), tenths(have)),
            unit: match want.per {
                Per::Person => "people",
                Per::Household => "households",
            }
            .to_owned(),
            why: format!(
                "{by}; once their food is safe, being served is worth {} hours of work a year to each",
                tenths(want.hours_per_year)
            ),
        });
    }
    rows
}

/// The rows of person `p`.
fn person_rows(sim: &Sim, p: PermanentId) -> Vec<Row> {
    // Hours are kept of the living; those of the dead and gone only as the world's.
    if sim.people.person(p).is_none() {
        return Vec::new();
    }
    let mut rows = vec![trying_row(sim, Some(&[p]))];
    rows.extend(taught_row(sim, &[p], None));
    rows
}

/// The rows of household `h`.
fn household_rows(sim: &Sim, h: &Household) -> Vec<Row> {
    let mut rows = vec![trying_row(sim, Some(&h.members))];
    rows.extend(want_rows(sim, &[h]));
    rows.extend(taught_row(sim, &h.members, Some(h.id)));
    rows.extend(could_find_rows(sim, h));
    rows.extend(machines_row(&look::machines_of(sim, h.id)));
    rows.extend(drive_rows(sim, h.id));
    rows.extend(mill_row(sim, h));
    rows.extend(beasts_row(sim, &[h]));
    rows
}

/// The beasts households `homes` keep, as a row, and whether they are looked after (slice B20d);
/// nothing for homes with none.
fn beasts_row(sim: &Sim, homes: &[&Household]) -> Option<Row> {
    let goods = &sim.rules.catalog.goods;
    // Beasts neither spoil nor burn, so a store not brought up to now counts them right.
    let heads: Vec<String> = goods
        .iter()
        .enumerate()
        .filter(|(_, d)| d.beast.is_some())
        .filter_map(|(g, d)| {
            let n: f64 = homes.iter().filter_map(|h| h.stores.get(g)).sum();
            (n > 0.0).then(|| format!("{n:.1} {}", d.name.to_lowercase()))
        })
        .collect();
    if heads.is_empty() {
        return None;
    }
    let day = sim.now().day_index();
    let hours: f64 = homes
        .iter()
        .map(|h| sim.people.herd_hours(&sim.rules.catalog, h, day))
        .sum();
    Some(Row {
        key: "beasts".to_owned(),
        label: "Beasts".to_owned(),
        value: and_list(&heads.iter().map(String::as_str).collect::<Vec<_>>()),
        unit: String::new(),
        why: format!(
            "heads of a herd of all ages, so a part of one is a young one; about {hours:.0} hours of care this season and last"
        ),
    })
}

/// What settlement `s` has become quicker at by practice (slice B14a), a row for each craft of
/// which it takes a hundredth off the hours or more.
fn craft_rows(sim: &Sim, s: PermanentId) -> Vec<Row> {
    let catalog = &sim.rules.catalog;
    let practised = sim.people.levels.rows.iter();
    practised
        .filter(|((place, _), _)| *place == s)
        .filter_map(|(&(_, t), &hours)| {
            let def = catalog.techniques.get(usize::from(t))?;
            let share = sim.people.hours_share(catalog, s, usize::from(t));
            let fewer = (100.0 * (1.0 - share)).round();
            (fewer >= 1.0).then(|| Row {
                key: format!("craft.{}", def.id),
                label: format!("Become good at: {}", def.name.to_lowercase()),
                value: format!("{fewer:.0} % fewer hours"),
                unit: String::new(),
                why: format!(
                    "about {hours:.0} hours of practice here; people who know the craft and move take a part of it with them, and left alone it fades"
                ),
            })
        })
        .collect()
}

/// What came of household `h`'s last weighing of a mill of its own (slice B29), and why; nothing
/// for one that never weighed any.
fn mill_row(sim: &Sim, h: &Household) -> Option<Row> {
    let seen = h.mill_seen?;
    let ago = match sim.now().day_index() - seen.day {
        0 => "today".to_owned(),
        1 => "yesterday".to_owned(),
        n => format!("{n} days ago"),
    };
    let (value, why) = match sim.people.mill_weighed.get(&h.id) {
        Some(w) => {
            let value = match w {
                MillWeighed::Begun(_) => "worth building",
                MillWeighed::Busy => "not weighed",
                MillWeighed::TooSoon { .. } | MillWeighed::NoFigure => "it could not tell",
                _ => "not worth building",
            };
            (value, format!("weighed {ago}: {w}"))
        }
        // What came of it is not saved.
        None => (
            "weighed before",
            format!("last weighed {ago}; what came of it is not remembered"),
        ),
    };
    Some(Row {
        key: "mill.weighed".to_owned(),
        label: "A mill of its own".to_owned(),
        value: value.to_owned(),
        why,
        ..Row::default()
    })
}

/// The rows of settlement `s`.
fn settlement_rows(sim: &Sim, s: PermanentId) -> Vec<Row> {
    let homes: Vec<&Household> = sim
        .people
        .households
        .iter()
        .map(|(_, h)| h)
        .filter(|h| h.settlement == Some(s))
        .collect();
    let lives: Vec<PermanentId> = homes
        .iter()
        .flat_map(|h| h.members.iter().copied())
        .collect();
    let mut rows = vec![
        Row {
            key: "stands".to_owned(),
            label: "What stands here".to_owned(),
            value: look::describe(sim, s),
            ..Row::default()
        },
        trying_row(sim, Some(&lives)),
    ];
    rows.extend(want_rows(sim, &homes));
    rows.extend(craft_rows(sim, s));
    rows.extend(beasts_row(sim, &homes));
    rows
}

/// The rows of the whole world, for the Progress page.
pub(super) fn world_rows(sim: &Sim) -> Vec<Row> {
    vec![trying_row(sim, None)]
}

/// The rows of `subject` `id`, in the order to show them.
pub fn rows(sim: &Sim, subject: wire::FactSubject, id: u64) -> Result<Vec<Row>, QueryError> {
    let missing = |what: &str| QueryError(format!("there is no {what} with id {id}"));
    let pid = PermanentId::from_raw(id);
    match subject {
        wire::FactSubject::Person => pid
            .filter(|p| sim.people.records.contains_key(p))
            .map(|p| person_rows(sim, p))
            .ok_or_else(|| missing("person")),
        wire::FactSubject::Household => pid
            .and_then(|h| sim.people.household(h))
            .map(|h| household_rows(sim, h))
            .ok_or_else(|| missing("household")),
        wire::FactSubject::Firm => pid
            .and_then(|f| sim.people.firm(f))
            .map(|f| {
                in_use_row(&look::machines_of(sim, f.id))
                    .into_iter()
                    .chain(drive_rows(sim, f.id))
                    .collect()
            })
            .ok_or_else(|| missing("workshop")),
        wire::FactSubject::Settlement => pid
            .filter(|s| sim.land.settlements.iter().any(|x| x.id == *s))
            .map(|s| settlement_rows(sim, s))
            .ok_or_else(|| missing("settlement")),
        _ => Err(QueryError(format!(
            "facts are kept of no subject of kind {}",
            subject.0
        ))),
    }
}

/// A `Response` with the rows of `subject` `id`.
pub fn facts_response(
    sim: &Sim,
    subject: wire::FactSubject,
    id: u64,
) -> Result<Vec<u8>, QueryError> {
    let rows = rows(sim, subject, id)?;
    let mut fbb = FlatBufferBuilder::new();
    let list = facts(&mut fbb, &rows);
    let body = wire::Facts::create(
        &mut fbb,
        &wire::FactsArgs {
            subject,
            id,
            facts: Some(list),
        },
    );
    Ok(response(fbb, wire::ResponseBody::Facts, body))
}
