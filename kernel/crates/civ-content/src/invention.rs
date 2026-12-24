//! Inventions (`kind = "invention"`): one file for one invention (slice B02;
//! `docs/briefs/breadth-first.md` §5). It holds a technique, the goods it brings, the recipes that
//! make them and any digging or gathering it opens, each table written as its own kind's file
//! would be. The loader writes them out as those ordinary entries, with a `make` activity for each
//! recipe, and compiles them as if each had a file of its own: nothing past this module knows an
//! invention was one.

use toml::{Table, Value};

/// The `kind` value of an invention.
pub const KIND: &str = "invention";
/// The id segment: `pack:invention/name`.
pub const ID_KIND: &str = "invention";

/// What separates a file from the table of it an entry came from, in an entry's place.
pub(crate) const TABLE_MARK: char = '#';

/// One ordinary definition an invention writes out.
pub(crate) struct Entry {
    /// The table it came from, for diagnostics: `[technique]`, `[[good]] 2`.
    pub label: String,
    /// The line its table begins on.
    pub line: Option<usize>,
    /// As the file it stands for would hold it, its `kind` included.
    pub table: Table,
}

/// Something wrong with the shape of an invention: the table, its line and what is wrong.
pub(crate) type Problem = (String, Option<usize>, String);

/// What the make activity of a recipe may say otherwise in its `work` table.
const WORK: [&str; 6] = [
    "par",
    "min_age_years",
    "max_age_years",
    "min_minutes",
    "max_minutes",
    "daylight_only",
];

/// The line the `n`th (from 0) header `[name]` or `[[name]]` stands on, 1-based.
fn header_line(source: &str, header: &str, n: usize) -> Option<usize> {
    source
        .lines()
        .enumerate()
        .filter(|(_, l)| {
            let l = l.split('#').next().unwrap_or("");
            l.split_whitespace().collect::<String>() == header
        })
        .nth(n)
        .map(|(i, _)| i + 1)
}

