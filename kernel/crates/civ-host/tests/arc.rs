//! `civ-host arc` only reads (breadth-first slice B01): the world it lives is the world lived
//! without it, and what its rows say is what the world itself says.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use civ_agents::ChronicleKind;
use civ_agents::farm;
use civ_agents::history::PersonRecord;
use civ_agents::ledger::WageKind;
use civ_agents::params::{Behavior, GoodUse};
use civ_agents::person::{Flow, Flows};
use civ_agents::population::cell_of;
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_core::time::{MINUTES_PER_DAY, MINUTES_PER_YEAR, SimTime};
use civ_host::arc::{self, ArcOptions};
use civ_schema::SAVE_EXTENSION;
use civ_sim::{NewWorld, Rules, Sim, persist};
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
        pace: None,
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

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-3 * b.abs().max(1e-3)
}

fn number(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("{v} is no number"))
}

/// Hours of work on the books of every workshop, all told.
fn booked_h(sim: &Sim) -> BTreeMap<PermanentId, f64> {
    let firms = sim.people().firms.iter();
    firms
        .map(|f| {
            let months = f.books.months.iter();
            let h = months.map(|m| f64::from(m.owner_h) + f64::from(m.hired_h));
            (f.id, h.sum())
        })
        .collect()
}

/// Ground under each crop, summed over the fields as they stand.
fn sown_ha(sim: &Sim) -> f64 {
    let crops = sim.rules().catalog.crops.iter().enumerate();
    let fields = &sim.land().fields;
    crops
        .map(|(i, crop)| farm::sown_ha(fields.iter(), crop, i))
        .sum()
}

/// The cells the kernel would look for a field among, from every hearth lived at, each once.
fn workable_ha(sim: &Sim) -> f64 {
    let (map, rules) = (sim.map(), sim.rules());
    let mut in_reach = vec![false; map.elevation.len()];
    for s in &sim.land().settlements {
        if sim.people().residents(s.id) > 0 {
            let reach = sim.nav().travel_field(
                &map.elevation,
                cell_of(map, s.hearth_m),
                (rules.people.farm.max_walk_minutes * 60.0) as f32,
                &|c| sim.land().wear.factor(c),
            );
            let (land, params) = (sim.land(), &rules.people);
            for (c, _) in
                farm::breakable_in_reach(map, sim.nav(), land, &rules.land, &reach, params)
            {
                in_reach[c as usize] = true;
            }
        }
    }
    let side_m = f64::from(map.cell_size_m);
    in_reach.iter().filter(|&&x| x).count() as f64 * side_m * side_m / 10_000.0
}

/// What a world lived without the command has counted by a moment, by its own readers.
struct Counted {
    flows: Flows,
    work_min: [f64; Behavior::ALL.len()],
    /// Hours and pay agreed for field work, by kind of work.
    field: Vec<(f64, f64)>,
    /// Hours hired at every workshop, by its books.
    workshop_h: f64,
    /// Units sold at every market, by good.
    sold: Vec<f64>,
    /// Finds and losses, by technique.
    found: BTreeMap<String, u64>,
    lost: BTreeMap<String, u64>,
}

impl Counted {
    fn of(sim: &Sim) -> Counted {
        let people = sim.people();
        let named = |kind: ChronicleKind| {
            let mut by = BTreeMap::new();
            for e in people.chronicle.iter().filter(|e| e.kind == kind) {
                *by.entry(e.name.clone()).or_default() += 1;
            }
            by
        };
        let mut sold = vec![0.0; sim.rules().catalog.goods.len()];
        // Two years: no month has gone from a history that keeps twenty.
        for h in people.markets.iter().flat_map(|m| &m.history) {
            sold[usize::from(h.good)] += f64::from(h.units);
        }
        let months = people.firms.iter().flat_map(|f| &f.books.months);
        Counted {
            flows: people.flows(),
            work_min: people.time_use.work,
            field: [
                WageKind::Reap,
                WageKind::Carry,
                WageKind::Thresh,
                WageKind::Sow,
            ]
            .iter()
            .map(|&k| people.margins.agreed[k as usize])
            .map(|a| (a.paid_h, a.paid))
            .collect(),
            workshop_h: months.map(|s| f64::from(s.hired_h)).sum(),
            sold,
            found: named(ChronicleKind::TechniqueFound),
            lost: named(ChronicleKind::TechniqueLost),
        }
    }

