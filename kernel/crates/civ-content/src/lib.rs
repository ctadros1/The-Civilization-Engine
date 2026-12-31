//! The content compiler (research 01-10).
//!
//! Authored primitives live as TOML files in packs under `content/`. This crate loads them into
//! strict authoring types (unknown fields are errors), checks identities and cross-file rules,
//! and compiles an immutable [`ContentRegistry`]. Diagnostics carry stable codes and file
//! positions, and serialise to JSON for tools and agents.
//!
//! Two fingerprints (BLAKE3) are kept:
//!
//! - an **artifact** fingerprint per pack, over the bytes of its files;
//! - a **semantic** fingerprint over the effective compiled content. This is the one saves
//!   record, so reformatting a file does not mark every save as "content changed".
//!
//! Kinds so far: world-generation presets (M0); the people profile, the land profile, name lists,
//! activities, goods, crops and building programs (M1); recipes and skills (M3a slice H),
//! property regimes (slice K), techniques (M3b slice M), policy templates (M4a slice Z), and norms,
//! values and ideologies (M4c slice AG), and inventions and wants (slice B02): an invention is one
//! file for one invention, written out as ordinary definitions before anything is checked. Later
//! milestones add the rest of the plan's primitives, each as a new `kind`.

#![forbid(unsafe_code)]

use std::collections::{BTreeMap, HashSet};
use std::fmt;
use std::path::{Path, PathBuf};

use civ_agents::effects::{Effects, GoodEffect, Target, Verb};
use civ_agents::params::{Catalog, GoodUse, PeopleParams, SecondCrop};
use civ_land::LandParams;
use civ_world::TerrainParams;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

mod activity;
mod bridge;
mod building;
mod crop;
mod culture;
mod disease;
mod good;
mod ideology;
mod invention;
mod land;
mod names;
mod norm;
mod people;
mod policy;
pub mod reach;
mod recipe;
mod regime;
mod skill;
mod start;
mod technique;
mod value;
mod vehicle;
mod want;
mod well;
mod worldgen;

pub use culture::CultureDef;
pub use start::{Bands, Equipped, StartDef};

/// Version of the authoring format this build understands.
pub const CONTENT_SCHEMA: u32 = 1;
/// Version of the kernel's content API (which kinds and meanings exist).
pub const KERNEL_CONTENT_API: u32 = 258;
/// The base pack. It names no other pack's ids (E2007), and the rules for what a pack adds (E3009
/// to E3011) are only reported for it ([`reach::Reach`]).
pub const CORE_PACK: &str = "core";

/// How serious a diagnostic is. Errors prevent the registry from being built.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// The content cannot be used.
    Error,
    /// The content can be used, but something is probably wrong.
    Warning,
}

/// One finding about the content, with a stable code.
///
/// | Code | Meaning |
/// |---|---|
/// | E1001 | The file is not valid TOML, or does not match its kind's shape (unknown, missing or mistyped field) |
/// | E1002 | A pack directory has no `pack.toml` |
/// | E1003 | A pack needs a content schema or kernel content API this build does not have |
/// | E1004 | A file could not be read |
/// | E2001 | An id is not of the form `pack:kind/name` with lowercase `[a-z0-9_]` segments |
/// | E2002 | An id's pack differs from the pack it is in |
/// | E2003 | An id's kind segment does not match the file's `kind` |
/// | E2004 | The file's path does not match its id (`<kind>/<name>.toml`) |
/// | E2005 | Two definitions share an id |
/// | E2006 | A reference names something that is not defined (a name list, a land resource, a good, a crop, a building program, a recipe, a skill, a technique, an activity, a value, a policy template) |
/// | E2007 | The core names something of another pack |
/// | E3001 | A value is out of its allowed range |
/// | E3002 | The `kind` is unknown, or missing |
/// | E3003 | Not exactly one world-generation preset is marked `default = true` |
/// | E3004 | Not exactly one people profile, or not exactly one land profile |
/// | E3005 | A technique gates no work: no recipe, activity, building program, bridge, vehicle or well system names it, nor any disease as a treatment, nor any law as what its sponsor must know, nor does it prevent deaths in childbirth or let a couple put off a birth, nor does a technique that does need it |
/// | E3006 | Techniques' prerequisites form a cycle |
/// | E3007 | A recipe can never be worked: an input or tool comes only from recipes that need it |
/// | E3008 | A technique is neither a founders' craft nor findable from them by work people do ([`reach`]) |
/// | E3009 | Outside the core: a technique must be tried with a good nobody would want before it is known, nor could make a handful of, or only at work nobody would do |
/// | E3010 | Outside the core: a good has no use |
/// | E3011 | Outside the core: nobody could put a cost to a good in hours of their own work |
/// | E3012 | A good has an effect the kernel does not read yet |
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Diagnostic {
    /// Stable code, for example `E2004`.
    pub code: &'static str,
    /// How serious it is.
    pub severity: Severity,
    /// File relative to the content root, with `/` separators.
    pub file: String,
    /// 1-based line, when known.
    pub line: Option<usize>,
    /// 1-based column, when known.
    pub column: Option<usize>,
    /// What is wrong.
    pub message: String,
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let level = match self.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
        };
        write!(f, "{level}[{}] {}", self.code, self.file)?;
        if let Some(line) = self.line {
            write!(f, ":{line}")?;
            if let Some(col) = self.column {
                write!(f, ":{col}")?;
            }
        }
        write!(f, ": {}", self.message)
    }
}

/// A loaded pack.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PackInfo {
    /// Pack id, for example `core`.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Human-facing version.
    pub version: String,
    /// What the pack is.
    pub description: String,
    /// BLAKE3 of the pack's files (paths and bytes).
    #[serde(serialize_with = "hex_bytes")]
    pub artifact_fingerprint: [u8; 32],
}

/// A world-generation preset: a kind of landscape, not a particular world.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldgenPreset {
    /// Stable id, for example `core:worldgen/river_valley`.
    pub id: String,
    /// The pack it came from.
    pub pack: String,
    /// Display name.
    pub name: String,
    /// What kind of landscape it makes.
    pub description: String,
    /// Whether the new-world dialog offers it first.
    pub is_default: bool,
    /// The parameters it compiles to.
    pub params: TerrainParams,
}

/// How a world's people live: bodies, sleep, company, households, choices and founding bands.
#[derive(Clone, Debug, PartialEq)]
pub struct PeopleProfile {
    /// Stable id, for example `core:people/early_farmers`.
    pub id: String,
    /// The pack it came from.
    pub pack: String,
    /// Display name.
    pub name: String,
    /// Who these people are.
    pub description: String,
    /// The parameters it compiles to, with its name list resolved.
    pub params: PeopleParams,
}

/// How land is classified into habitats and what grows wild on it.
#[derive(Clone, Debug, PartialEq)]
pub struct LandProfile {
    /// Stable id, for example `core:land/temperate_valley`.
    pub id: String,
    /// The pack it came from.
    pub pack: String,
    /// Display name.
    pub name: String,
    /// The parameters it compiles to.
    pub params: LandParams,
}

/// The compiled, immutable content.
#[derive(Clone, Debug, PartialEq)]
pub struct ContentRegistry {
    /// Packs, in id order.
    pub packs: Vec<PackInfo>,
    /// World-generation presets, in id order.
    pub presets: Vec<WorldgenPreset>,
    /// The people profile.
    pub people: PeopleProfile,
    /// The land profile.
    pub land: LandProfile,
    /// Activities, goods, crops and building programs, each in id order, with references
    /// resolved.
    pub catalog: Catalog,
    /// Starts: techniques founders may bring besides the people profile's, chosen when a world
    /// is created (brief `start-technology.md`), in id order.
    pub starts: Vec<StartDef>,
    /// Cultures: optional priors on how a founding group's founders are drawn, chosen per group
    /// when a world is created (brief `culture-priors.md`), in id order.
    pub cultures: Vec<CultureDef>,
    /// What can be found from the founders' crafts, and how, and which goods do nothing or could
    /// be given no cost (slice B02): for checks and reports, read by nobody in a world.
    pub reach: reach::Reach,
    /// BLAKE3 of the effective content (see the crate docs).
    pub fingerprint: [u8; 32],
}

impl ContentRegistry {
    /// The preset with `id`.
    pub fn preset(&self, id: &str) -> Option<&WorldgenPreset> {
        self.presets.iter().find(|p| p.id == id)
    }

    /// The preset marked as default (validation guarantees exactly one).
    pub fn default_preset(&self) -> &WorldgenPreset {
        self.presets
            .iter()
            .find(|p| p.is_default)
            .unwrap_or(&self.presets[0])
    }

    /// The start with `id`.
    pub fn start(&self, id: &str) -> Option<&StartDef> {
        self.starts.iter().find(|s| s.id == id)
    }

    /// The culture with `id`.
    pub fn culture(&self, id: &str) -> Option<&CultureDef> {
        self.cultures.iter().find(|x| x.id == id)
    }

    /// The semantic fingerprint as lowercase hex.
    pub fn fingerprint_hex(&self) -> String {
        hex(&self.fingerprint)
    }
}

/// The result of loading content: the registry when there were no errors, and every diagnostic.
#[derive(Debug)]
pub struct LoadReport {
    /// The compiled content, absent if any error was found.
    pub registry: Option<ContentRegistry>,
    /// Everything found, errors and warnings, in file order.
    pub diagnostics: Vec<Diagnostic>,
}

impl LoadReport {
    /// Number of errors.
    pub fn error_count(&self) -> usize {
        self.diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .count()
    }

    /// The report as JSON: `{ "ok": bool, "fingerprint": hex|null, "packs": [...], "presets":
    /// [ids], "people": id|null, "land": id|null, "activities": [ids], "goods": [ids],
    /// "crops": [ids], "buildings": [ids], "techniques": [ids], "diagnostics": [...] }`.
    pub fn to_json(&self) -> String {
        let r = self.registry.as_ref();
        let json = serde_json::json!({
            "ok": r.is_some(),
            "fingerprint": r.map(ContentRegistry::fingerprint_hex),
            "packs": r.map(|r| r.packs.clone()).unwrap_or_default(),
            "presets": r
                .map(|r| r.presets.iter().map(|p| p.id.clone()).collect::<Vec<_>>())
                .unwrap_or_default(),
            "people": r.map(|r| r.people.id.clone()),
            "land": r.map(|r| r.land.id.clone()),
            "activities": r
                .map(|r| r.catalog.activities.iter().map(|a| a.id.clone()).collect::<Vec<_>>())
                .unwrap_or_default(),
            "goods": r
                .map(|r| r.catalog.goods.iter().map(|g| g.id.clone()).collect::<Vec<_>>())
                .unwrap_or_default(),
            "crops": r
                .map(|r| r.catalog.crops.iter().map(|c| c.id.clone()).collect::<Vec<_>>())
                .unwrap_or_default(),
            "buildings": r
                .map(|r| r.catalog.buildings.iter().map(|b| b.id.clone()).collect::<Vec<_>>())
                .unwrap_or_default(),
            "techniques": r
                .map(|r| r.catalog.techniques.iter().map(|t| t.id.clone()).collect::<Vec<_>>())
                .unwrap_or_default(),
            "diagnostics": self.diagnostics,
        });
        serde_json::to_string_pretty(&json).unwrap_or_else(|_| "{}".to_owned())
    }
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        let _ = write!(s, "{b:02x}");
    }
    s
}

fn hex_bytes<S: serde::Serializer>(bytes: &[u8; 32], s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(&hex(bytes))
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PackFile {
    id: String,
    name: String,
    version: String,
    content_schema: u32,
    kernel_content_api: u32,
    #[serde(default)]
    description: String,
}

/// Finds the content root by walking up from `start` to the first directory containing
/// `content/core/pack.toml`.
pub fn find_content_root(start: &Path) -> Option<PathBuf> {
    let mut dir = Some(start);
    while let Some(d) = dir {
        let candidate = d.join("content");
        if candidate.join("core").join("pack.toml").is_file() {
            return Some(candidate);
        }
        dir = d.parent();
    }
    None
}

fn segment_ok(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        && s.as_bytes()[0].is_ascii_lowercase()
}

/// Splits `pack:kind/name`.
fn parse_id(id: &str) -> Option<(&str, &str, &str)> {
    let (pack, rest) = id.split_once(':')?;
    let (kind, name) = rest.split_once('/')?;
    (segment_ok(pack) && segment_ok(kind) && segment_ok(name)).then_some((pack, kind, name))
}

fn line_col(source: &str, offset: usize) -> (usize, usize) {
    let before = &source[..offset.min(source.len())];
    let line = before.matches('\n').count() + 1;
    let col = before
        .rfind('\n')
        .map_or(before.len(), |nl| before.len() - nl - 1)
        + 1;
    (line, col)
}

struct Collector {
    diagnostics: Vec<Diagnostic>,
}

impl Collector {
    fn push(&mut self, code: &'static str, file: &str, line: Option<usize>, message: String) {
        self.diagnostics.push(Diagnostic {
            code,
            severity: Severity::Error,
            file: file.to_owned(),
            line,
            column: None,
            message,
        });
    }

    fn toml_error(&mut self, file: &str, source: &str, err: &toml::de::Error) {
        let (line, column) = err
            .span()
            .map(|s| line_col(source, s.start))
            .map_or((None, None), |(l, c)| (Some(l), Some(c)));
        self.diagnostics.push(Diagnostic {
            code: "E1001",
            severity: Severity::Error,
            file: file.to_owned(),
            line,
            column,
            message: err.message().trim().to_owned(),
        });
    }
}

fn relative(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

fn toml_files(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            toml_files(&path, out)?;
        } else if path.extension().is_some_and(|e| e == "toml") {
            out.push(path);
        }
    }
    Ok(())
}