/// Fills in what `table` does not say: only what says nothing (no food value, no tools), or how
/// ordinary work goes.
fn fill(table: &mut Table, defaults: impl IntoIterator<Item = (&'static str, Value)>) {
    for (key, value) in defaults {
        if !table.contains_key(key) {
            table.insert(key.to_owned(), value);
        }
    }
}

fn text(s: &str) -> Value {
    Value::String(s.to_owned())
}

fn none() -> Value {
    Value::Array(Vec::new())
}

/// The entries of the invention `file`, whose text is `source`, or what is wrong with its shape.
/// What an entry's own kind checks (its fields, numbers and references) is left to that kind.
pub(crate) fn expand(file: &Table, source: &str) -> Result<Vec<Entry>, Vec<Problem>> {
    let mut problems: Vec<Problem> = Vec::new();
    for key in file.keys() {
        if !["kind", "id", "technique", "good", "recipe", "dig", "gather"].contains(&key.as_str()) {
            problems.push((
                String::new(),
                None,
                format!(
                    "unknown table or field `{key}`; an invention has `kind`, `id`, [technique], \
                     [[good]], [[recipe]], [[dig]] and [[gather]]"
                ),
            ));
        }
    }
    let mut out = Vec::new();
    let mut entry = |label: String, line: Option<usize>, kind: &str, mut table: Table| {
        if table.contains_key("kind") {
            return Err((
                label,
                line,
                "a table of an invention has no `kind`: its name says it".to_owned(),
            ));
        }
        table.insert("kind".to_owned(), text(kind));
        out.push(Entry { label, line, table });
        Ok(())
    };
    let technique = match file.get("technique") {
        Some(Value::Table(t)) => t.clone(),
        _ => {
            problems.push((
                String::new(),
                None,
                "an invention has one [technique]: what people come to know".to_owned(),
            ));
            return Err(problems);
        }
    };
    let own = |key: &str| technique.get(key).cloned().unwrap_or_else(|| text(""));
    let (technique_id, domain) = (own("id"), own("domain"));
    {
        let mut t = technique.clone();
        let mut answers = Table::new();
        answers.insert("spoilage".to_owned(), none());
        fill(&mut t, [("answers", Value::Table(answers))]);
        let line = header_line(source, "[technique]", 0);
        if let Err(p) = entry("[technique]".to_owned(), line, crate::technique::KIND, t) {
            problems.push(p);
        }
    }
    for name in ["good", "recipe", "dig", "gather"] {
        let tables = match file.get(name) {
            None => continue,
            Some(Value::Array(a)) => a,
            Some(_) => {
                problems.push((
                    String::new(),
                    None,
                    format!("`{name}` is written [[{name}]]"),
                ));
                continue;
            }
        };
        for (i, value) in tables.iter().enumerate() {
            let label = format!("[[{name}]] {}", i + 1);
            let line = header_line(source, &format!("[[{name}]]"), i);
            let Value::Table(table) = value else {
                problems.push((label, line, format!("`{name}` is written [[{name}]]")));
                continue;
            };
            let mut table = table.clone();
            let made = match name {
                "good" => {
                    fill(
                        &mut table,
                        [
                            ("kcal_per_kg", Value::Float(0.0)),
                            ("sheltered_half_life_days", Value::Float(0.0)),
                            ("eaten", text("never")),
                            ("shared", Value::Boolean(false)),
                            ("reserve_for", text("")),
                        ],
                    );
                    entry(label, line, crate::good::KIND, table)
                }
                "recipe" => match make_activity(&mut table) {
                    Err(why) => Err((label, line, why)),
                    Ok(activity) => {
                        fill(
                            &mut table,
                            [
                                ("skill", domain.clone()),
                                ("technique", technique_id.clone()),
                                ("session_h", Value::Float(0.0)),
                                ("max_units", Value::Float(0.0)),
                                ("tools", none()),
                                ("session_inputs", none()),
                            ],
                        );
                        entry(label.clone(), line, crate::recipe::KIND, table).and_then(|()| {
                            entry(
                                format!("{label}, its work"),
                                line,
                                crate::activity::KIND,
                                activity,
                            )
                        })
                    }
                },
                _ => {
                    let dig = name == "dig";
                    fill(
                        &mut table,
                        [
                            ("behavior", text(name)),
                            ("technique", technique_id.clone()),
                            ("tools", none()),
                            ("rate", Value::Float(1.0)),
                            ("par", Value::Float(if dig { 5.5 } else { 3.5 })),
                            ("min_age_years", Value::Float(if dig { 14.0 } else { 10.0 })),
                            ("max_age_years", Value::Float(if dig { 60.0 } else { 70.0 })),
                            ("min_minutes", Value::Integer(30)),
                            ("max_minutes", Value::Integer(if dig { 180 } else { 60 })),
                            ("daylight_only", Value::Boolean(true)),
                            (
                                "max_walk_minutes",
                                Value::Integer(if dig { 60 } else { 45 }),
                            ),
                        ],
                    );
                    entry(label, line, crate::activity::KIND, table)
                }
            };
            if let Err(p) = made {
                problems.push(p);
            }
        }
    }
    if problems.is_empty() {
        Ok(out)
    } else {
        Err(problems)
    }
}

/// The `make` activity that works `recipe`, named as the recipe is, with what it says of the work
/// (`doing`, and its `work` table) taken out of the recipe.
fn make_activity(recipe: &mut Table) -> Result<Table, String> {
    let Some(doing) = recipe.remove("doing") else {
        return Err(
            "missing field `doing`: what someone at it is said to be doing (\"plaiting a sack\")"
                .to_owned(),
        );
    };
    let mut activity = match recipe.remove("work") {
        None => Table::new(),
        Some(Value::Table(t)) => t,
        Some(_) => return Err("`work` is a table: [recipe.work]".to_owned()),
    };
    if let Some(key) = activity.keys().find(|k| !WORK.contains(&k.as_str())) {
        return Err(format!(
            "unknown field `{key}` in `work` (known: {})",
            WORK.join(", ")
        ));
    }
    // A malformed id is the recipe's own error, and names no activity.
    let recipe_id = recipe.get("id").and_then(Value::as_str).unwrap_or("");
    let id = recipe_id.replacen(":recipe/", ":activity/", 1);
    fill(
        &mut activity,
        [
            ("id", text(&id)),
            (
                "name",
                recipe.get("name").cloned().unwrap_or_else(|| text("")),
            ),
            ("doing", doing),
            ("behavior", text("make")),
            ("recipe", text(recipe_id)),
            // How the core's crafts at home go (tuning starting points).
            ("par", Value::Float(2.5)),
            ("min_age_years", Value::Float(12.0)),
            ("max_age_years", Value::Float(75.0)),
            ("min_minutes", Value::Integer(60)),
            ("max_minutes", Value::Integer(300)),
            ("daylight_only", Value::Boolean(true)),
            ("max_walk_minutes", Value::Integer(0)),
            ("technique", text("")),
            ("tools", none()),
            ("rate", Value::Float(1.0)),
        ],
    );
    Ok(activity)
}