    /// What a row tells of the time since the one before it is what was counted since `begun`.
    fn is_told_since(&self, begun: &Counted, since: &Value, rules: &Rules) {
        let goods = &rules.catalog.goods;
        // A name left out is nothing.
        let told = |at: &str| since.pointer(&format!("/{at}")).map_or(0.0, number);
        let moved = |f: Flow, g: usize| self.flows.get(f, g) - begun.flows.get(f, g);
        let (mut made, mut burned, mut eaten, mut sold) = (0, 0, 0.0, 0.0);
        for (g, d) in goods.iter().enumerate() {
            let name = d.name.to_lowercase();
            let food = d.purpose == GoodUse::Food;
            let want = if food { 0.0 } else { moved(Flow::Made, g) };
            let says = told(&format!("made/{name}"));
            assert!(near(says, want), "{name}: {says}, not {want} made");
            made += u32::from(want > 0.0);
            let gj = d.fuel.map_or(0.0, |f| f.mj_per_kg / 1000.0);
            for (at, flow) in [("hearths_gj", Flow::Burned), ("making_gj", Flow::Used)] {
                let (says, want) = (told(&format!("energy/{at}/{name}")), moved(flow, g) * gj);
                assert!(near(says, want), "{name}: {says}, not {want} in {at}");
                burned += u32::from(want > 0.0);
            }
            if food {
                eaten += moved(Flow::Eaten, g) * d.kcal_per_kg / 1e6;
                sold += (self.sold[g] - begun.sold[g]) * d.kcal_per_kg / 1e6;
            }
        }
        assert!(made > 0 && burned > 1 && eaten > 0.0, "nothing to compare");
        assert!(near(told("food_eaten_mcal"), eaten));
        assert!(near(told("food_bought_mcal"), sold), "not {sold} sold");

        let field = |f: &dyn Fn(&(f64, f64)) -> f64| {
            self.field.iter().map(f).sum::<f64>() - begun.field.iter().map(f).sum::<f64>()
        };
        let (field_h, field_kg) = (field(&|a| a.0), field(&|a| a.1));
        assert!(near(told("field_hire_h"), field_h));
        if field_h > 0.0 {
            let pay = told("field_pay_kg_h");
            assert!(near(pay, field_kg / field_h), "{pay} for {field_h} h");
        } else {
            assert!(since["field_pay_kg_h"].is_null());
        }
        assert!(near(
            told("workshop_hire_h"),
            self.workshop_h - begun.workshop_h
        ));

        // Of the minutes worked, those on fields: their own, or another's for hire.
        let minutes = |b: Behavior| {
            let i = Behavior::ALL.iter().position(|&x| x == b).expect("there");
            self.work_min[i] - begun.work_min[i]
        };
        let idle = |b: &Behavior| {
            matches!(
                b,
                Behavior::Sleep
                    | Behavior::Eat
                    | Behavior::Socialize
                    | Behavior::Rest
                    | Behavior::Play
            )
        };
        let worked: f64 = Behavior::ALL
            .into_iter()
            .filter(|b| !idle(b))
            .map(minutes)
            .sum();
        let share = (minutes(Behavior::Farm) + field_h * 60.0) / worked;
        assert!(near(told("farming_share"), share), "not {share} farming");

        for (at, now, then) in [
            ("found", &self.found, &begun.found),
            ("lost", &self.lost, &begun.lost),
        ] {
            let mut want = now.clone();
            for (name, n) in then {
                *want.get_mut(name).expect("counted before") -= n;
            }
            want.retain(|_, n| *n > 0);
            assert_eq!(since[at], serde_json::json!(want), "{at}");
        }
    }
}

