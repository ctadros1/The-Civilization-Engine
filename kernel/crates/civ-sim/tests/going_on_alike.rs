//! A world loaded from a save goes on as the world never saved does (ADR-0011 §3), when rows of
//! its tables have been given to someone else before the save as when none has.
//!
//! People and households live in rows, and a row freed by a death or a household's end is the next
//! one filled. Households are lived in the order of their rows.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::market::Market;
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_core::time::MINUTES_PER_DAY;
use civ_schema::flatbuffers::FlatBufferBuilder;
use civ_schema::{SAVE_SCHEMA_VERSION, save};
use civ_sim::persist::agents::SECTION_ROWS;
use civ_sim::persist::{self, LoadError, SECTION_META};
use civ_sim::{NewWorld, SPEED_1X, SPEED_MAX, Sim};
use commons_persist::{
    DEFAULT_ZSTD_LEVEL, Limits, SaveDir, SaveKind, SectionData, SnapshotInfo, SnapshotReader,
};

fn content() -> &'static ContentRegistry {
    static CONTENT: OnceLock<ContentRegistry> = OnceLock::new();
    CONTENT.get_or_init(|| {
        let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
            .expect("content/ is above the crate");
        civ_content::load(&root)
            .registry
            .expect("the core content loads")
    })
}

/// How a world is lived.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    Detailed,
    Accelerated,
    HouseholdResolved,
}

/// What happened before the save.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Before {
    /// Nobody died and nobody came: every row holds who it was first given to.
    Nothing,
    /// A household died out and a family came, taking up its rows.
    HouseholdReplaced,
    /// Someone died and a child was born into their row.
    PersonReplaced,
    /// A household died out and nobody has come yet: its rows are free.
    HouseholdGone,
}

fn world(size_cells: u32, neighbours: Vec<u32>) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Alike".to_owned(),
            seed: 3,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells,
            band_size: 0,
            neighbours_known: !neighbours.is_empty(),
            neighbours,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content(),
        [7; 16],
    )
    .expect("generates")
}

/// A founding band with some families sent to it, lived ten days to a midnight.
fn village() -> Sim {
    let mut sim = world(512, Vec::new());
    sim.send_families_to_hearth(4);
    sim.advance_minutes(10 * MINUTES_PER_DAY).expect("advances");
    sim
}

fn in_order(rows: &[PermanentId]) -> bool {
    rows.windows(2).all(|w| w[0] < w[1])
}

fn household_rows(sim: &Sim) -> Vec<PermanentId> {
    sim.people().households.iter().map(|(_, h)| h.id).collect()
}

fn person_rows(sim: &Sim) -> Vec<PermanentId> {
    sim.people().people.iter().map(|(_, p)| p.id).collect()
}

/// The first household after the first row that has people in it dies out.
fn a_household_dies_out(sim: &mut Sim) {
    let (id, members) = sim
        .people()
        .households
        .iter()
        .skip(1)
        .map(|(_, h)| (h.id, h.members.clone()))
        .find(|(_, m)| !m.is_empty())
        .expect("a household with people");
    for m in members {
        sim.with_ctx_for_tests(|people, ctx| people.die_for_tests(ctx, m));
    }
    assert!(sim.people().household(id).is_none(), "the household ended");
}

fn a_family_comes(sim: &mut Sim) {
    let hearth = sim.land().settlements[0].hearth_m;
    sim.spawn_family(hearth).expect("a family arrives");
}

fn someone_dies_and_a_child_is_born(sim: &mut Sim) {
    let people = sim.people();
    let lone = people
        .people
        .iter()
        .map(|(_, p)| p)
        .find(|p| {
            p.partner.is_none()
                && people
                    .household(p.household)
                    .is_some_and(|h| h.members.len() > 2)
        })
        .expect("someone unpartnered")
        .id;
    sim.with_ctx_for_tests(|people, ctx| people.die_for_tests(ctx, lone));
    let mother = sim
        .people()
        .people
        .iter()
        .map(|(_, p)| p)
        .find(|p| p.sex == civ_agents::Sex::Female && p.partner.is_some())
        .expect("a wife")
        .id;
    sim.with_ctx_for_tests(|people, ctx| people.give_birth_for_tests(ctx, mother))
        .expect("a child is born");
}

fn live_a_day(sim: &mut Sim) {
    sim.advance_to_midnight().expect("advances");
}