/// One parsed definition, before cross-references are resolved.
struct Def<T> {
    /// Its file; for one an invention wrote out, the file, [`invention::TABLE_MARK`] and the table
    /// ([`name_tables`] makes a diagnostic's file and message of it).
    rel: String,
    pack: String,
    file: T,
    /// The parsed TOML, for the semantic fingerprint.
    table: toml::Table,
}

/// Everything parsed from every pack.
#[derive(Default)]
struct Parsed {
    presets: Vec<WorldgenPreset>,
    people: Vec<Def<people::PeopleFile>>,
    lands: Vec<Def<land::LandFile>>,
    names: Vec<Def<names::NamesFile>>,
    activities: Vec<Def<activity::ActivityFile>>,
    goods: Vec<Def<good::GoodFile>>,
    crops: Vec<Def<crop::CropFile>>,
    buildings: Vec<Def<building::BuildingFile>>,
    recipes: Vec<Def<recipe::RecipeFile>>,
    skills: Vec<Def<skill::SkillFile>>,
    regimes: Vec<Def<regime::RegimeFile>>,
    starts: Vec<Def<start::StartFile>>,
    cultures: Vec<Def<culture::CultureFile>>,
    techniques: Vec<Def<technique::TechniqueFile>>,
    policies: Vec<Def<policy::PolicyFile>>,
    norms: Vec<Def<norm::NormFile>>,
    values: Vec<Def<value::ValueFile>>,
    ideologies: Vec<Def<ideology::IdeologyFile>>,
    bridges: Vec<Def<bridge::BridgeFile>>,
    vehicles: Vec<Def<vehicle::VehicleFile>>,
    wells: Vec<Def<well::WellFile>>,
    diseases: Vec<Def<disease::DiseaseFile>>,
    wants: Vec<Def<want::WantFile>>,
    /// The effects the kernel reads ([`civ_agents::effects::LIVE`]).
    live: Vec<Verb>,
    /// The line each table an invention wrote out begins on, by its place ([`Def::rel`]).
    table_lines: BTreeMap<String, usize>,
    /// Files declaring `kind = "people"`, parsed or not (so a broken profile is not also
    /// reported as a missing one).
    people_files: usize,
    /// Files declaring `kind = "land"`, parsed or not.
    land_files: usize,
    /// Every `id` a file declares, parsed or not (so a reference to a broken definition is not
    /// also reported as a reference to a missing one).
    declared: HashSet<String>,
}

/// Loads, validates and compiles every pack under `root`.
pub fn load(root: &Path) -> LoadReport {
    load_as_if_live(root, civ_agents::effects::LIVE)
}

/// [`load`], taking the verbs in `live` as those the kernel reads, for tests of content whose
/// effects no kernel reads yet.
#[doc(hidden)]
pub fn load_as_if_live(root: &Path, live: &[Verb]) -> LoadReport {
    let mut c = Collector {
        diagnostics: Vec::new(),
    };
    let mut packs = Vec::new();
    let mut parsed = Parsed {
        live: live.to_vec(),
        ..Parsed::default()
    };
    let mut seen_ids = HashSet::new();

    let mut pack_dirs: Vec<PathBuf> = match std::fs::read_dir(root) {
        Ok(entries) => entries
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.is_dir())
            .collect(),
        Err(e) => {
            c.push(
                "E1004",
                &root.display().to_string(),
                None,
                format!("cannot read the content directory: {e}"),
            );
            return LoadReport {
                registry: None,
                diagnostics: c.diagnostics,
            };
        }
    };
    pack_dirs.sort();

    for pack_dir in pack_dirs {
        let manifest_path = pack_dir.join("pack.toml");
        let manifest_rel = relative(root, &manifest_path);
        let Ok(source) = std::fs::read_to_string(&manifest_path) else {
            c.push(
                "E1002",
                &relative(root, &pack_dir),
                None,
                "pack directory has no readable pack.toml".to_owned(),
            );
            continue;
        };
        let manifest: PackFile = match toml::from_str(&source) {
            Ok(m) => m,
            Err(e) => {
                c.toml_error(&manifest_rel, &source, &e);
                continue;
            }
        };
        if manifest.content_schema != CONTENT_SCHEMA
            || manifest.kernel_content_api != KERNEL_CONTENT_API
        {
            c.push(
                "E1003",
                &manifest_rel,
                None,
                format!(
                    "pack needs content schema {} / kernel content API {}; this build has {} / {}",
                    manifest.content_schema,
                    manifest.kernel_content_api,
                    CONTENT_SCHEMA,
                    KERNEL_CONTENT_API
                ),
            );
            continue;
        }
        let dir_name = pack_dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        if !segment_ok(&manifest.id) || manifest.id != dir_name {
            c.push(
                "E2001",
                &manifest_rel,
                None,
                format!(
                    "pack id `{}` must be lowercase [a-z0-9_] and match its directory `{dir_name}`",
                    manifest.id
                ),
            );
            continue;
        }

        let mut files = Vec::new();
        if let Err(e) = toml_files(&pack_dir, &mut files) {
            c.push("E1004", &relative(root, &pack_dir), None, e.to_string());
            continue;
        }
        let mut artifact = blake3::Hasher::new();
        for path in &files {
            let rel = relative(root, path);
            let source = match std::fs::read_to_string(path) {
                Ok(s) => s,
                Err(e) => {
                    c.push("E1004", &rel, None, e.to_string());
                    continue;
                }
            };
            artifact.update(rel.as_bytes());
            artifact.update(&[0]);
            artifact.update(&(source.len() as u64).to_le_bytes());
            artifact.update(source.as_bytes());
            if path == &manifest_path {
                continue;
            }
            compile_file(
                &mut c,
                &manifest.id,
                &rel,
                &source,
                &mut seen_ids,
                &mut parsed,
            );
        }
        packs.push(PackInfo {
            id: manifest.id,
            name: manifest.name,
            version: manifest.version,
            description: manifest.description,
            artifact_fingerprint: *artifact.finalize().as_bytes(),
        });
    }

    let defaults = parsed.presets.iter().filter(|p| p.is_default).count();
    if defaults != 1 {
        c.push(
            "E3003",
            "",
            None,
            format!(
                "exactly one world-generation preset must set `default = true`; found {defaults}"
            ),
        );
    }
    let defaults = parsed.regimes.iter().filter(|r| r.file.default).count();
    if defaults != 1 {
        c.push(
            "E3003",
            "",
            None,
            format!("exactly one regime must set `default = true`; found {defaults}"),
        );
    }
    let (people, land, catalog) = resolve(&mut c, &parsed);
    let starts = resolve_starts(&mut c, &parsed, &catalog, people.as_ref());
    let cultures = resolve_cultures(&mut c, &parsed, &catalog);
    // Judged only over content that is otherwise sound: one error is enough.
    let reach = match (&people, &land) {
        (Some(p), Some(l)) if c.diagnostics.is_empty() => {
            Some(reach_problems(&mut c, &parsed, &catalog, p, l))
        }
        _ => None,
    };
    name_tables(&mut c, &parsed);

    let has_errors = c.diagnostics.iter().any(|d| d.severity == Severity::Error);
    let registry = match (has_errors, people, land, reach) {
        (false, Some(people), Some(land), Some(reach)) => {
            let fingerprint = semantic_fingerprint(&parsed.presets, &parsed_tables(&parsed));
            let mut presets = parsed.presets;
            presets.sort_by(|a, b| a.id.cmp(&b.id));
            packs.sort_by(|a, b| a.id.cmp(&b.id));
            Some(ContentRegistry {
                packs,
                presets,
                people,
                land,
                catalog,
                starts,
                cultures,
                reach,
                fingerprint,
            })
        }
        _ => None,
    };
    LoadReport {
        registry,
        diagnostics: c.diagnostics,
    }
}

/// Reports a reference to something not defined (E2006), unless a file declares it (a broken
/// definition is already reported; one error is enough).
fn missing(c: &mut Collector, parsed: &Parsed, rel: &str, field: &str, id: &str) {
    if !parsed.declared.contains(id) {
        c.push(
            "E2006",
            rel,
            None,
            format!("`{field}` refers to `{id}`, which is not defined"),
        );
    }
}

/// Puts the table of an invention a diagnostic is about where a reader finds it: its file and line
/// in their places, and the table's name at the head of the message.
fn name_tables(c: &mut Collector, parsed: &Parsed) {
    for d in &mut c.diagnostics {
        let Some((file, table)) = d.file.split_once(invention::TABLE_MARK) else {
            continue;
        };
        d.line = d.line.or(parsed.table_lines.get(&d.file).copied());
        d.message = format!("{table}: {}", d.message);
        d.file = file.to_owned();
    }
}

/// Checks that every technique can be found (E3008), and that what a pack other than the core adds
/// does something people could come to: its techniques are practised (a domain), are no harder to
/// find than the core's hardest, and are tried at work somebody would do before, with goods somebody
/// would want or could make a handful of (E3009); its goods have a use (E3010) and a cost (E3011).
/// In the core these last are reported, not refused: slag, coal tar, gas liquor and sludge are
/// byproducts.
fn reach_problems(
    c: &mut Collector,
    parsed: &Parsed,
    catalog: &Catalog,
    people: &PeopleProfile,
    land: &LandProfile,
) -> reach::Reach {
    let founders: Vec<usize> = people
        .params
        .knowledge
        .founders
        .iter()
        .filter(|&&(_, share)| share > 0.0)
        .map(|&(t, _)| t)
        .collect();
    // Goods a law or a treatment names, wherever in its file.
    let mut ids = Vec::new();
    for table in parsed
        .policies
        .iter()
        .map(|d| &d.table)
        .chain(parsed.diseases.iter().map(|d| &d.table))
    {
        named_ids(table, &mut |id| ids.push(id.to_owned()));
    }
    let named: Vec<usize> = catalog
        .goods
        .iter()
        .enumerate()
        .filter(|(_, g)| ids.contains(&g.id))
        .map(|(g, _)| g)
        .collect();
    let reach = reach::Reach::of(
        catalog,
        &land.params,
        &founders,
        &people.params.build.programs,
        &named,
        &parsed.live,
    );
    for d in &parsed.techniques {
        let Some(t) = catalog.technique_index(&d.file.id) else {
            continue;
        };
        let found = &reach.techniques[t];
        if found.route.is_none() {
            c.push(
                "E3008",
                &d.rel,
                None,
                format!(
                    "technique `{}` is neither a founders' craft nor findable from them by work \
                     people do: a route's prerequisites, the work it is `tried_in` or the goods \
                     it `needs` are out of reach",
                    d.file.id
                ),
            );
        }
        if d.pack == CORE_PACK {
            continue;
        }
        if d.file.domain.is_empty() {
            c.push(
                "E3001",
                &d.rel,
                None,
                "`domain` must name the skill whose practice it is (only the core leaves it out)"
                    .to_owned(),
            );
        }
        if d.file.e50_h > reach::MAX_E50_H {
            c.push(
                "E3001",
                &d.rel,
                None,
                format!(
                    "`e50_h` must be at most {} (got {}): the core's hardest find",
                    reach::MAX_E50_H,
                    d.file.e50_h
                ),
            );
        }
        if found.idle_work {
            c.push(
                "E3009",
                &d.rel,
                None,
                format!(
                    "technique `{}` is `tried_in` only work nobody would do before knowing it: it \
                     asks for what they cannot have, or brings and makes nothing they would want",
                    d.file.id
                ),
            );
        }
        for &g in &found.unwanted {
            c.push(
                "E3009",
                &d.rel,
                None,
                format!(
                    "technique `{}` needs `{}` at home, which nobody would want before knowing it, \
                     nor could make a handful of to try with",
                    d.file.id, catalog.goods[g].id
                ),
            );
        }
    }
    for d in parsed.goods.iter().filter(|d| d.pack != CORE_PACK) {
        let Some(g) = catalog.goods.iter().position(|x| x.id == d.file.id) else {
            continue;
        };
        if reach.idle_goods.contains(&g) {
            c.push(
                "E3010",
                &d.rel,
                None,
                format!(
                    "good `{}` has no use: it is not eaten, burnt, paid with, worked with, built \
                     with or kept in, no law or treatment asks for it, it has no effect, and \
                     nothing with a use is made of it",
                    d.file.id
                ),
            );
        }
        if reach.uncosted_goods.contains(&g) {
            c.push(
                "E3011",
                &d.rel,
                None,
                format!(
                    "nobody could put a cost to good `{}` in hours of their own work: no way of \
                     getting it leads back to goods gathered, dug or grown",
                    d.file.id
                ),
            );
        }
    }
    reach
}

