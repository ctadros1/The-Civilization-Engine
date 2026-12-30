//! Cloth and soap, and the wants they meet (slice B05): a family that knows how makes itself
//! garments from cut reeds and new ones as they wear out, in either kind of day, and none while its
//! food is short; one that cannot buys them; and the pages say who goes without. How a want is
//! weighed at all is `worth.rs`.

use std::path::Path;
use std::sync::OnceLock;

use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_core::time::MINUTES_PER_DAY;
use civ_schema::wire::FactSubject;
use civ_sim::frames::facts::{Row, rows};
use civ_sim::{NewWorld, Sim};

const GARMENT: &str = "later:good/garment";
const BLANKET: &str = "later:good/blanket";

fn content() -> &'static ContentRegistry {
    static CONTENT: OnceLock<ContentRegistry> = OnceLock::new();
    CONTENT.get_or_init(|| {
        let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
            .expect("content/ is above the crate");
        civ_content::load(&root)
            .registry
            .expect("the content loads")
    })
}

/// A band of `people` a day after it settled.
fn world(content: &ContentRegistry, seed: u64, people: u32) -> Sim {
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Wants".to_owned(),
            seed,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 512,
            band_size: people,
            neighbours: Vec::new(),
            neighbours_known: false,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content,
        [5; 16],
    )
    .expect("generates");
    sim.advance_minutes(MINUTES_PER_DAY).expect("advances");
    sim
}

fn good(id: &str) -> usize {
    content().catalog.good_index(id).expect(id)
}

/// The largest household and its grown members.
fn a_household(sim: &Sim) -> (PermanentId, Vec<PermanentId>) {
    let now = sim.now();
    let hh = sim
        .people()
        .households
        .iter()
        .map(|(_, x)| x)
        .max_by_key(|x| (x.members.len(), std::cmp::Reverse(x.id)))
        .expect("a household");
    let grown = |m: &PermanentId| {
        let p = sim.people().person(*m);
        p.is_some_and(|p| p.age_years(now) >= 20.0)
    };
    (hh.id, hh.members.iter().copied().filter(grown).collect())
}

/// Sets what household `h` holds of each good named, by index.
fn set(sim: &mut Sim, h: PermanentId, amounts: &[(usize, f64)]) {
    let now = sim.now();
    let params = sim.rules().people.clone();
    let goods = sim.rules().catalog.goods.clone();
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == h {
            x.stores = civ_agents::population::stores_now(x, now, &params, &goods);
            x.stores.resize(goods.len(), 0.0);
            x.stores_at = now;
            for &(g, v) in amounts {
                x.stores[g] = v;
            }
        }
    }
}

#[test]
fn the_pages_say_who_goes_without_what_they_want_and_what_meets_it() {
    let mut sim = world(content(), 3, 30);
    let (h, _) = a_household(&sim);
    let hh = sim.people().household(h).expect("them");
    let (at_home, settlement) = (hh.members.len(), hh.settlement.expect("settled"));
    let all: usize = sim
        .people()
        .households
        .iter()
        .filter(|(_, x)| x.settlement == Some(settlement))
        .map(|(_, x)| x.members.len())
        .sum();
    assert!(at_home >= 3 && all > at_home, "{at_home} of {all}");
    let told = |sim: &Sim, subject: FactSubject, id: PermanentId, want: &str| -> Row {
        let key = format!("want.later:want/{want}");
        let rows = rows(sim, subject, id.get()).expect("rows");
        rows.into_iter().find(|r| r.key == key).expect("a want")
    };
    let here = |sim: &Sim, want: &str| {
        [
            told(sim, FactSubject::Household, h, want),
            told(sim, FactSubject::Settlement, settlement, want),
        ]
    };
    let none = here(&sim, "warmth_and_dress");
    for (row, people) in none.iter().zip([at_home, all]) {
        assert_eq!(row.value, format!("0 of {people}"));
        assert_eq!(row.unit, "people");
        assert!(row.why.contains("nothing held there"), "{}", row.why);
    }
    // A garment for one of them and a blanket between two more.
    set(&mut sim, h, &[(good(GARMENT), 1.0), (good(BLANKET), 1.0)]);
    let some = here(&sim, "warmth_and_dress");
    for (row, people) in some.iter().zip([at_home, all]) {
        assert_eq!(row.value, format!("3 of {people}"));
        let by = &row.why;
        assert!(by.contains("garment 1") && by.contains("blanket 1"), "{by}");
    }
    // Soap for more than there are serves nobody twice, and no neighbour.
    set(&mut sim, h, &[(good("later:good/soap"), 100.0)]);
    let clean = here(&sim, "cleanliness");
    assert_eq!(clean[0].value, format!("{at_home} of {at_home}"));
    assert_eq!(clean[1].value, format!("{at_home} of {all}"));
}