/// The sections that differ, `meta` (which names the save a world came from) aside.
fn differing(a: &Sim, b: &Sim) -> Vec<String> {
    let (a, b) = (persist::encode_sections(a), persist::encode_sections(b));
    if a.len() != b.len() {
        return vec![format!("{} sections against {}", a.len(), b.len())];
    }
    a.iter()
        .zip(&b)
        .filter(|(x, y)| x.tag != SECTION_META && (x.tag != y.tag || x.bytes != y.bytes))
        .map(|(x, _)| format!("{} {}", x.tag, x.index))
        .collect()
}

/// The village lived `way` with `before` behind it, at a midnight.
fn lived(way: Way, before: Before) -> Sim {
    let mut sim = village();
    if way == Way::Detailed {
        sim.set_speed(SPEED_1X).expect("1x");
    } else {
        sim.set_speed(SPEED_MAX).expect("Max");
    }
    if way == Way::HouseholdResolved {
        let all: Vec<_> = sim.land().settlements.iter().map(|s| s.id).collect();
        sim.set_household_resolved(all);
    }
    live_a_day(&mut sim);
    assert!(
        in_order(&household_rows(&sim)) && in_order(&person_rows(&sim)),
        "nobody has died or come in someone's place yet"
    );
    match before {
        Before::Nothing => {}
        Before::HouseholdReplaced => {
            a_household_dies_out(&mut sim);
            a_family_comes(&mut sim);
            assert!(!in_order(&household_rows(&sim)), "a row was reused");
        }
        Before::PersonReplaced => {
            someone_dies_and_a_child_is_born(&mut sim);
            assert!(!in_order(&person_rows(&sim)), "a row was reused");
        }
        Before::HouseholdGone => {
            a_household_dies_out(&mut sim);
            assert_eq!(sim.people().households.free_rows().len(), 1);
        }
    }
    live_a_day(&mut sim);
    sim
}

/// `sim` saved, and the save loaded as one of schema `version`. The resolution is a run setting,
/// never saved: it is made again, as whoever loads the world does.
fn saved_and_loaded(sim: &mut Sim, version: u32) -> Sim {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("save dir");
    let saved = persist::save(sim, &saves, SaveKind::Manual, "alike").expect("saves");
    let mut info = SnapshotReader::open_file(&saved.path, Limits::default())
        .expect("opens")
        .info()
        .clone();
    info.schema_version = version;
    let mut loaded = load_sections(&info, &persist::encode_sections(sim)).expect("loads");
    loaded.set_household_resolved(sim.household_resolved().clone());
    loaded
}

fn load_sections(info: &SnapshotInfo, sections: &[SectionData]) -> Result<Sim, LoadError> {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let path = commons_persist::publish_file(
        dir.path(),
        "g0000000001-manual.tcesave",
        info,
        sections,
        DEFAULT_ZSTD_LEVEL,
    )
    .expect("publishes")
    .path;
    persist::load(&path, content())
}

/// Lives the village saved and loaded beside the one that went on, comparing every section each
/// midnight for `days` days. A family comes to both on the third day, to the row freed last.
fn goes_on_alike(way: Way, before: Before, days: u32) {
    let mut sim = lived(way, before);
    let mut loaded = saved_and_loaded(&mut sim, SAVE_SCHEMA_VERSION);
    let none: Vec<String> = Vec::new();
    assert_eq!(
        differing(&sim, &loaded),
        none,
        "{way:?}, {before:?}: as saved"
    );
    for day in 1..=days {
        if day == 3 {
            a_family_comes(&mut sim);
            a_family_comes(&mut loaded);
        }
        live_a_day(&mut sim);
        live_a_day(&mut loaded);
        assert_eq!(
            differing(&sim, &loaded),
            none,
            "{way:?}, {before:?}: sections differ on day {day}"
        );
    }
}

#[test]
fn a_household_resolved_month_goes_on_alike_whoever_has_come_and_gone() {
    goes_on_alike(Way::HouseholdResolved, Before::Nothing, 30);
    goes_on_alike(Way::HouseholdResolved, Before::HouseholdReplaced, 30);
}

#[test]
fn a_household_resolved_month_goes_on_alike_with_rows_left_free() {
    goes_on_alike(Way::HouseholdResolved, Before::HouseholdGone, 30);
}

#[test]
fn a_household_resolved_month_goes_on_alike_after_a_death_and_a_birth() {
    goes_on_alike(Way::HouseholdResolved, Before::PersonReplaced, 30);
}

#[test]
fn an_accelerated_month_goes_on_alike_with_a_household_replaced() {
    goes_on_alike(Way::Accelerated, Before::HouseholdReplaced, 30);
}

#[test]
fn a_detailed_month_goes_on_alike_with_a_household_replaced() {
    goes_on_alike(Way::Detailed, Before::HouseholdReplaced, 30);
}