/// Checks the profiles (E3004) and resolves cross-references (E2006).
fn resolve(
    c: &mut Collector,
    parsed: &Parsed,
) -> (Option<PeopleProfile>, Option<LandProfile>, Catalog) {
    for (count, what) in [
        (parsed.people_files, "people profile (`kind = \"people\"`)"),
        (parsed.land_files, "land profile (`kind = \"land\"`)"),
    ] {
        if count != 1 {
            c.push(
                "E3004",
                "",
                None,
                format!("the content needs exactly one {what}; found {count}"),
            );
        }
    }
    let mut goods: Vec<_> = parsed.goods.iter().filter_map(|d| d.file.def()).collect();
    goods.sort_by(|a, b| a.id.cmp(&b.id));
    // A good kept back names the good it is kept from: a food other than itself.
    let ids: Vec<String> = goods.iter().map(|g| g.id.clone()).collect();
    for d in &parsed.goods {
        let from = &d.file.reserve_for;
        if from.is_empty() {
            continue;
        }
        let Some(gi) = ids.iter().position(|i| *i == d.file.id) else {
            continue;
        };
        match ids.iter().position(|i| i == from) {
            None => missing(c, parsed, &d.rel, "reserve_for", from),
            Some(fi) if fi == gi || goods[fi].purpose != GoodUse::Food => c.push(
                "E3001",
                &d.rel,
                None,
                format!("`reserve_for` must name another food; `{from}` is not one"),
            ),
            Some(fi) => goods[gi].reserve_for = Some(fi),
        }
    }
    // A tool that serves for another names a tool other than itself, one that serves for none.
    let serves_of = |id: &str| {
        parsed
            .goods
            .iter()
            .find(|o| o.file.id == id)
            .and_then(|o| o.file.tool.as_ref())
            .map_or("", |t| t.serves.as_str())
    };
    for d in &parsed.goods {
        let from = serves_of(&d.file.id);
        if from.is_empty() {
            continue;
        }
        let Some(gi) = ids.iter().position(|i| *i == d.file.id) else {
            continue;
        };
        match ids.iter().position(|i| i == from) {
            None => missing(c, parsed, &d.rel, "tool.serves", from),
            Some(fi) if fi == gi || goods[fi].tool.is_none() || !serves_of(from).is_empty() => {
                c.push(
                    "E3001",
                    &d.rel,
                    None,
                    format!(
                        "`tool.serves` must name another tool that serves for none; `{from}` is not one"
                    ),
                )
            }
            Some(fi) => {
                if let Some(t) = goods[gi].tool.as_mut() {
                    t.serves = Some(fi);
                }
            }
        }
    }
    let good_index = |id: &str| goods.iter().position(|g| g.id == id);
    let mut skills: Vec<_> = parsed.skills.iter().map(|d| d.file.def()).collect();
    skills.sort_by(|a, b| a.id.cmp(&b.id));
    let skill_index = |id: &str| skills.iter().position(|k| k.id == id);
    // Techniques are indexed by id order, so the work that names one can be resolved before
    // the techniques themselves are (they name activities in turn).
    let mut technique_ids: Vec<&str> = parsed
        .techniques
        .iter()
        .map(|d| d.file.id.as_str())
        .collect();
    technique_ids.sort_unstable();
    let technique_index = |id: &str| technique_ids.binary_search(&id).ok();
    let land = match parsed.lands.as_slice() {
        [d] => {
            for r in &d.file.resource {
                if good_index(&r.good).is_none() {
                    missing(
                        c,
                        parsed,
                        &d.rel,
                        &format!("resource `{}` good", r.id),
                        &r.good,
                    );
                }
            }
            for (n, dep) in d.file.deposit.iter().enumerate() {
                if good_index(&dep.good).is_none() {
                    missing(
                        c,
                        parsed,
                        &d.rel,
                        &format!("deposit {} good", n + 1),
                        &dep.good,
                    );
                }
            }
            if let Some(t) = &d.file.track
                && good_index(&t.good).is_none()
            {
                missing(c, parsed, &d.rel, "track good", &t.good);
            }
            if let Some(g) = &d.file.gas_main
                && good_index(&g.good).is_none()
            {
                missing(c, parsed, &d.rel, "gas main good", &g.good);
            }
            if let Some(w) = &d.file.wire
                && good_index(&w.good).is_none()
            {
                missing(c, parsed, &d.rel, "wire good", &w.good);
            }
            d.file.params(&good_index).map(|params| LandProfile {
                id: d.file.id.clone(),
                pack: d.pack.clone(),
                name: d.file.name.clone(),
                params,
            })
        }
        _ => None,
    };
    let mut crops = Vec::new();
    for d in &parsed.crops {
        for (field, id) in [("good", &d.file.good), ("seed_good", &d.file.seed_good)] {
            if good_index(id).is_none() {
                missing(c, parsed, &d.rel, field, id);
            }
        }
        if let Some(id) = &d.file.straw_good
            && good_index(id).is_none()
        {
            missing(c, parsed, &d.rel, "straw_good", id);
        }
        crops.extend(d.file.params(&good_index));
    }
    crops.sort_by(|a, b| a.id.cmp(&b.id));
    let mut buildings = Vec::new();
    for d in &parsed.buildings {
        let mut ok = true;
        for (slot, id) in d.file.slots() {
            if id.is_empty() {
                // Reported with the file's range problems.
                ok = false;
                continue;
            }
            match good_index(id).map(|g| &goods[g]) {
                None => {
                    missing(c, parsed, &d.rel, &format!("materials.{slot}"), id);
                    ok = false;
                }
                Some(g) if g.purpose != GoodUse::Material => {
                    c.push(
                        "E3001",
                        &d.rel,
                        None,
                        format!("`materials.{slot}` must be a material; `{id}` is not"),
                    );
                    ok = false;
                }
                Some(_) => {}
            }
        }
        let skill = if d.file.skill.is_empty() {
            None
        } else {
            let found = skill_index(&d.file.skill);
            if found.is_none() {
                missing(c, parsed, &d.rel, "skill", &d.file.skill);
                ok = false;
            }
            found
        };
        let technique = gate(c, parsed, &technique_index, &d.rel, &d.file.technique);
        // The techniques that open its version 3 systems (ADR-0031 §2).
        let mut systems = [None; 5];
        if let Some(named) = &d.file.systems {
            for (slot, id) in named.ids().into_iter().enumerate() {
                match gate(c, parsed, &technique_index, &d.rel, id) {
                    Ok(t) => systems[slot] = t,
                    Err(()) => ok = false,
                }
            }
        }
        if let (true, Ok(technique)) = (ok, technique)
            && let Some(mut def) = d.file.def(&good_index, &goods, technique, skill)
        {
            def.systems = systems;
            if let Some(why) = civ_agents::build::unbuildable(&def, &goods) {
                c.push(
                    "E3001",
                    &d.rel,
                    None,
                    format!("nothing can be built to its design: {why}"),
                );
            }
            buildings.push(def);
        }
    }
    buildings.sort_by(|a, b| a.id.cmp(&b.id));
    let mut regimes: Vec<_> = parsed.regimes.iter().map(|d| d.file.def()).collect();
    regimes.sort_by(|a, b| a.id.cmp(&b.id));
    let mut recipes = Vec::new();
    for d in &parsed.recipes {
        let mut ok = true;
        for (field, id) in d.file.goods() {
            match good_index(id).map(|g| &goods[g]) {
                None => {
                    missing(c, parsed, &d.rel, field, id);
                    ok = false;
                }
                Some(g) if field == "tools" && g.tool.is_none() => {
                    c.push(
                        "E3001",
                        &d.rel,
                        None,
                        format!("`tools` must name tools; `{id}` is not one"),
                    );
                    ok = false;
                }
                Some(_) => {}
            }
        }
        if !d.file.skill.is_empty() && skill_index(&d.file.skill).is_none() {
            missing(c, parsed, &d.rel, "skill", &d.file.skill);
            ok = false;
        }
        let technique = gate(c, parsed, &technique_index, &d.rel, &d.file.technique);
        if let (true, Ok(technique)) = (ok, technique) {
            recipes.extend(d.file.def(&good_index, &skill_index, technique));
        }
    }
    recipes.sort_by(|a, b| a.id.cmp(&b.id));
    let people = match parsed.people.as_slice() {
        [d] => {
            let names = parsed.names.iter().find(|n| n.file.id == d.file.names);
            if names.is_none() {
                missing(c, parsed, &d.rel, "names", &d.file.names);
            }
            let crop = crops.iter().position(|x| x.id == d.file.farm.crop);
            if crop.is_none() {
                missing(c, parsed, &d.rel, "farm.crop", &d.file.farm.crop);
            }
            // The programs households may build: homes, stores and workshops, with at least one
            // home its founders know how to build (ADR-0009 §1, §7).
            let mut programs = Vec::new();
            for id in &d.file.build.programs {
                match buildings.iter().position(|x| &x.id == id) {
                    None => missing(c, parsed, &d.rel, "build.programs", id),
                    Some(b) => programs.push(b),
                }
            }
            let homes: Vec<usize> = programs
                .iter()
                .copied()
                .filter(|&b| buildings[b].use_ == civ_land::PlotUse::Dwelling)
                .collect();
            let founders_know = |t: Option<usize>| {
                t.is_none_or(|t| {
                    d.file
                        .knowledge
                        .founders
                        .iter()
                        .any(|f| f.share > 0.0 && technique_index(&f.technique) == Some(t))
                })
            };
            let resolved = programs.len() == d.file.build.programs.len();
            if resolved && homes.is_empty() {
                c.push(
                    "E3001",
                    &d.rel,
                    None,
                    "`build.programs` must name at least one dwelling".to_owned(),
                );
            } else if resolved && !homes.iter().any(|&h| founders_know(buildings[h].technique)) {
                c.push(
                    "E3001",
                    &d.rel,
                    None,
                    "`build.programs` must include a home its founders know how to build"
                        .to_owned(),
                );
            }
            let home = (resolved && !homes.is_empty()).then_some(programs);
            let provisions = &d.file.band.provisions_good;
            let good = good_index(provisions);
            match good.map(|g| &goods[g]) {
                None => missing(c, parsed, &d.rel, "band.provisions_good", provisions),
                Some(g) if g.purpose != GoodUse::Food => c.push(
                    "E3001",
                    &d.rel,
                    None,
                    format!("`band.provisions_good` must be a food; `{provisions}` is not"),
                ),
                Some(_) => {}
            }
            let mut founders = Vec::new();
            let mut known = true;
            for f in &d.file.knowledge.founders {
                match technique_index(&f.technique) {
                    Some(t) => founders.push((t, f.share)),
                    None => {
                        missing(c, parsed, &d.rel, "knowledge.founders", &f.technique);
                        known = false;
                    }
                }
            }
            match (names, good, crop, home) {
                (Some(n), Some(g), Some(crop), Some(home))
                    if known && goods[g].purpose == GoodUse::Food =>
                {
                    Some(PeopleProfile {
                        id: d.file.id.clone(),
                        pack: d.pack.clone(),
                        name: d.file.name.clone(),
                        description: d.file.description.clone(),
                        params: d.file.params(n.file.params(), g, crop, home, founders),
                    })
                }
                _ => None,
            }
        }
        _ => None,
    };
    let mut activities = Vec::new();
    for d in &parsed.activities {
        let resource = match (&d.file.resource, &land) {
            (None, _) => None,
            (Some(r), Some(l)) => match l.params.resource(r) {
                Some(i) => Some(i),
                None => {
                    c.push(
                        "E2006",
                        &d.rel,
                        None,
                        format!(
                            "`resource` refers to `{r}`, which the land profile `{}` does not \
                             define",
                            l.id
                        ),
                    );
                    continue;
                }
            },
            // Without a land profile, an error (E3004, or the land profile's own) is already
            // reported.
            (Some(_), None) => continue,
        };
        let recipe = match &d.file.recipe {
            None => None,
            Some(r) => match recipes.iter().position(|x| x.id == *r) {
                Some(i) => Some(i),
                None => {
                    missing(c, parsed, &d.rel, "recipe", r);
                    continue;
                }
            },
        };
        // What a `dig` activity digs: a good the land profile lays down deposits of.
        let digs = match &d.file.digs {
            None => None,
            Some(g) => match (good_index(g), &land) {
                (Some(i), Some(l)) if l.params.deposits.iter().any(|r| r.good == i) => Some(i),
                (Some(_), Some(_)) => {
                    c.push(
                        "E3001",
                        &d.rel,
                        None,
                        format!("`digs` names `{g}`, which the land profile lays no deposits of"),
                    );
                    continue;
                }
                // Without a land profile, its own error (E3004, or the profile's) is enough.
                (Some(_), None) => continue,
                (None, _) => {
                    missing(c, parsed, &d.rel, "digs", g);
                    continue;
                }
            },
        };
        // What a `pick` activity sorts out of a heap or a tip (ADR-0044 §2): only what lies there
        // whole, the ash of what burned or the scrap a tool names.
        let picks = match &d.file.picks {
            None => None,
            Some(g) => match good_index(g) {
                // A tool's scrap is resolved with the tools below, so it is read as authored here.
                Some(i)
                    if goods[i].id == civ_agents::make::ASH
                        || parsed
                            .goods
                            .iter()
                            .any(|d| d.file.scrap.as_ref().is_some_and(|x| x.good == *g)) =>
                {
                    Some(i)
                }
                Some(_) => {
                    c.push(
                        "E3001",
                        &d.rel,
                        None,
                        format!(
                            "`picks` names `{g}`, which no heap or tip holds: it is neither `{}` \
                             nor a tool's `[scrap]`",
                            civ_agents::make::ASH
                        ),
                    );
                    continue;
                }
                None => {
                    missing(c, parsed, &d.rel, "picks", g);
                    continue;
                }
            },
        };
        let mut tools = Vec::new();
        let mut ok = true;
        for t in &d.file.tools {
            match good_index(t).map(|g| (g, &goods[g])) {
                Some((g, def)) if def.tool.is_some() => tools.push(g),
                Some(_) => {
                    c.push(
                        "E3001",
                        &d.rel,
                        None,
                        format!("`tools` must name tools; `{t}` is not one"),
                    );
                    ok = false;
                }
                None => {
                    missing(c, parsed, &d.rel, "tools", t);
                    ok = false;
                }
            }
        }
        let technique = gate(c, parsed, &technique_index, &d.rel, &d.file.technique);
        if let (true, Ok(technique)) = (ok, technique) {
            activities.extend(d.file.def(resource, recipe, digs, picks, tools, technique));
        }
    }
    activities.sort_by(|a, b| a.id.cmp(&b.id));
    let activity_index = |id: &str| activities.iter().position(|a| a.id == id);
    // The wants a technique answers, by their place once compiled, which is by id
    // ([`resolve_effects`]).
    let mut want_ids: Vec<&str> = parsed.wants.iter().map(|d| d.file.id.as_str()).collect();
    want_ids.sort_unstable();
    let want_index = |id: &str| want_ids.iter().position(|w| *w == id);
    let mut techniques = Vec::new();
    for d in &parsed.techniques {
        let f = &d.file;
        let mut ok = true;
        if !f.domain.is_empty() && skill_index(&f.domain).is_none() {
            missing(c, parsed, &d.rel, "domain", &f.domain);
            ok = false;
        }
        for (field, id, found) in f
            .requires
            .iter()
            .flatten()
            .map(|t| ("requires", t, technique_index(t).is_some()))
            .chain(
                f.tried_in
                    .iter()
                    .map(|a| ("tried_in", a, activity_index(a).is_some())),
            )
            .chain(
                f.needs
                    .iter()
                    .map(|g| ("needs", g, good_index(g).is_some())),
            )
            .chain(
                f.needs_known
                    .iter()
                    .map(|g| ("needs_known", g, good_index(g).is_some())),
            )
            .chain(
                f.answers
                    .spoilage
                    .iter()
                    .map(|g| ("answers.spoilage", g, good_index(g).is_some())),
            )
            .chain(
                f.answers
                    .activities
                    .iter()
                    .map(|a| ("answers.activities", a, activity_index(a).is_some())),
            )
            .chain(
                f.answers
                    .goods
                    .iter()
                    .map(|g| ("answers.goods", g, good_index(g).is_some())),
            )
            .chain(
                f.answers
                    .wants
                    .iter()
                    .map(|w| ("answers.wants", w, want_index(w).is_some())),
            )
        {
            if !found {
                missing(c, parsed, &d.rel, field, id);
                ok = false;
            }
        }
        if ok {
            techniques.extend(f.def(
                &skill_index,
                &technique_index,
                &activity_index,
                &good_index,
                &want_index,
            ));
        }
    }
    techniques.sort_by(|a, b| a.id.cmp(&b.id));
    let mut values: Vec<_> = parsed.values.iter().map(|d| d.file.def()).collect();
    values.sort_by(|a, b| a.id.cmp(&b.id));
    let value_index = |id: &str| values.iter().position(|v| v.id == id);
    for d in &parsed.policies {
        for id in d.file.bears.keys() {
            if value_index(id).is_none() {
                missing(c, parsed, &d.rel, "bears", id);
            }
        }
        // A common store's levy medium is a money (M7d slice CE3b).
        if let Some(m) = &d.file.medium {
            match good_index(&m.good) {
                None => missing(c, parsed, &d.rel, "medium.good", &m.good),
                Some(g) if goods[g].money.is_none() => c.push(
                    "E3001",
                    &d.rel,
                    None,
                    format!(
                        "`medium.good` must name a money (a good with a `[money]` table); `{}` is \
                         not",
                        m.good
                    ),
                ),
                Some(_) => {}
            }
        }
        // A plan's fee names a good (M8c slice CU).
        if let Some(f) = d.file.plan.as_ref().and_then(|g| g.fee.as_ref())
            && good_index(&f.good).is_none()
        {
            missing(c, parsed, &d.rel, "plan.fee.good", &f.good);
        }
        // A plan's pay for fields names a good (M8c slice CU, fifth part).
        if let Some(f) = d.file.plan.as_ref().and_then(|g| g.pay.as_ref())
            && good_index(&f.good).is_none()
        {
            missing(c, parsed, &d.rel, "plan.pay.good", &f.good);
        }
        // A plan's ground rent names a food, owed as food is (M8c slice CU, third part).
        if let Some(f) = d.file.plan.as_ref().and_then(|g| g.rent.as_ref()) {
            match good_index(&f.good) {
                None => missing(c, parsed, &d.rel, "plan.rent.good", &f.good),
                Some(g) if goods[g].kcal_per_kg.is_nan() || goods[g].kcal_per_kg <= 0.0 => c.push(
                    "E3001",
                    &d.rel,
                    None,
                    format!(
                        "`plan.rent.good` must name a food (a good with `kcal_per_kg`); `{}` is \
                         not",
                        f.good
                    ),
                ),
                Some(_) => {}
            }
        }
        // Pay for common work names a money (M7d slice CE3a).
        if let Some(pay) = &d.file.pay {
            match good_index(&pay.good) {
                None => missing(c, parsed, &d.rel, "pay.good", &pay.good),
                Some(g) if goods[g].money.is_none() => c.push(
                    "E3001",
                    &d.rel,
                    None,
                    format!(
                        "`pay.good` must name a money (a good with a `[money]` table); `{}` is not",
                        pay.good
                    ),
                ),
                Some(_) => {}
            }
        }
        // A sewer's goods are content (ADR-0041 §1, §4).
        if let Some(s) = &d.file.sewer {
            for (field, ids) in [("sewer.walls", &s.walls), ("sewer.binders", &s.binders)] {
                for g in ids {
                    if good_index(g).is_none() {
                        missing(c, parsed, &d.rel, field, g);
                    }
                }
            }
            for (field, g) in [("sewer.tank", &s.tank), ("sewer.sludge", &s.sludge)] {
                if let Some(g) = g
                    && good_index(g).is_none()
                {
                    missing(c, parsed, &d.rel, field, g);
                }
            }
        }
        // A polity's notes are redeemed in a good that is not itself a money (M10d slice EJ).
        if let Some(r) = d.file.notes.as_ref().and_then(|n| n.redeem.as_ref()) {
            match good_index(r) {
                None => missing(c, parsed, &d.rel, "notes.redeem", r),
                Some(g) if goods[g].money.is_some() => c.push(
                    "E3001",
                    &d.rel,
                    None,
                    format!("`notes.redeem` must name a good that is not a money; `{r}` is one"),
                ),
                Some(_) => {}
            }
        }
        // A mint's recipe takes a weighed metal first and makes a coin first (M7d slice CE).
        if let Some(m) = &d.file.mint {
            match recipes.iter().find(|r| r.id == m.recipe) {
                None => missing(c, parsed, &d.rel, "mint.recipe", &m.recipe),
                Some(r) => {
                    let money = |g: Option<usize>| goods.get(g?)?.money.as_ref();
                    let metal = money(r.inputs.first().map(|i| i.0));
                    let coin = money(r.outputs.first().map(|o| o.0));
                    if !metal.is_some_and(|m| !m.coin) || !coin.is_some_and(|m| m.coin) {
                        c.push(
                            "E3001",
                            &d.rel,
                            None,
                            format!(
                                "`mint.recipe` must name a recipe whose first input is a metal \
                                 paid by weight and whose first output is a coin; `{}` is not",
                                m.recipe
                            ),
                        );
                    }
                }
            }
        }
        // The technique a rule's sponsor must know (M6b slice BH).
        if let Some(t) = d.file.rule.as_ref().and_then(|r| r.needs.as_deref())
            && technique_index(t).is_none()
        {
            missing(c, parsed, &d.rel, "rule.needs", t);
        }
        // A licence's (M10c slice EC, third part).
        if let Some(l) = d.file.licence.as_ref()
            && technique_index(&l.technique).is_none()
        {
            missing(c, parsed, &d.rel, "licence.technique", &l.technique);
        }
        // And what an office's holder must know (M10c slice EE, second part).
        if let Some(t) = d.file.holder_needs.as_deref()
            && technique_index(t).is_none()
        {
            missing(c, parsed, &d.rel, "holder_needs", t);
        }
        // And a plan's (M8c slice CT).
        if let Some(t) = d.file.plan.as_ref().and_then(|g| g.needs.as_deref())
            && technique_index(t).is_none()
        {
            missing(c, parsed, &d.rel, "plan.needs", t);
        }
        // The program a building raised in common is (M8d slice DC).
        if let Some(r) = d.file.raise.as_ref()
            && !buildings.iter().any(|b| b.id == r.program)
        {
            missing(c, parsed, &d.rel, "raise.program", &r.program);
        }
    }
    let mut policies: Vec<_> = parsed
        .policies
        .iter()
        .map(|d| {
            let mut def = d.file.def(&value_index, &technique_index);
            def.mint = d
                .file
                .mint_def(&|id| recipes.iter().position(|r| r.id == id));
            def.pay = d.file.pay_def(&good_index);
            def.medium = d.file.medium_def(&good_index);
            def.notes = d.file.notes_def(&good_index);
            def.sewer = d.file.sewer_def(&good_index);
            def.licence = d.file.licence.as_ref().and_then(|l| {
                Some(civ_agents::polity::LicenceDef {
                    technique: technique_index(&l.technique)?,
                    what: parsed
                        .techniques
                        .iter()
                        .find(|t| t.file.id == l.technique)?
                        .file
                        .name
                        .to_lowercase(),
                })
            });
            def.raise = d.file.raise.as_ref().and_then(|r| {
                Some(civ_agents::polity::RaiseDef {
                    program: buildings.iter().position(|b| b.id == r.program)?,
                })
            });
            if let Some(plan) = def.plan.as_mut() {
                plan.fee = d.file.plan_fee(&good_index);
                plan.rent = d.file.plan_rent(&good_index);
                plan.pay = d.file.plan_pay(&good_index);
            }
            def
        })
        .collect();
    policies.sort_by(|a, b| a.id.cmp(&b.id));
    let policy_index = |id: &str| policies.iter().position(|p| p.id == id);
    for d in &parsed.ideologies {
        for id in d.file.commitments.keys() {
            if value_index(id).is_none() {
                missing(c, parsed, &d.rel, "commitments", id);
            }
        }
        for id in &d.file.program {
            if policy_index(id).is_none() {
                missing(c, parsed, &d.rel, "program", id);
            }
        }
    }
    let mut ideologies: Vec<_> = parsed
        .ideologies
        .iter()
        .map(|d| d.file.def(&value_index, &policy_index))
        .collect();
    ideologies.sort_by(|a, b| a.id.cmp(&b.id));
    let mut norms: Vec<_> = parsed.norms.iter().map(|d| d.file.def()).collect();
    norms.sort_by(|a, b| a.id.cmp(&b.id));
    // Bridge systems (M5c slice AW): their members' good must have timber strengths.
    let mut bridges = Vec::new();
    for d in &parsed.bridges {
        let good = good_index(&d.file.good);
        match good {
            None => missing(c, parsed, &d.rel, "good", &d.file.good),
            Some(g) if goods[g].timber.is_none() => c.push(
                "E3001",
                &d.rel,
                None,
                format!(
                    "`good` must name a good with timber strengths; `{}` has none",
                    d.file.good
                ),
            ),
            Some(_) => {}
        }
        let technique = if d.file.technique.is_empty() {
            Some(None)
        } else {
            let t = technique_index(&d.file.technique);
            if t.is_none() {
                missing(c, parsed, &d.rel, "technique", &d.file.technique);
            }
            t.map(Some)
        };
        let skill = if d.file.skill.is_empty() {
            Some(None)
        } else {
            let k = skill_index(&d.file.skill);
            if k.is_none() {
                missing(c, parsed, &d.rel, "skill", &d.file.skill);
            }
            k.map(Some)
        };
        if let (Some(g), Some(t), Some(k)) = (good, technique, skill)
            && goods[g].timber.is_some()
        {
            bridges.push(d.file.def(g, t, k));
        }
    }
    bridges.sort_by(|a, b| a.id.cmp(&b.id));
    // Vehicles (M8b slice CO): a known mode, a good to make one of, and a tool that is one.
    let mut vehicles = Vec::new();
    for d in &parsed.vehicles {
        let good = good_index(&d.file.good);
        if good.is_none() {
            missing(c, parsed, &d.rel, "good", &d.file.good);
        }
        let resolve =
            |c: &mut Collector, what: &str, id: &str, index: &dyn Fn(&str) -> Option<usize>| {
                if id.is_empty() {
                    Some(None)
                } else {
                    let i = index(id);
                    if i.is_none() {
                        missing(c, parsed, &d.rel, what, id);
                    }
                    i.map(Some)
                }
            };
        let technique = resolve(c, "technique", &d.file.technique, &technique_index);
        let skill = resolve(c, "skill", &d.file.skill, &skill_index);
        let tool = resolve(c, "tool", &d.file.tool, &good_index);
        // An engine's fuel must be a good burned for heat (content API 170).
        let fuel = match &d.file.engine {
            None => Some(None),
            Some(e) => {
                let f = resolve(c, "engine.fuel", &e.fuel, &good_index);
                if let Some(Some(g)) = f
                    && goods[g].fuel.is_none()
                {
                    c.push(
                        "E3001",
                        &d.rel,
                        None,
                        format!(
                            "`engine.fuel` must name a good with `[fuel]`; `{}` has none",
                            e.fuel
                        ),
                    );
                    None
                } else {
                    f
                }
            }
        };
        if let Some(Some(t)) = tool
            && goods[t].tool.is_none()
        {
            c.push(
                "E3001",
                &d.rel,
                None,
                format!(
                    "`tool` must name a good with `[tool]`; `{}` has none",
                    d.file.tool
                ),
            );
        }
        if let (Some(mode), Some(g), Some(t), Some(k), Some(tool), Some(fuel)) =
            (d.file.mode(), good, technique, skill, tool, fuel)
            && tool.is_none_or(|t| goods[t].tool.is_some())
        {
            vehicles.push(d.file.def(mode, g, t, k, tool, fuel));
        }
    }
    vehicles.sort_by(|a, b| a.id.cmp(&b.id));
    // Well systems (M6a slice AY, step three).
    let mut wells = Vec::new();
    for d in &parsed.wells {
        let technique = if d.file.technique.is_empty() {
            Some(None)
        } else {
            let t = technique_index(&d.file.technique);
            if t.is_none() {
                missing(c, parsed, &d.rel, "technique", &d.file.technique);
            }
            t.map(Some)
        };
        let skill = if d.file.skill.is_empty() {
            Some(None)
        } else {
            let k = skill_index(&d.file.skill);
            if k.is_none() {
                missing(c, parsed, &d.rel, "skill", &d.file.skill);
            }
            k.map(Some)
        };
        if let (Some(t), Some(k)) = (technique, skill) {
            wells.push(d.file.def(t, k));
        }
    }
    wells.sort_by(|a, b| a.id.cmp(&b.id));
    // Diseases (M6a slice AZ): their problems are reported as each file is read; a treatment's
    // technique is found here.
    let mut diseases = Vec::new();
    for d in &parsed.diseases {
        for t in &d.file.treatment {
            if technique_index(&t.technique).is_none() {
                missing(c, parsed, &d.rel, "technique", &t.technique);
            }
        }
        // And the technique that gives it on purpose (M10c slice ED).
        if let Some(i) = &d.file.inoculation
            && technique_index(&i.technique).is_none()
        {
            missing(c, parsed, &d.rel, "inoculation.technique", &i.technique);
        }
        // And how it is vaccinated against (M10c slice ED, third part).
        if let Some(v) = &d.file.vaccination {
            if technique_index(&v.technique).is_none() {
                missing(c, parsed, &d.rel, "vaccination.technique", &v.technique);
            }
            if good_index(&v.good).is_none() {
                missing(c, parsed, &d.rel, "vaccination.good", &v.good);
            }
        }
        if let Some(def) = d.file.def(technique_index, good_index) {
            diseases.push(def);
        }
    }
    diseases.sort_by(|a, b| a.id.cmp(&b.id));
    // A coin's metal and the technique that assays it (M7d slice CE4a).
    let mut resolved: Vec<(usize, Option<usize>, Option<usize>)> = Vec::new();
    for d in &parsed.goods {
        let Some(m) = &d.file.money else {
            continue;
        };
        let Some(g) = good_index(&d.file.id) else {
            continue;
        };
        let metal = m.metal.as_deref().and_then(|id| {
            let i = good_index(id);
            if i.is_none() {
                missing(c, parsed, &d.rel, "money.metal", id);
            }
            i
        });
        let assay = m.assay.as_deref().and_then(|id| {
            let i = technique_index(id);
            if i.is_none() {
                missing(c, parsed, &d.rel, "money.assay", id);
            }
            i
        });
        resolved.push((g, metal, assay));
    }
    // The technique a fuel asks of the hearths that burn it (M10a slice DS).
    let mut fuels: Vec<(usize, Option<usize>)> = Vec::new();
    for d in &parsed.goods {
        let Some(id) = d.file.fuel.as_ref().and_then(|f| f.technique.as_deref()) else {
            continue;
        };
        let t = technique_index(id);
        if t.is_none() {
            missing(c, parsed, &d.rel, "fuel.technique", id);
        }
        if let Some(g) = good_index(&d.file.id) {
            fuels.push((g, t));
        }
    }
    // The fuel a lamp burns (M10b slice DU).
    let mut lamps: Vec<(usize, Option<usize>)> = Vec::new();
    for d in &parsed.goods {
        let Some(id) = d.file.light.as_ref().map(|l| l.fuel.as_str()) else {
            continue;
        };
        let f = good_index(id);
        if f.is_none() {
            missing(c, parsed, &d.rel, "light.fuel", id);
        }
        if let Some(g) = good_index(&d.file.id) {
            lamps.push((g, f));
        }
    }
    // The one fuel an engine burns (M11b, first part).
    let mut engines: Vec<(usize, Option<usize>)> = Vec::new();
    for d in &parsed.goods {
        let Some(id) = d.file.power.as_ref().and_then(|w| w.fuel.as_deref()) else {
            continue;
        };
        let f = good_index(id);
        if f.is_none() {
            missing(c, parsed, &d.rel, "power.fuel", id);
        }
        if let Some(g) = good_index(&d.file.id) {
            engines.push((g, f));
        }
    }
    // The good a holder keeps (M10b slice DY).
    let mut holders: Vec<(usize, Option<usize>)> = Vec::new();
    for d in &parsed.goods {
        let Some(id) = d.file.holder.as_ref().map(|h| h.good.as_str()) else {
            continue;
        };
        let held = good_index(id);
        if held.is_none() {
            missing(c, parsed, &d.rel, "holder.good", id);
        }
        if let Some(g) = good_index(&d.file.id) {
            holders.push((g, held));
        }
    }
    // What a tool leaves as it wears away (ADR-0044 §1): a good that is not a tool.
    let mut scraps: Vec<(usize, usize, f64)> = Vec::new();
    for d in &parsed.goods {
        let Some(x) = d.file.scrap.as_ref() else {
            continue;
        };
        match good_index(&x.good) {
            None => missing(c, parsed, &d.rel, "scrap.good", &x.good),
            Some(left) if goods[left].tool.is_some() => c.push(
                "E3001",
                &d.rel,
                None,
                format!(
                    "`scrap.good` must name a good that is not a tool; `{}` is one",
                    x.good
                ),
            ),
            Some(left) => {
                if let Some(g) = good_index(&d.file.id) {
                    scraps.push((g, left, x.kg));
                }
            }
        }
    }
    for (g, left, kg) in scraps {
        if let Some(t) = goods[g].tool.as_mut() {
            t.scrap = Some((left, kg));
        }
    }
    for (g, metal, assay) in resolved {
        if let Some(m) = goods[g].money.as_mut() {
            m.metal = metal;
            m.assay = assay;
        }
    }
    for (g, t) in fuels {
        if let Some(f) = goods[g].fuel.as_mut() {
            f.technique = t;
        }
    }
    for (g, f) in lamps {
        if let Some(l) = goods[g].light.as_mut() {
            l.fuel = f;
        }
    }
    for (g, f) in engines {
        if let Some(w) = goods[g].power.as_mut() {
            w.fuel = f;
        }
    }
    for (g, held) in holders {
        if let Some(h) = goods[g].holder.as_mut() {
            h.good = held;
        }
    }
    let effects = resolve_effects(c, parsed, &goods, &crops, &activities, &skills, &techniques);
    let catalog = Catalog {
        activities,
        goods,
        crops,
        buildings,
        recipes,
        skills,
        regimes,
        techniques,
        policies,
        norms,
        values,
        ideologies,
        bridges,
        vehicles,
        wells,
        diseases,
        effects,
    };
    knowledge_problems(c, parsed, &catalog, land.as_ref());
    (people, land, catalog)
}

