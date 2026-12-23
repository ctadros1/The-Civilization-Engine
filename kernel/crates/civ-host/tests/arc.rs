//! `civ-host arc` only reads (breadth-first slice B01): the world it lives is the world lived
//! without it, and what its rows say is what the world itself says.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use civ_agents::history::PersonRecord;
use civ_content::ContentRegistry;
use civ_core::time::{MINUTES_PER_DAY, MINUTES_PER_YEAR, SimTime};
use civ_host::arc::{self, ArcOptions};
use civ_schema::SAVE_EXTENSION;
use civ_sim::{NewWorld, Sim, persist};
use commons_persist::{SaveDir, SaveKind, SectionTag, SnapshotReader};
use serde_json::Value;

const IDENTITY: [u8; 16] = [0x3c; 16];
const START: &str = "core:start/kilns_and_copper";

fn content() -> &'static ContentRegistry {
    static CONTENT: OnceLock<ContentRegistry> = OnceLock::new();
    CONTENT.get_or_init(|| {
        let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
            .expect("content/ is above the crate");
        civ_content::load(&root).registry.expect("content loads")
    })
}

/// Two small groups of seed 3, lived two years with a row every year.
fn options() -> ArcOptions {
    ArcOptions {
        preset: None,
        seed: 3,
        size: 512,
        band: 30,
        groups: 2,
        known: true,
        regime: None,
        start: Some(START.to_owned()),
        identity: Some(IDENTITY),
        load: None,
        years: 2,
        every: 1,
        detailed: false,
        json: true,
    }
}

/// The world [`options`] asks for, but of as many `neighbours`, made without the command.
fn bare(neighbours: Vec<u32>) -> Sim {
    let request = NewWorld {
        // The name `run` gives a world it makes.
        name: "Run 3".to_owned(),
        seed: 3,
        preset_id: content().default_preset().id.clone(),
        size_cells: 512,
        band_size: 30,
        neighbours,
        neighbours_known: true,
        start_id: START.to_owned(),
        cultures: Vec::new(),
        regime_id: String::new(),
    };
    Sim::create_for_tests(&request, content(), IDENTITY).expect("creates")
}

fn lived(options: &ArcOptions) -> (Sim, String) {
    let mut out = Vec::new();
    let sim = arc::run(content(), options, &mut out).expect("the world lives");
    (sim, String::from_utf8(out).expect("text"))
}

fn save(sim: &mut Sim, dir: &Path) -> PathBuf {
    let dir = SaveDir::create(dir, SAVE_EXTENSION).expect("save dir");
    persist::save(sim, &dir, SaveKind::Manual, "test")
        .expect("saves")
        .path
}

/// The raw digest of every section of `sim`'s save but the world's header, which keeps the
/// wall-clock time the world was made at.
fn digests(sim: &mut Sim) -> Vec<(SectionTag, u32, u64)> {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = save(sim, dir.path());
    SnapshotReader::open_file(&path, Default::default())
        .expect("opens")
        .chunks()
        .iter()
        .filter(|c| c.tag != persist::SECTION_META)
        .map(|c| (c.tag, c.index, c.raw_digest))
        .collect()
}

/// The JSON lines of `text`: the header, and the rows.
fn parsed(text: &str) -> (Value, Vec<Value>) {
    let mut lines = text
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap_or_else(|e| panic!("{e}: {l}")));
    let header = lines.next().expect("a header");
    assert_eq!(header["kind"], "header");
    let rows: Vec<Value> = lines.collect();
    assert!(rows.iter().all(|r| r["kind"] == "row"));
    (header, rows)
}