/// A year lived `way` with each thing before it.
fn a_year_goes_on_alike(way: Way) {
    for before in [
        Before::Nothing,
        Before::HouseholdReplaced,
        Before::PersonReplaced,
        Before::HouseholdGone,
    ] {
        goes_on_alike(way, before, 366);
    }
}

// The years take tens of minutes, so they are run by hand:
// `cargo test -p civ-sim --profile simcheck --test scenes going_on_alike:: -- --ignored`.

#[test]
#[ignore = "a year of life twice over, for each thing before it"]
fn a_household_resolved_year_goes_on_alike() {
    a_year_goes_on_alike(Way::HouseholdResolved);
}

#[test]
#[ignore = "a year of life twice over, for each thing before it"]
fn an_accelerated_year_goes_on_alike() {
    a_year_goes_on_alike(Way::Accelerated);
}

#[test]
#[ignore = "a year of life twice over, for each thing before it"]
fn a_detailed_year_goes_on_alike() {
    a_year_goes_on_alike(Way::Detailed);
}

/// What the rows are saved for: the same save read as one from before they were (schema 232),
/// whose households stand in id order, comes to live another life, where one read as it was saved
/// lives the same. They part on the first day one household takes what another would have, which
/// need not be the first.
#[test]
fn a_save_from_before_the_rows_were_kept_loads_and_goes_its_own_way() {
    let mut sim = lived(Way::HouseholdResolved, Before::HouseholdReplaced);
    let mut loaded = saved_and_loaded(&mut sim, persist::SCHEMA_V232);
    assert!(in_order(&household_rows(&loaded)) && in_order(&person_rows(&loaded)));
    assert!(loaded.people().households.free_rows().is_empty());
    assert_eq!(differing(&sim, &loaded), ["rows 0"], "as saved");
    let mut kept = saved_and_loaded(&mut sim, SAVE_SCHEMA_VERSION);
    let parted = (1..=7).find(|_| {
        for s in [&mut sim, &mut loaded, &mut kept] {
            live_a_day(s);
        }
        assert!(differing(&sim, &kept).is_empty(), "the rows were kept");
        differing(&sim, &loaded).contains(&"houses 0".to_owned())
    });
    println!("their households part on day {parted:?}");
    assert!(
        parted.is_some(),
        "the order households are lived in changes their days"
    );
}

/// Who stands in each row of a world: the people, the households, and the free rows of both in the
/// order they are to be filled.
type Rows = ([Vec<Option<PermanentId>>; 2], [Vec<u32>; 2]);

fn rows(sim: &Sim) -> Rows {
    let (people, households) = (&sim.people().people, &sim.people().households);
    (
        [
            people.rows().map(|p| p.map(|p| p.id)).collect(),
            households.rows().map(|h| h.map(|h| h.id)).collect(),
        ],
        [people.free_rows().to_vec(), households.free_rows().to_vec()],
    )
}

/// The rows were first kept at schema 234, and stay kept in a save of it whatever has come since:
/// nothing of the world differs, and its next day is the one it would have lived.
#[test]
fn a_save_of_the_schema_that_first_kept_the_rows_keeps_them() {
    let mut sim = lived(Way::HouseholdResolved, Before::HouseholdReplaced);
    let mut loaded = saved_and_loaded(&mut sim, persist::SCHEMA_V234);
    let none: Vec<String> = Vec::new();
    assert_eq!(differing(&sim, &loaded), none, "as saved");
    assert_eq!(rows(&loaded), rows(&sim));
    assert!(!in_order(&household_rows(&loaded)), "a row was reused");
    live_a_day(&mut sim);
    live_a_day(&mut loaded);
    assert_eq!(differing(&sim, &loaded), none, "a day on");
}

#[test]
fn everyone_stands_in_the_row_they_were_saved_in() {
    let mut sim = lived(Way::Accelerated, Before::HouseholdReplaced);
    // A gap of several rows, freed in an order that is not the rows' own.
    let old: Vec<PermanentId> = person_rows(&sim).into_iter().step_by(9).collect();
    for id in old.into_iter().rev() {
        sim.with_ctx_for_tests(|people, ctx| people.die_for_tests(ctx, id));
    }
    let free = sim.people().people.free_rows().to_vec();
    assert!(free.len() > 2 && !free.is_sorted());
    let loaded = saved_and_loaded(&mut sim, SAVE_SCHEMA_VERSION);
    assert_eq!(rows(&loaded), rows(&sim));
    assert_eq!(loaded.people().people.free_rows(), free);
}