/// Compiles the wants, and what goods do (slice B02): each effect's target found by its verb
/// (E2006), a verb the kernel does not read refused (E3012), and each good's `look` and `field`.
fn resolve_effects(
    c: &mut Collector,
    parsed: &Parsed,
    goods: &[civ_agents::params::GoodDef],
    crops: &[civ_land::CropParams],
    activities: &[civ_agents::params::ActivityDef],
    skills: &[civ_agents::params::SkillDef],
    techniques: &[civ_agents::params::TechniqueDef],
) -> Effects {
    let mut out = Effects::default();
    let technique_index = |id: &str| techniques.iter().position(|t| t.id == id);
    for d in &parsed.wants {
        for t in &d.file.needs {
            if technique_index(t).is_none() {
                missing(c, parsed, &d.rel, "needs", t);
            }
        }
        out.wants.extend(d.file.def(&technique_index));
    }
    out.wants.sort_by(|a, b| a.id.cmp(&b.id));
    for d in &parsed.goods {
        let Some(good) = goods.iter().position(|g| g.id == d.file.id) else {
            continue;
        };
        if let Some(l) = &d.file.look {
            out.looks.push((good, l.clone()));
        }
        if let Some(f) = d.file.field {
            out.fields.push((good, f));
        }
        for e in &d.file.effect {
            // An unknown verb is reported with the file's own problems.
            let Some(verb) = Verb::from_name(&e.verb) else {
                continue;
            };
            if !parsed.live.contains(&verb) {
                c.push(
                    "E3012",
                    &d.rel,
                    None,
                    format!(
                        "the kernel does not read the effect `{}` yet, so the good would do \
                         nothing by it (read now: {})",
                        e.verb,
                        if parsed.live.is_empty() {
                            "none".to_owned()
                        } else {
                            parsed
                                .live
                                .iter()
                                .map(|v| v.name())
                                .collect::<Vec<_>>()
                                .join(", ")
                        }
                    ),
                );
            }
            let id = e.target.as_str();
            let target = match verb {
                _ if id.is_empty() => Some(Target::Any),
                Verb::Serve => out.want_index(id).map(Target::Want),
                Verb::Work | Verb::Hands => activities
                    .iter()
                    .position(|a| a.id == id)
                    .map(Target::Activity),
                Verb::Season | Verb::Soil => {
                    crops.iter().position(|x| x.id == id).map(Target::Crop)
                }
                Verb::Know => skills.iter().position(|k| k.id == id).map(Target::Skill),
                Verb::Health => Some(Target::Risk(id.to_owned())),
                Verb::Tell | Verb::Drive => Some(Target::Any),
            };
            match target {
                None => missing(c, parsed, &d.rel, "effect.target", id),
                Some(target) => out.goods.push(GoodEffect {
                    good,
                    verb,
                    target,
                    amount: e.amount,
                    quality: e.quality,
                }),
            }
        }
    }
    // By good; each good's own in the order it lists them (the sort is stable).
    out.goods.sort_by_key(|e| e.good);
    out.looks.sort_by_key(|x| x.0);
    out.fields.sort_by_key(|x| x.0);
    out
}