#[test]
fn a_skip_lived_under_the_command_is_the_skip_lived_without_it_and_its_rows_are_the_worlds_own() {
    let (mut seen, text) = lived(&options());
    let mut plain = bare(vec![30]);
    let restore = plain.begin_skip();
    plain.advance_to_midnight().expect("advances");
    // What the world had counted when the first row was read: the rows tell what came after.
    let mut counted = vec![Counted::of(&plain)];
    let mut most_sown = [0.0f64; 2];
    // Whoever works at a workshop on a day lived by household is counted there that day (B11a).
    let (mut booked, mut worked_days) = (booked_h(&plain), 0);
    for most in &mut most_sown {
        for _ in 0..MINUTES_PER_YEAR / MINUTES_PER_DAY {
            plain.advance_minutes(MINUTES_PER_DAY).expect("advances");
            *most = most.max(sown_ha(&plain));
            let (now, today) = (booked_h(&plain), plain.now().day_index());
            for (id, h) in &now {
                if h - booked.get(id).unwrap_or(&0.0) > 1e-3 {
                    worked_days += 1;
                    assert!(
                        plain.people().hands_in_a_day(*id, today) > 0,
                        "{h} h booked"
                    );
                }
            }
            booked = now;
        }
        counted.push(Counted::of(&plain));
    }
    assert!(worked_days > 0, "nobody worked at a workshop");
    let today = plain.now().day_index();
    let open = plain.people().firms.iter().filter(|f| f.is_open());
    let most_in_a_day = open
        .map(|f| plain.people().hands_in_a_day(f.id, today))
        .max()
        .unwrap_or(0);
    println!("{worked_days} workshop days, {most_in_a_day} at most in the last sixty days");
    plain.end_skip(restore);
    assert_eq!(seen.now(), plain.now());
    let (a, b) = (digests(&mut seen), digests(&mut plain));
    assert!(a.len() > 10, "{a:?}");
    assert!(a == b, "the command changed the world");

    // What the rows say is what the Sim's own readers say.
    let (header, rows) = parsed(&text);
    assert_eq!(header["seed"], 3);
    assert_eq!(header["groups"], 2);
    // All it takes to live it again: these change the world lived, as much as the seed does.
    assert_eq!(header["band"], 30);
    assert_eq!(header["known"], true);
    assert_eq!(header["start"], START);
    // A number of times since slice B06, which made a pace of a tenth one that can be set.
    assert_eq!(header["pace"], 1.0);
    assert_eq!(header["mode"], "skip");
    assert_eq!(header["content"], content().fingerprint_hex());
    assert_eq!(header["identity"], plain.meta().world_id_hex());
    let years: Vec<_> = rows.iter().map(|r| r["year"].as_u64()).collect();
    assert_eq!(years, [Some(0), Some(1), Some(2)]);
    assert!(rows[0]["since"].is_null(), "nothing lived yet");
    let last = &rows[2];
    // Lived by household, nobody was seen at a workshop at once, but in a day.
    let shops = &last["workshops"];
    assert!(shops["most_at_once"].is_null(), "{shops}");
    let told = shops["most_in_a_day"][0].as_u64().unwrap_or(0);
    assert_eq!(told, u64::from(most_in_a_day));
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
    for (r, years) in rows[1..].iter().zip(counted.windows(2)) {
        years[1].is_told_since(&years[0], &r["since"], plain.rules());
    }
    for (r, most) in rows[1..].iter().zip(most_sown) {
        assert!(near(r["since"]["sown_ha"].as_f64().expect("sown"), most));
    }
    assert!(near(
        last["workable_ha"].as_f64().expect("ha"),
        workable_ha(&plain)
    ));
    for r in &rows[1..] {
        let s = &r["since"];
        let share = s["farming_share"].as_f64().expect("they worked");
        assert!((0.0..=1.0).contains(&share), "{share}");
        assert!(s["food_eaten_mcal"].as_f64().expect("they ate") > 0.0);
        assert!(s["sown_ha"].as_f64().expect("sown") <= r["workable_ha"].as_f64().expect("ha"));
        assert!(s["workshop_food_paid_h"].as_f64() <= s["workshop_hire_h"].as_f64());
        // Every day of a skip is lived by household: its people had hours to share and lived some.
        assert!(s["to_share_h"].as_f64().expect("hours") > 0.0);
        assert!(s["lived_h"].as_f64().expect("hours") > 0.0);
        // The two are summed in different orders, so the last bits may differ.
        assert!(number(&s["sown_once_ha"]) <= number(&s["sown_ha"]) + 1e-6);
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
    assert!(!text.contains("known to each other"), "{text}");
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
    assert!(blocks[1].contains("minutes to share, by household: no day lived so"));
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