#[test]
fn a_skip_lived_under_the_command_is_the_skip_lived_without_it_and_its_rows_are_the_worlds_own() {
    let (mut seen, text) = lived(&options());
    let mut plain = bare(vec![30]);
    let restore = plain.begin_skip();
    plain.advance_to_midnight().expect("advances");
    plain
        .advance_minutes(2 * MINUTES_PER_YEAR)
        .expect("advances");
    plain.end_skip(restore);
    assert_eq!(seen.now(), plain.now());
    let (a, b) = (digests(&mut seen), digests(&mut plain));
    assert!(a.len() > 10, "{a:?}");
    assert!(a == b, "the command changed the world");

    // What the rows say is what the Sim's own readers say.
    let (header, rows) = parsed(&text);
    assert_eq!(header["seed"], 3);
    assert_eq!(header["groups"], 2);
    assert_eq!(header["start"], START);
    assert_eq!(header["pace"], 1);
    assert_eq!(header["mode"], "skip");
    assert_eq!(header["content"], content().fingerprint_hex());
    assert_eq!(header["identity"], plain.meta().world_id_hex());
    let years: Vec<_> = rows.iter().map(|r| r["year"].as_u64()).collect();
    assert_eq!(years, [Some(0), Some(1), Some(2)]);
    assert!(rows[0]["since"].is_null(), "nothing lived yet");
    let last = &rows[2];
    let people = plain.people();
    assert_eq!(last["people"], people.living());
    let residents: Vec<u32> = plain
        .land()
        .settlements
        .iter()
        .map(|s| people.residents(s.id))
        .filter(|&n| n > 0)
        .collect();
    assert_eq!(last["settlements"], residents.len());
    assert_eq!(last["largest"][1], *residents.iter().max().expect("lived"));
    let catalog = &plain.rules().catalog;
    let known = (0..catalog.techniques.len())
        .filter(|&t| people.people.iter().any(|(_, p)| p.knows(t)))
        .count();
    assert!(known > 0);
    assert_eq!(last["known"], known);
    let domains = last["domains"].as_array().expect("domains");
    let sum = |k: &str| domains.iter().filter_map(|d| d[k].as_u64()).sum::<u64>();
    assert_eq!(sum("known"), known as u64);
    assert_eq!(sum("of"), catalog.techniques.len() as u64);

    // Each year is counted once: the years' births and deaths are those the records date after the
    // first row's midnight. One at its very minute may fall on either side.
    let first = plain.now().minutes() - 2 * MINUTES_PER_YEAR;
    let dated = |of: &dyn Fn(&PersonRecord) -> Option<SimTime>| {
        let at = |sooner: i64| {
            let after = |t: SimTime| t.minutes() > first - sooner;
            let records = people.records.values();
            records.filter(|r| of(r).is_some_and(after)).count() as u64
        };
        at(0)..=at(1)
    };
    let over = |f: &dyn Fn(&Value) -> u64| rows[1..].iter().map(|r| f(&r["since"])).sum::<u64>();
    let births = over(&|s| s["births"].as_u64().expect("births"));
    let deaths = over(&|s| {
        let by = s["deaths"].as_object().expect("by cause");
        by.values().filter_map(Value::as_u64).sum()
    });
    let (born, died) = (dated(&|r| Some(r.born)), dated(&|r| r.died.map(|(t, _)| t)));
    assert!(born.contains(&births), "{births} of {born:?}");
    assert!(died.contains(&deaths), "{deaths} of {died:?}");
    for r in &rows[1..] {
        let s = &r["since"];
        let share = s["farming_share"].as_f64().expect("they worked");
        assert!((0.0..=1.0).contains(&share), "{share}");
        assert!(s["food_eaten_mcal"].as_f64().expect("they ate") > 0.0);
        assert!(s["sown_ha"].as_f64().expect("sown") <= r["workable_ha"].as_f64().expect("ha"));
        // What the kernel keeps no count of is said to be unknown, never guessed.
        assert!(s["fed_by_pay_or_purchase"].is_null());
        assert!(s["energy"]["water_gj"].is_null() && s["energy"]["current_gj"].is_null());
    }
}

#[test]
fn days_by_the_minute_and_a_loaded_save_are_read_without_a_change_too() {
    // A save of one band's world at its first midnight, lived on a year by the minute with the
    // command and without it.
    let dir = tempfile::tempdir().expect("temp dir");
    let mut sim = bare(Vec::new());
    sim.advance_to_midnight().expect("advances");
    let path = save(&mut sim, dir.path());
    let load = || persist::load(&path, content()).expect("loads");
    let asked = ArcOptions {
        load: Some(path.clone()),
        years: 1,
        every: 10,
        detailed: true,
        json: false,
        ..options()
    };
    let (mut seen, text) = lived(&asked);
    let mut plain = load();
    plain
        .advance_minutes(MINUTES_PER_DAY + MINUTES_PER_YEAR)
        .expect("advances");
    assert!(digests(&mut seen) == digests(&mut plain), "changed");
    assert!(text.contains("a loaded world"), "{text}");
    assert!(text.contains("lived by the minute"), "{text}");
    // A row every ten years, but one at the end whatever the years; the first with dashes, the
    // last with the counts of the year lived here.
    let blocks: Vec<&str> = text.split("\n\nyear ").skip(1).collect();
    assert_eq!(blocks.len(), 2, "{text}");
    assert!(blocks[0].starts_with("0 (") && blocks[1].starts_with("1 ("));
    assert!(blocks[0].contains("farming, share of work hours: -"));
    assert!(!blocks[1].contains("farming, share of work hours: -"));
    assert!(blocks[1].contains("households fed mostly by pay or purchase: -"));
    assert!(blocks[1].contains("work from water and current: -"));
}

#[test]
fn a_run_with_nothing_to_report_is_refused() {
    for asked in [
        ArcOptions {
            every: 0,
            ..options()
        },
        ArcOptions {
            groups: 0,
            ..options()
        },
    ] {
        let refused = arc::run(content(), &asked, &mut Vec::new());
        assert!(refused.is_err());
    }
}