/// Resolves the technique a piece of work names: `Ok(None)` for `""`, and an error (reported,
/// E2006) for an id nothing defines.
fn gate(
    c: &mut Collector,
    parsed: &Parsed,
    technique_index: &dyn Fn(&str) -> Option<usize>,
    rel: &str,
    id: &str,
) -> Result<Option<usize>, ()> {
    if id.is_empty() {
        return Ok(None);
    }
    match technique_index(id) {
        Some(t) => Ok(Some(t)),
        None => {
            missing(c, parsed, rel, "technique", id);
            Err(())
        }
    }
}

/// Compiles the starts (brief `start-technology.md`): each technique must exist, gate work founders
/// can do (a knowing age), and not be one the people profile already gives founders, nor be named
/// twice (E2006, E3001). A skill must exist, be one the people profile gives founders no level of
/// (so no default founder's level moves), and be the domain of one of the start's techniques: a
/// start gives the skill of the work it brings, never a skill on its own. A crop must exist, be
/// other than the grain the people profile lives by, be food, and bring back more than its seed
/// at the share of a harvest people plan by (slice B20c). An `[equipped]` table is read by
/// [`resolve_equipped`].
fn resolve_starts(
    c: &mut Collector,
    parsed: &Parsed,
    catalog: &Catalog,
    people: Option<&PeopleProfile>,
) -> Vec<StartDef> {
    let profile: Vec<usize> = people
        .map(|p| {
            p.params
                .knowledge
                .founders
                .iter()
                .filter(|&&(_, share)| share > 0.0)
                .map(|&(t, _)| t)
                .collect()
        })
        .unwrap_or_default();
    let grown_at = people.map_or(15.0, |p| p.params.family.independent_age);
    let mut starts = Vec::new();
    for d in &parsed.starts {
        let mut ok = true;
        let mut founders: Vec<(usize, f64)> = Vec::new();
        for f in &d.file.founders {
            let Some(t) = catalog.technique_index(&f.technique) else {
                missing(c, parsed, &d.rel, "founders", &f.technique);
                ok = false;
                continue;
            };
            let problem = if profile.contains(&t) {
                Some("the people profile already gives founders it")
            } else if founders.iter().any(|&(x, _)| x == t) {
                Some("it is named twice")
            } else if civ_agents::knowledge::knowing_age(catalog, t, grown_at).is_none() {
                Some("it gates no work a founder could do")
            } else {
                None
            };
            if let Some(why) = problem {
                c.push(
                    "E3001",
                    &d.rel,
                    None,
                    format!("`founders` names `{}`: {why}", f.technique),
                );
                ok = false;
                continue;
            }
            founders.push((t, f.share));
        }
        let mut skills: Vec<(usize, [f64; 2])> = Vec::new();
        for s in &d.file.skills {
            let Some(k) = catalog.skill_index(&s.skill) else {
                missing(c, parsed, &d.rel, "skills", &s.skill);
                ok = false;
                continue;
            };
            let problem = if catalog.skills[k].founder_level[1] > 0.0 {
                Some("the people profile's founders already bring a level of it")
            } else if skills.iter().any(|&(x, _)| x == k) {
                Some("it is named twice")
            } else if !founders
                .iter()
                .any(|&(t, _)| catalog.techniques[t].domain == Some(k))
            {
                Some("none of the start's techniques is its work")
            } else {
                None
            };
            if let Some(why) = problem {
                c.push(
                    "E3001",
                    &d.rel,
                    None,
                    format!("`skills` names `{}`: {why}", s.skill),
                );
                ok = false;
                continue;
            }
            skills.push((k, s.founder_level));
        }
        let farm = people.map(|p| &p.params.farm);
        let mut crops: Vec<SecondCrop> = Vec::new();
        for s in &d.file.crops {
            let Some(ci) = catalog.crops.iter().position(|x| x.id == s.crop) else {
                missing(c, parsed, &d.rel, "crops", &s.crop);
                ok = false;
                continue;
            };
            let crop = &catalog.crops[ci];
            let food = catalog
                .goods
                .get(crop.good)
                .is_some_and(|g| g.purpose == GoodUse::Food && g.kcal_per_kg > 0.0);
            let planned = crop.yield_kg_per_ha * farm.map_or(1.0, |f| f.plan_yield_share);
            let problem = if farm.is_some_and(|f| f.crop == ci) {
                Some("it is the grain the people profile's people live by")
            } else if crops.iter().any(|x| x.crop == ci) {
                Some("it is named twice")
            } else if !food {
                Some("nobody eats what it gives")
            } else if planned <= crop.seed_kg_per_ha {
                Some("in the harvest people plan by, it does not bring back its seed")
            } else {
                None
            };
            if let Some(why) = problem {
                c.push(
                    "E3001",
                    &d.rel,
                    None,
                    format!("`crops` names `{}`: {why}", s.crop),
                );
                ok = false;
                continue;
            }
            crops.push(SecondCrop {
                crop: ci,
                share: s.share,
            });
        }
        let given = |t: usize| profile.contains(&t) || founders.iter().any(|&(x, _)| x == t);
        let equipped = d
            .file
            .equipped
            .as_ref()
            .map(|e| resolve_equipped(c, parsed, &d.rel, e, (catalog, people), &given));
        if ok && equipped.as_ref().is_none_or(Option::is_some) {
            starts.push(StartDef {
                id: d.file.id.clone(),
                name: d.file.name.clone(),
                description: d.file.description.clone(),
                founders,
                skills,
                crops,
                equipped: equipped.flatten(),
            });
        }
    }
    starts.sort_by(|a, b| a.id.cmp(&b.id));
    starts
}