/// A market opens at its settlement's first trade, so the younger of two settlements may have
/// the older market; what is reckoned over every market's trades goes through them in that order.
#[test]
fn markets_keep_the_order_they_opened_in() {
    let mut sim = world(768, vec![0]);
    let settlements: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
    assert_eq!(settlements.len(), 2);
    let goods = sim.rules().catalog.goods.len();
    let day = sim.now().day_index();
    sim.people_mut_for_tests().markets = settlements
        .iter()
        .rev()
        .map(|&s| Market::new(s, goods, day))
        .collect();
    let opened = |sim: &Sim| -> Vec<PermanentId> {
        let markets = &sim.people().markets;
        markets.iter().map(|m| m.settlement).collect()
    };
    let loaded = saved_and_loaded(&mut sim, SAVE_SCHEMA_VERSION);
    assert_eq!(opened(&loaded), opened(&sim));
    let older = saved_and_loaded(&mut sim, persist::SCHEMA_V232);
    assert_eq!(opened(&older), settlements, "listed by settlement");
}

/// A `rows` section: the households' rows and free rows, the people's, and the markets.
fn rows_section(
    (homes, homes_free): (&[u64], &[u32]),
    (people, people_free): (&[u64], &[u32]),
    markets: &[u64],
) -> Vec<u8> {
    let mut fbb = FlatBufferBuilder::new();
    let mut table = |ids: &[u64], free: &[u32]| {
        let ids = fbb.create_vector(ids);
        let free = fbb.create_vector(free);
        save::TableRowsSave::create(
            &mut fbb,
            &save::TableRowsSaveArgs {
                ids: Some(ids),
                free: Some(free),
            },
        )
    };
    let households = table(homes, homes_free);
    let people = table(people, people_free);
    let markets = fbb.create_vector(markets);
    let root = save::RowsSave::create(
        &mut fbb,
        &save::RowsSaveArgs {
            households: Some(households),
            people: Some(people),
            markets: Some(markets),
        },
    );
    fbb.finish(root, None);
    fbb.finished_data().to_vec()
}

/// Refusal, never repair (ADR-0002): rows that do not hold exactly the people and households the
/// save lists, or free rows that are not free, are a damaged save.
#[test]
fn a_save_whose_rows_disagree_with_its_people_is_refused() {
    let mut sim = village();
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("save dir");
    let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "rows").expect("saves");
    let info = SnapshotReader::open_file(&saved.path, Limits::default())
        .expect("opens")
        .info()
        .clone();
    let raw = |ids: Vec<PermanentId>| ids.into_iter().map(PermanentId::get).collect::<Vec<_>>();
    let (homes, people) = (raw(household_rows(&sim)), raw(person_rows(&sim)));
    let markets: Vec<u64> = sim
        .people()
        .markets
        .iter()
        .map(|m| m.settlement.get())
        .collect();
    let rows = homes.len() as u32;
    let mut sections = persist::encode_sections(&sim);
    let at = sections
        .iter()
        .position(|s| s.tag == SECTION_ROWS)
        .expect("the rows");
    let mut with = |bytes: Vec<u8>| {
        sections[at].bytes = bytes;
        load_sections(&info, &sections)
    };
    let good = (&homes[..], &[][..]);
    let ours = (&people[..], &[][..]);
    // As saved, and with a row free beside them.
    with(rows_section(good, ours, &markets)).expect("loads");
    let gap = [&homes[..], &[0]].concat();
    with(rows_section((&gap, &[rows]), ours, &markets)).expect("loads");
    let twice = [&homes[..], &homes[..1]].concat();
    let another = [&markets[..], &[u64::MAX]].concat();
    let damaged = [
        (
            "a household without a row",
            rows_section((&homes[1..], &[]), ours, &markets),
        ),
        (
            "a household in two rows",
            rows_section((&twice, &[]), ours, &markets),
        ),
        (
            "a person without a row",
            rows_section(good, (&people[1..], &[]), &markets),
        ),
        (
            "a free row with someone in it",
            rows_section((&homes, &[0]), ours, &markets),
        ),
        (
            "a free row past the last",
            rows_section((&homes, &[rows]), ours, &markets),
        ),
        (
            "a row free twice",
            rows_section((&gap, &[rows, rows]), ours, &markets),
        ),
        (
            "a market that is not there",
            rows_section(good, ours, &another),
        ),
    ];
    for (what, bytes) in damaged {
        let refused = with(bytes).expect_err(what);
        assert!(
            matches!(refused, LoadError::Malformed(_)),
            "{what}: {refused}"
        );
    }
    sections.remove(at);
    load_sections(&info, &sections).expect_err("no rows");
}