/// Compiles a scenario's `[equipped]` table (slice B10): everything it gives must exist (E2006) and
/// be what the kernel can stand and the people of the start could make or work themselves, `given`
/// saying which techniques they bring (E3001). A building must be a home of the people profile's; a
/// machine a wheel in falling water that one household keeps and its neighbours may grind at; a
/// store food that is eaten as it is or that something they know makes food of. In all, the food is
/// no more than any founders bring: a scenario is another start, never a richer one. `None` where
/// anything is refused.
fn resolve_equipped(
    c: &mut Collector,
    parsed: &Parsed,
    rel: &str,
    file: &start::EquippedFile,
    (catalog, people): (&Catalog, Option<&PeopleProfile>),
    given: &dyn Fn(usize) -> bool,
) -> Option<Equipped> {
    let mut ok = true;
    let refuse = |c: &mut Collector, field: &str, id: &str, why: &str| {
        let message = format!("`equipped.{field}` names `{id}`: {why}");
        c.push("E3001", rel, None, message);
    };
    let known = |t: Option<usize>| t.is_none_or(given);
    let mut buildings: Vec<(usize, Bands)> = Vec::new();
    for b in &file.buildings {
        let Some(i) = catalog.building_index(&b.program) else {
            missing(c, parsed, rel, "equipped.buildings", &b.program);
            ok = false;
            continue;
        };
        let def = &catalog.buildings[i];
        let built = people.is_none_or(|p| p.params.build.programs.contains(&i));
        let why = if buildings.iter().any(|(x, _)| *x == i) {
            "it is named twice"
        } else if def.use_ != civ_land::PlotUse::Dwelling || def.when.to_let || !built {
            "only homes the people profile's people build can stand on the first day"
        } else if !known(def.technique) {
            "nobody the start brings knows how to build it"
        } else {
            buildings.push((i, Bands(b.bands.clone())));
            continue;
        };
        refuse(c, "buildings", &b.program, why);
        ok = false;
    }
    let good = |id: &str| catalog.goods.iter().position(|g| g.id == id);
    let mills = civ_agents::population::household_mills(catalog);
    let mut machines: Vec<(usize, Bands)> = Vec::new();
    for m in &file.machines {
        let Some(g) = good(&m.good) else {
            missing(c, parsed, rel, "equipped.machines", &m.good);
            ok = false;
            continue;
        };
        let mut ways = mills.iter().filter(|(_, wheel)| *wheel == g).peekable();
        let why = if machines.iter().any(|(x, _)| *x == g) {
            "it is named twice"
        } else if ways.peek().is_none() {
            "only a household's mill turned by falling water can be set on the first day"
        } else if !ways.any(|&(r, _)| known(catalog.recipes[r].technique)) {
            "nobody the start brings knows how to work it"
        } else {
            machines.push((g, Bands(m.bands.clone())));
            continue;
        };
        refuse(c, "machines", &m.good, why);
        ok = false;
    }
    let kcal = |g: usize| catalog.goods.get(g).map_or(0.0, |x| x.kcal_per_kg);
    let mut stores: Vec<(usize, f64, Bands)> = Vec::new();
    for s in &file.stores {
        let Some(g) = good(&s.good) else {
            missing(c, parsed, rel, "equipped.stores", &s.good);
            ok = false;
            continue;
        };
        let eaten = catalog.goods[g].eaten != civ_agents::params::Eaten::Never;
        let makes_food = catalog.recipes.iter().any(|r| {
            known(r.technique)
                && r.inputs.iter().any(|i| i.0 == g)
                && r.outputs.iter().any(|o| kcal(o.0) > 0.0)
        });
        let why = if stores.iter().any(|(x, _, _)| *x == g) {
            "it is named twice"
        } else if people.is_some_and(|p| p.params.band.provisions_good == g) {
            "`equipped.provisions_days` says how much of that they bring"
        } else if kcal(g) <= 0.0 {
            "it is not food"
        } else if !(eaten || makes_food) {
            "nobody the start brings knows how to make food of it"
        } else {
            stores.push((g, s.days, Bands(s.bands.clone())));
            continue;
        };
        refuse(c, "stores", &s.good, why);
        ok = false;
    }
    if let Some(p) = people {
        let most = p.params.band.provisions_days;
        let ready = file.provisions_days.unwrap_or(most);
        let days = ready + file.stores.iter().map(|s| s.days).sum::<f64>();
        if days > most + 1e-9 {
            c.push(
                "E3001",
                rel,
                None,
                format!(
                    "`equipped` brings {days} days of food in all, and founders bring {most}: a \
                     store takes the place of ready food (`equipped.provisions_days`)"
                ),
            );
            ok = false;
        }
    }
    ok.then_some(Equipped {
        bands: file.bands,
        provisions_days: file.provisions_days,
        buildings,
        machines,
        stores,
    })
}

/// Compiles the cultures (brief `culture-priors.md`): each value, norm and ideology must exist
/// (E2006); an offset may move a mean by at most half its spread within a group, and a share may
/// differ from the ideology's `founders` by at most half the spread of holding it among founders
/// (`sqrt(p (1 - p))`), and must differ from it (E3001), so groups always overlap (research 04-03
/// §3.3) and nothing a culture names is silently without effect.
fn resolve_cultures(c: &mut Collector, parsed: &Parsed, catalog: &Catalog) -> Vec<CultureDef> {
    use civ_agents::culture::{Prior, largest_offset, largest_share_change};
    // A margin for the decimal figures authors write at the bound (0.25 against 0.1's 0.15).
    const SLACK: f64 = 1e-9;
    let mut cultures = Vec::new();
    for d in &parsed.cultures {
        let mut ok = true;
        let mut prior = Prior::default();
        let refuse = |c: &mut Collector, field: &str, id: &str, why: String| {
            c.push(
                "E3001",
                &d.rel,
                None,
                format!("`{field}` names `{id}`: {why}"),
            );
        };
        for (id, &offset) in &d.file.values {
            let Some(k) = catalog.values.iter().position(|v| &v.id == id) else {
                missing(c, parsed, &d.rel, "values", id);
                ok = false;
                continue;
            };
            let most = largest_offset(catalog.values[k].sd);
            if offset.abs() > most + SLACK {
                refuse(
                    c,
                    "values",
                    id,
                    format!(
                        "an offset of {offset} is beyond half its spread ({most}), so groups would \
                         differ more than people within one"
                    ),
                );
                ok = false;
                continue;
            }
            prior.values.push((k as u16, offset));
        }
        for (id, &offset) in &d.file.norms {
            let Some(k) = catalog.norms.iter().position(|n| &n.id == id) else {
                missing(c, parsed, &d.rel, "norms", id);
                ok = false;
                continue;
            };
            let most = largest_offset(catalog.norms[k].endorse_sd);
            if offset.abs() > most + SLACK {
                refuse(
                    c,
                    "norms",
                    id,
                    format!(
                        "an offset of {offset} is beyond half its endorsement's spread ({most}), \
                         so groups would differ more than people within one"
                    ),
                );
                ok = false;
                continue;
            }
            prior.norms.push((k as u16, offset));
        }
        for (id, &share) in &d.file.ideologies {
            let Some(k) = catalog.ideologies.iter().position(|i| &i.id == id) else {
                missing(c, parsed, &d.rel, "ideologies", id);
                ok = false;
                continue;
            };
            let founders = catalog.ideologies[k].founders;
            let most = largest_share_change(founders);
            let problem = if (share - founders).abs() > most + SLACK {
                Some(format!(
                    "a share of {share} is farther than {most} from its founders' {founders}, half \
                     the spread of holding it, so groups would differ more than people within one"
                ))
            } else if (share - founders).abs() <= SLACK {
                Some(format!(
                    "a share of {share} is its founders' own, and shifts nothing"
                ))
            } else {
                None
            };
            if let Some(why) = problem {
                refuse(c, "ideologies", id, why);
                ok = false;
                continue;
            }
            prior.ideologies.push((k as u16, share));
        }
        if ok {
            prior.values.sort_by_key(|x| x.0);
            prior.norms.sort_by_key(|x| x.0);
            prior.ideologies.sort_by_key(|x| x.0);
            cultures.push(CultureDef {
                id: d.file.id.clone(),
                name: d.file.name.clone(),
                description: d.file.description.clone(),
                prior,
            });
        }
    }
    cultures.sort_by(|a, b| a.id.cmp(&b.id));
    cultures
}

/// The checks across techniques and recipes (ADR-0008 §1; research 07-03 §6): every technique
/// gates some work (E3005), prerequisites form no cycle (E3006), and every recipe can be worked
/// from goods the world provides: gathered, harvested, dug from its deposits, or made by recipes
/// that can themselves be worked (E3007, the bootstrap test).
fn knowledge_problems(
    c: &mut Collector,
    parsed: &Parsed,
    catalog: &Catalog,
    land: Option<&LandProfile>,
) {
    let rel_of = |id: &str| {
        parsed
            .techniques
            .iter()
            .find(|d| d.file.id == id)
            .map_or_else(String::new, |d| d.rel.clone())
    };
    // Work names techniques by their place among every technique read; when one of them did not
    // compile (it has said why, or failed with what it needed), those places no longer match the
    // catalog's, and nothing below could be judged.
    if catalog.techniques.len() != parsed.techniques.len() {
        return;
    }
    // People and saves refer to techniques by a 16-bit index.
    if catalog.techniques.len() > usize::from(u16::MAX) {
        c.push(
            "E3001",
            &rel_of(&catalog.techniques[usize::from(u16::MAX)].id),
            None,
            format!(
                "at most {} techniques (got {})",
                u16::MAX,
                catalog.techniques.len()
            ),
        );
    }
    let mut gated: Vec<bool> = catalog
        .techniques
        .iter()
        .enumerate()
        .map(|(t, def)| {
            catalog.activities.iter().any(|a| a.technique == Some(t))
            || catalog.recipes.iter().any(|r| r.technique == Some(t))
            || catalog
                .buildings
                .iter()
                .any(|b| b.technique == Some(t) || b.systems.contains(&Some(t)))
            || catalog.bridges.iter().any(|b| b.technique == Some(t))
            || catalog.vehicles.iter().any(|v| v.technique == Some(t))
            || catalog.wells.iter().any(|w| w.technique == Some(t))
            // Or a law its sponsor must know it to put forward (M8c slice CT).
            || catalog.policies.iter().any(|p| {
                p.plan.as_ref().is_some_and(|g| g.needs == Some(t))
                    || p.rule.as_ref().is_some_and(|r| r.needs == Some(t))
            })
            || parsed
                .diseases
                .iter()
                .flat_map(|d| &d.file.treatment)
                .any(|x| x.technique == def.id)
            // Or the disease it gives on purpose (M10c slice ED).
            || parsed
                .diseases
                .iter()
                .filter_map(|d| d.file.inoculation.as_ref())
                .any(|x| x.technique == def.id)
            // Or the deaths in childbirth it prevents at a birth its knower attends (M10c slice
            // EA).
            || def.birth.iter().any(|&e| e > 0.0)
            // Or the births a couple who know it can put off (slice B13a).
            || def.spares_births > 0.0
        })
        .collect();
    // Or a technique that gates work needs it first (M10c slice EC: reckoning before reading).
    loop {
        let mut more = false;
        for t in 0..gated.len() {
            if gated[t] {
                for &u in catalog.techniques[t].requires.iter().flatten() {
                    if u < gated.len() && !gated[u] {
                        gated[u] = true;
                        more = true;
                    }
                }
            }
        }
        if !more {
            break;
        }
    }
    for (t, def) in catalog.techniques.iter().enumerate() {
        if !gated[t] {
            c.push(
                "E3005",
                &rel_of(&def.id),
                None,
                format!(
                    "technique `{}` gates no work: no recipe, activity, building program, bridge, vehicle or well system names it, nor any disease as a treatment, nor any law as what its sponsor must know, nor does it prevent deaths in childbirth or let a couple put off a birth, nor does a technique that does need it",
                    def.id
                ),
            );
        }
    }
    // What gets better with practice is the work of recipes (slice B14a): said of a technique no
    // recipe names, it would do nothing, and nobody would hear of it.
    for (t, def) in catalog.techniques.iter().enumerate() {
        if def.better.is_some() && !catalog.recipes.iter().any(|r| r.technique == Some(t)) {
            c.push(
                "E3001",
                &rel_of(&def.id),
                None,
                format!(
                    "`better` is how the work of recipes gets better with practice, and no recipe names `{}`",
                    def.id
                ),
            );
        }
    }
    // Depth-first search for a cycle through any route's prerequisites.
    let n = catalog.techniques.len();
    let mut state = vec![0u8; n]; // 0 unseen, 1 on the path, 2 done
    fn visit(t: usize, techniques: &[civ_agents::params::TechniqueDef], state: &mut [u8]) -> bool {
        match state[t] {
            1 => return true,
            2 => return false,
            _ => {}
        }
        state[t] = 1;
        for &u in techniques[t].requires.iter().flatten() {
            if u < techniques.len() && visit(u, techniques, state) {
                return true;
            }
        }
        state[t] = 2;
        false
    }
    for t in 0..n {
        if state[t] == 0 && visit(t, &catalog.techniques, &mut state) {
            let def = &catalog.techniques[t];
            c.push(
                "E3006",
                &rel_of(&def.id),
                None,
                format!("the prerequisites of `{}` lead back to it", def.id),
            );
            break;
        }
    }
    // Goods the world renews, to a fixpoint through the recipes.
    let mut renewed = vec![false; catalog.goods.len()];
    fn mark(g: usize, renewed: &mut [bool]) {
        if let Some(r) = renewed.get_mut(g) {
            *r = true;
        }
    }
    if let Some(l) = land {
        for r in &l.params.resources {
            mark(r.good, &mut renewed);
        }
    }
    // Goods dug from the deposits the land profile lays down: finite, but in the ground of every
    // world it makes (a `dig` activity names only such a good).
    for a in &catalog.activities {
        if let Some(g) = a.digs {
            mark(g, &mut renewed);
        }
    }
    for crop in &catalog.crops {
        mark(crop.good, &mut renewed);
        mark(crop.seed_good, &mut renewed);
        if let Some((g, _)) = crop.straw {
            mark(g, &mut renewed);
        }
    }
    let workable = |r: &civ_agents::params::RecipeDef, renewed: &[bool]| {
        r.inputs
            .iter()
            .chain(&r.session_inputs)
            .map(|&(g, _)| g)
            .chain(r.tools.iter().copied())
            .all(|g| renewed.get(g).copied().unwrap_or(false))
    };
    loop {
        let mut changed = false;
        for r in &catalog.recipes {
            if workable(r, &renewed) {
                for &(g, _) in &r.outputs {
                    if !renewed.get(g).copied().unwrap_or(true) {
                        mark(g, &mut renewed);
                        changed = true;
                    }
                }
            }
        }
        // The ash of a fuel the world provides, left on a heap or in a works' store as it burns
        // (ADR-0038 §2), which a heap or a tip gives up to picking (ADR-0044 §2).
        if let Some(a) = catalog
            .goods
            .iter()
            .position(|d| d.id == civ_agents::make::ASH)
            && !renewed.get(a).copied().unwrap_or(true)
            && catalog.goods.iter().enumerate().any(|(g, d)| {
                d.fuel.is_some_and(|f| f.ash_share > 0.0)
                    && renewed.get(g).copied().unwrap_or(false)
            })
        {
            mark(a, &mut renewed);
            changed = true;
        }
        // What a tool the world provides leaves as it wears away (ADR-0044 §1).
        for (g, def) in catalog.goods.iter().enumerate() {
            if let Some((left, _)) = def.tool.as_ref().and_then(|t| t.scrap)
                && renewed.get(g).copied().unwrap_or(false)
                && !renewed.get(left).copied().unwrap_or(true)
            {
                mark(left, &mut renewed);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    if land.is_none() {
        return; // The land profile's own error is enough.
    }
    for r in &catalog.recipes {
        if !workable(r, &renewed) {
            let rel = parsed
                .recipes
                .iter()
                .find(|d| d.file.id == r.id)
                .map_or_else(String::new, |d| d.rel.clone());
            c.push(
                "E3007",
                &rel,
                None,
                format!(
                    "recipe `{}` can never be worked: an input or tool comes only from recipes that need it",
                    r.id
                ),
            );
        }
    }
}

/// `(id, parsed TOML)` of every definition other than presets, for the semantic fingerprint.
fn parsed_tables(parsed: &Parsed) -> Vec<(&str, &toml::Table)> {
    fn tables<T>(defs: &[Def<T>], id: impl Fn(&T) -> &str) -> Vec<(&str, &toml::Table)> {
        defs.iter().map(|d| (id(&d.file), &d.table)).collect()
    }
    let mut all = tables(&parsed.people, |f| &f.id);
    all.extend(tables(&parsed.lands, |f| &f.id));
    all.extend(tables(&parsed.names, |f| &f.id));
    all.extend(tables(&parsed.activities, |f| &f.id));
    all.extend(tables(&parsed.goods, |f| &f.id));
    all.extend(tables(&parsed.crops, |f| &f.id));
    all.extend(tables(&parsed.buildings, |f| &f.id));
    all.extend(tables(&parsed.recipes, |f| &f.id));
    all.extend(tables(&parsed.skills, |f| &f.id));
    all.extend(tables(&parsed.regimes, |f| &f.id));
    all.extend(tables(&parsed.starts, |f| &f.id));
    all.extend(tables(&parsed.cultures, |f| &f.id));
    all.extend(tables(&parsed.techniques, |f| &f.id));
    all.extend(tables(&parsed.policies, |f| &f.id));
    all.extend(tables(&parsed.norms, |f| &f.id));
    all.extend(tables(&parsed.values, |f| &f.id));
    all.extend(tables(&parsed.ideologies, |f| &f.id));
    all.extend(tables(&parsed.bridges, |f| &f.id));
    all.extend(tables(&parsed.vehicles, |f| &f.id));
    all.extend(tables(&parsed.wells, |f| &f.id));
    all.extend(tables(&parsed.diseases, |f| &f.id));
    all.extend(tables(&parsed.wants, |f| &f.id));
    all
}

/// Calls `found` with every text in `table` that has the form of a content id, keys included,
/// however deep.
fn named_ids(table: &toml::Table, found: &mut dyn FnMut(&str)) {
    fn of(value: &toml::Value, found: &mut dyn FnMut(&str)) {
        match value {
            toml::Value::String(s) if parse_id(s).is_some() => found(s),
            toml::Value::Array(items) => items.iter().for_each(|v| of(v, found)),
            toml::Value::Table(t) => named_ids(t, found),
            _ => {}
        }
    }
    for (key, value) in table {
        if parse_id(key).is_some() {
            found(key);
        }
        of(value, found);
    }
}

/// What a definition is read from: a file's text, whose errors know their lines, or a table an
/// invention wrote out.
#[derive(Clone, Copy)]
enum Source<'a> {
    Text(&'a str),
    Entry(&'a toml::Table),
}

fn parse<T: DeserializeOwned>(c: &mut Collector, rel: &str, source: Source) -> Option<T> {
    let (read, text) = match source {
        Source::Text(text) => (toml::from_str(text), text),
        Source::Entry(table) => (table.clone().try_into(), ""),
    };
    match read {
        Ok(f) => Some(f),
        Err(e) => {
            c.toml_error(rel, text, &e);
            None
        }
    }
}

/// Checks a definition's id against its pack, kind and path (E2001–E2005). Returns `false` when
/// the id cannot be used at all.
fn check_identity(
    c: &mut Collector,
    pack: &str,
    rel: &str,
    id: &str,
    id_kind: &str,
    seen_ids: &mut HashSet<String>,
) -> bool {
    let Some((id_pack, kind_segment, name)) = parse_id(id) else {
        c.push(
            "E2001",
            rel,
            None,
            format!("id `{id}` is not of the form pack:kind/name"),
        );
        return false;
    };
    if id_pack != pack {
        c.push(
            "E2002",
            rel,
            None,
            format!("id `{id}` names pack `{id_pack}` but the file is in pack `{pack}`"),
        );
    }
    if kind_segment != id_kind {
        c.push(
            "E2003",
            rel,
            None,
            format!("id `{id}` has kind segment `{kind_segment}`; this kind uses `{id_kind}`"),
        );
    }
    // What an invention wrote out has its file's place, not its own.
    let expected_path = format!("{pack}/{id_kind}/{name}.toml");
    if rel != expected_path && !rel.contains(invention::TABLE_MARK) {
        c.push(
            "E2004",
            rel,
            None,
            format!("a definition with id `{id}` belongs at `{expected_path}`"),
        );
    }
    if !seen_ids.insert(id.to_owned()) {
        c.push("E2005", rel, None, format!("id `{id}` is defined twice"));
    }
    true
}

fn range_problems(c: &mut Collector, rel: &str, problems: Vec<String>) {
    for problem in problems {
        c.push("E3001", rel, None, problem);
    }
}

const KINDS: [&str; 24] = [
    worldgen::KIND,
    people::KIND,
    land::KIND,
    names::KIND,
    activity::KIND,
    good::KIND,
    crop::KIND,
    building::KIND,
    recipe::KIND,
    skill::KIND,
    regime::KIND,
    start::KIND,
    culture::KIND,
    technique::KIND,
    policy::KIND,
    norm::KIND,
    value::KIND,
    ideology::KIND,
    bridge::KIND,
    vehicle::KIND,
    well::KIND,
    disease::KIND,
    invention::KIND,
    want::KIND,
];

fn compile_file(
    c: &mut Collector,
    pack: &str,
    rel: &str,
    source: &str,
    seen_ids: &mut HashSet<String>,
    parsed: &mut Parsed,
) {
    let table: toml::Table = match toml::from_str(source) {
        Ok(t) => t,
        Err(e) => {
            c.toml_error(rel, source, &e);
            return;
        }
    };
    // The core is whole without the packs beside it. (An `id` of another pack is E2002.)
    if pack == CORE_PACK {
        for (key, value) in table.iter().filter(|(k, _)| *k != "id") {
            let one = toml::Table::from_iter([(key.clone(), value.clone())]);
            named_ids(&one, &mut |id| {
                if parse_id(id).is_some_and(|(p, ..)| p != CORE_PACK) {
                    c.push(
                        "E2007",
                        rel,
                        None,
                        format!("`{key}` names `{id}`: the core names nothing of another pack"),
                    );
                }
            });
        }
    }
    if table.get("kind").and_then(|k| k.as_str()) != Some(invention::KIND) {
        compile_table(c, pack, rel, Source::Text(source), table, seen_ids, parsed);
        return;
    }
    // An invention is written out as the ordinary definitions it stands for.
    let id = table.get("id").and_then(|k| k.as_str()).unwrap_or("");
    if !check_identity(c, pack, rel, id, invention::ID_KIND, seen_ids) {
        return;
    }
    match invention::expand(&table, source) {
        Err(problems) => {
            for (label, line, message) in problems {
                let message = if label.is_empty() {
                    message
                } else {
                    format!("{label}: {message}")
                };
                c.push("E1001", rel, line, message);
            }
        }
        Ok(entries) => {
            for e in entries {
                let at = format!("{rel}{}{}", invention::TABLE_MARK, e.label);
                if let Some(line) = e.line {
                    parsed.table_lines.insert(at.clone(), line);
                }
                let table = e.table.clone();
                compile_table(
                    c,
                    pack,
                    &at,
                    Source::Entry(&e.table),
                    table,
                    seen_ids,
                    parsed,
                );
            }
        }
    }
}

/// Reads one definition, `table`, by its kind, into `parsed`.
fn compile_table(
    c: &mut Collector,
    pack: &str,
    rel: &str,
    source: Source,
    table: toml::Table,
    seen_ids: &mut HashSet<String>,
    parsed: &mut Parsed,
) {
    let kind = table.get("kind").and_then(|k| k.as_str()).unwrap_or("");
    if let Some(id) = table.get("id").and_then(|k| k.as_str()) {
        parsed.declared.insert(id.to_owned());
    }
    fn def<T>(rel: &str, pack: &str, file: T, table: toml::Table) -> Def<T> {
        Def {
            rel: rel.to_owned(),
            pack: pack.to_owned(),
            file,
            table,
        }
    }
    match kind {
        worldgen::KIND => {
            let Some(file) = parse::<worldgen::PresetFile>(c, rel, source) else {
                return;
            };
            debug_assert_eq!(file.kind, worldgen::KIND, "dispatched on kind");
            if !check_identity(c, pack, rel, &file.id, worldgen::ID_KIND, seen_ids) {
                return;
            }
            let params = file.params();
            if let Err(why) = params.validate() {
                range_problems(c, rel, why.split("; ").map(str::to_owned).collect());
            }
            parsed.presets.push(WorldgenPreset {
                id: file.id,
                pack: pack.to_owned(),
                name: file.name,
                description: file.description,
                is_default: file.default,
                params,
            });
        }
        people::KIND => {
            parsed.people_files += 1;
            let Some(file) = parse::<people::PeopleFile>(c, rel, source) else {
                return;
            };
            debug_assert_eq!(file.kind, people::KIND, "dispatched on kind");
            if check_identity(c, pack, rel, &file.id, people::ID_KIND, seen_ids) {
                range_problems(c, rel, file.problems());
                parsed.people.push(def(rel, pack, file, table));
            }
        }
        land::KIND => {
            parsed.land_files += 1;
            let Some(file) = parse::<land::LandFile>(c, rel, source) else {
                return;
            };
            debug_assert_eq!(file.kind, land::KIND, "dispatched on kind");
            if check_identity(c, pack, rel, &file.id, land::ID_KIND, seen_ids) {
                range_problems(c, rel, file.problems());
                parsed.lands.push(def(rel, pack, file, table));
            }
        }
        names::KIND => {
            let Some(file) = parse::<names::NamesFile>(c, rel, source) else {
                return;
            };
            debug_assert_eq!(file.kind, names::KIND, "dispatched on kind");
            if check_identity(c, pack, rel, &file.id, names::ID_KIND, seen_ids) {
                range_problems(c, rel, file.problems());
                parsed.names.push(def(rel, pack, file, table));
            }
        }
        activity::KIND => {
            let Some(file) = parse::<activity::ActivityFile>(c, rel, source) else {
                return;
            };
            debug_assert_eq!(file.kind, activity::KIND, "dispatched on kind");
            if check_identity(c, pack, rel, &file.id, activity::ID_KIND, seen_ids) {
                range_problems(c, rel, file.problems());
                parsed.activities.push(def(rel, pack, file, table));
            }
        }
        good::KIND => {
            let Some(file) = parse::<good::GoodFile>(c, rel, source) else {
                return;
            };
            debug_assert_eq!(file.kind, good::KIND, "dispatched on kind");
            if check_identity(c, pack, rel, &file.id, good::ID_KIND, seen_ids) {
                range_problems(c, rel, file.problems());
                parsed.goods.push(def(rel, pack, file, table));
            }
        }
        crop::KIND => {
            let Some(file) = parse::<crop::CropFile>(c, rel, source) else {
                return;
            };
            debug_assert_eq!(file.kind, crop::KIND, "dispatched on kind");
            if check_identity(c, pack, rel, &file.id, crop::ID_KIND, seen_ids) {
                range_problems(c, rel, file.problems());
                parsed.crops.push(def(rel, pack, file, table));
            }
        }
        building::KIND => {
            let Some(file) = parse::<building::BuildingFile>(c, rel, source) else {
                return;
            };
            debug_assert_eq!(file.kind, building::KIND, "dispatched on kind");
            if check_identity(c, pack, rel, &file.id, building::ID_KIND, seen_ids) {
                range_problems(c, rel, file.problems());
                parsed.buildings.push(def(rel, pack, file, table));
            }
        }
        recipe::KIND => {
            let Some(file) = parse::<recipe::RecipeFile>(c, rel, source) else {
                return;
            };
            debug_assert_eq!(file.kind, recipe::KIND, "dispatched on kind");
            if check_identity(c, pack, rel, &file.id, recipe::ID_KIND, seen_ids) {
                range_problems(c, rel, file.problems());
                parsed.recipes.push(def(rel, pack, file, table));
            }
        }
        skill::KIND => {
            let Some(file) = parse::<skill::SkillFile>(c, rel, source) else {
                return;
            };
            debug_assert_eq!(file.kind, skill::KIND, "dispatched on kind");
            if check_identity(c, pack, rel, &file.id, skill::ID_KIND, seen_ids) {
                range_problems(c, rel, file.problems());
                parsed.skills.push(def(rel, pack, file, table));
            }
        }
        ideology::KIND => {
            let Some(file) = parse::<ideology::IdeologyFile>(c, rel, source) else {
                return;
            };
            debug_assert_eq!(file.kind, ideology::KIND, "dispatched on kind");
            if check_identity(c, pack, rel, &file.id, ideology::ID_KIND, seen_ids) {
                range_problems(c, rel, file.problems());
                parsed.ideologies.push(def(rel, pack, file, table));
            }
        }
        value::KIND => {
            let Some(file) = parse::<value::ValueFile>(c, rel, source) else {
                return;
            };
            debug_assert_eq!(file.kind, value::KIND, "dispatched on kind");
            if check_identity(c, pack, rel, &file.id, value::ID_KIND, seen_ids) {
                range_problems(c, rel, file.problems());
                parsed.values.push(def(rel, pack, file, table));
            }
        }
        bridge::KIND => {
            let Some(file) = parse::<bridge::BridgeFile>(c, rel, source) else {
                return;
            };
            debug_assert_eq!(file.kind, bridge::KIND, "dispatched on kind");
            if check_identity(c, pack, rel, &file.id, bridge::ID_KIND, seen_ids) {
                range_problems(c, rel, file.problems());
                parsed.bridges.push(def(rel, pack, file, table));
            }
        }
        vehicle::KIND => {
            let Some(file) = parse::<vehicle::VehicleFile>(c, rel, source) else {
                return;
            };
            debug_assert_eq!(file.kind, vehicle::KIND, "dispatched on kind");
            if check_identity(c, pack, rel, &file.id, vehicle::ID_KIND, seen_ids) {
                range_problems(c, rel, file.problems());
                parsed.vehicles.push(def(rel, pack, file, table));
            }
        }
        disease::KIND => {
            let Some(file) = parse::<disease::DiseaseFile>(c, rel, source) else {
                return;
            };
            debug_assert_eq!(file.kind, disease::KIND, "dispatched on kind");
            if check_identity(c, pack, rel, &file.id, disease::ID_KIND, seen_ids) {
                range_problems(c, rel, file.problems());
                parsed.diseases.push(def(rel, pack, file, table));
            }
        }
        well::KIND => {
            let Some(file) = parse::<well::WellFile>(c, rel, source) else {
                return;
            };
            debug_assert_eq!(file.kind, well::KIND, "dispatched on kind");
            if check_identity(c, pack, rel, &file.id, well::ID_KIND, seen_ids) {
                range_problems(c, rel, file.problems());
                parsed.wells.push(def(rel, pack, file, table));
            }
        }
        norm::KIND => {
            let Some(file) = parse::<norm::NormFile>(c, rel, source) else {
                return;
            };
            debug_assert_eq!(file.kind, norm::KIND, "dispatched on kind");
            if check_identity(c, pack, rel, &file.id, norm::ID_KIND, seen_ids) {
                range_problems(c, rel, file.problems());
                parsed.norms.push(def(rel, pack, file, table));
            }
        }
        policy::KIND => {
            let Some(file) = parse::<policy::PolicyFile>(c, rel, source) else {
                return;
            };
            debug_assert_eq!(file.kind, policy::KIND, "dispatched on kind");
            if check_identity(c, pack, rel, &file.id, policy::ID_KIND, seen_ids) {
                range_problems(c, rel, file.problems());
                parsed.policies.push(def(rel, pack, file, table));
            }
        }
        regime::KIND => {
            let Some(file) = parse::<regime::RegimeFile>(c, rel, source) else {
                return;
            };
            debug_assert_eq!(file.kind, regime::KIND, "dispatched on kind");
            if check_identity(c, pack, rel, &file.id, regime::ID_KIND, seen_ids) {
                range_problems(c, rel, file.problems());
                parsed.regimes.push(def(rel, pack, file, table));
            }
        }
        start::KIND => {
            let Some(file) = parse::<start::StartFile>(c, rel, source) else {
                return;
            };
            debug_assert_eq!(file.kind, start::KIND, "dispatched on kind");
            if check_identity(c, pack, rel, &file.id, start::ID_KIND, seen_ids) {
                range_problems(c, rel, file.problems());
                parsed.starts.push(def(rel, pack, file, table));
            }
        }
        culture::KIND => {
            let Some(file) = parse::<culture::CultureFile>(c, rel, source) else {
                return;
            };
            debug_assert_eq!(file.kind, culture::KIND, "dispatched on kind");
            if check_identity(c, pack, rel, &file.id, culture::ID_KIND, seen_ids) {
                range_problems(c, rel, file.problems());
                parsed.cultures.push(def(rel, pack, file, table));
            }
        }
        technique::KIND => {
            let Some(file) = parse::<technique::TechniqueFile>(c, rel, source) else {
                return;
            };
            debug_assert_eq!(file.kind, technique::KIND, "dispatched on kind");
            if check_identity(c, pack, rel, &file.id, technique::ID_KIND, seen_ids) {
                range_problems(c, rel, file.problems());
                parsed.techniques.push(def(rel, pack, file, table));
            }
        }
        want::KIND => {
            let Some(file) = parse::<want::WantFile>(c, rel, source) else {
                return;
            };
            debug_assert_eq!(file.kind, want::KIND, "dispatched on kind");
            if check_identity(c, pack, rel, &file.id, want::ID_KIND, seen_ids) {
                range_problems(c, rel, file.problems());
                parsed.wants.push(def(rel, pack, file, table));
            }
        }
        "" => c.push(
            "E3002",
            rel,
            None,
            "file has no `kind`; every definition names its kind".to_owned(),
        ),
        other => c.push(
            "E3002",
            rel,
            None,
            format!("unknown kind `{other}` (known: {})", KINDS.join(", ")),
        ),
    }
}

/// BLAKE3 over a canonical encoding of the effective content. Formatting, key order and comments
/// do not affect it:
///
/// - presets in id order, each field by name with numbers as exact IEEE bits;
/// - every other definition in id order, as its parsed TOML with keys sorted, every number as the
///   IEEE bits of its value (so `3` and `3.0` are the same), and a type tag before each value.
///
/// Every field of those kinds is required or has no default, so the parsed TOML is exactly what
/// they compile to.
fn semantic_fingerprint(presets: &[WorldgenPreset], others: &[(&str, &toml::Table)]) -> [u8; 32] {
    let mut h = blake3::Hasher::new();
    h.update(b"tce-content/2\n");
    let mut sorted: BTreeMap<&str, &WorldgenPreset> = BTreeMap::new();
    for p in presets {
        sorted.insert(&p.id, p);
    }
    for (id, p) in sorted {
        for text in [id, p.name.as_str(), p.description.as_str()] {
            h.update(&(text.len() as u64).to_le_bytes());
            h.update(text.as_bytes());
        }
        h.update(&[u8::from(p.is_default)]);
        for (name, value) in p.params.named_values() {
            h.update(name.as_bytes());
            h.update(&[0]);
            h.update(&value.to_bits().to_le_bytes());
        }
    }
    let others: BTreeMap<&str, &toml::Table> = others.iter().copied().collect();
    for (id, table) in others {
        hash_text(&mut h, id);
        hash_table(&mut h, table);
    }
    *h.finalize().as_bytes()
}

fn hash_text(h: &mut blake3::Hasher, text: &str) {
    h.update(&(text.len() as u64).to_le_bytes());
    h.update(text.as_bytes());
}

fn hash_table(h: &mut blake3::Hasher, table: &toml::Table) {
    let mut keys: Vec<&String> = table.keys().collect();
    keys.sort();
    h.update(b"t");
    h.update(&(keys.len() as u64).to_le_bytes());
    for key in keys {
        hash_text(h, key);
        hash_value(h, &table[key.as_str()]);
    }
}

fn hash_value(h: &mut blake3::Hasher, value: &toml::Value) {
    match value {
        toml::Value::String(s) => {
            h.update(b"s");
            hash_text(h, s);
        }
        toml::Value::Integer(i) => {
            h.update(b"n");
            h.update(&(*i as f64).to_bits().to_le_bytes());
        }
        toml::Value::Float(f) => {
            h.update(b"n");
            h.update(&f.to_bits().to_le_bytes());
        }
        toml::Value::Boolean(b) => {
            h.update(b"b");
            h.update(&[u8::from(*b)]);
        }
        toml::Value::Datetime(d) => {
            h.update(b"d");
            hash_text(h, &d.to_string());
        }
        toml::Value::Array(items) => {
            h.update(b"a");
            h.update(&(items.len() as u64).to_le_bytes());
            for item in items {
                hash_value(h, item);
            }
        }
        toml::Value::Table(t) => hash_table(h, t),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_parse_strictly() {
        assert_eq!(
            parse_id("core:worldgen/river_valley"),
            Some(("core", "worldgen", "river_valley"))
        );
        for bad in [
            "core/worldgen/x",
            "Core:worldgen/x",
            "core:worldgen/",
            "core:worldgen/x-y",
            ":a/b",
            "core:1a/b",
        ] {
            assert_eq!(parse_id(bad), None, "{bad}");
        }
    }

    #[test]
    fn line_and_column_are_one_based() {
        let src = "a = 1\nbb = 2\n";
        assert_eq!(line_col(src, 0), (1, 1));
        assert_eq!(line_col(src, 6), (2, 1));
        assert_eq!(line_col(src, 8), (2, 3));
    }
}
