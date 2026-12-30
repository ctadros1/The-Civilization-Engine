//! Firms (slice J, ADR-0006 §5): a household that makes a tool others want, and can make it for
//! fewer hours than they could, sets up a workshop for it. The workshop holds what it makes, its
//! owners put in what the work uses, it sells through the ledger and keeps books; goods stay
//! accounted for, observers see it, it survives a save and load, and it is given up when it sells
//! nothing for long.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::firm::{BookKind, Exit, Firm};
use civ_agents::history::ChronicleKind;
use civ_agents::market::Market;
use civ_agents::person::{Flow, Flows, Step, Target};
use civ_agents::{Population, population};
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_schema::{flatbuffers, wire};
use civ_sim::{NewWorld, Sim, frames, persist};
use commons_persist::{SaveDir, SaveKind};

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

fn new_world(seed: u64) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Workshops".to_owned(),
            seed,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 512,
            band_size: 0,
            neighbours: Vec::new(),
            neighbours_known: false,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content(),
        [7; 16],
    )
    .expect("generates")
}

/// Sets a household's stores of the goods given by content id.
fn set(sim: &mut Sim, household: PermanentId, kg: &[(&str, f64)]) {
    let goods = sim.rules().catalog.goods.clone();
    let pop = sim.people_mut_for_tests();
    let h = pop
        .households
        .iter_mut()
        .map(|(_, h)| h)
        .find(|h| h.id == household)
        .expect("household");
    for &(id, v) in kg {
        let g = goods.iter().position(|d| d.id == id).expect(id);
        h.stores[g] = v;
    }
}

/// Sets the level of a skill of everyone in a household.
fn set_skill(sim: &mut Sim, household: PermanentId, skill: usize, level: f64) {
    let pop = sim.people_mut_for_tests();
    for (_, p) in pop.people.iter_mut() {
        if p.household == household {
            p.set_skill(skill, level);
        }
    }
}

fn held(pop: &Population) -> (Vec<f64>, civ_agents::person::Flows) {
    (pop.goods_held(), pop.flows())
}

#[test]
fn a_skilled_household_sets_up_a_workshop_and_sells_what_it_makes() {
    let mut sim = new_world(3);
    sim.advance_minutes(24 * 60).expect("advances");
    let rules = sim.rules().clone();
    let goods = &rules.catalog.goods;
    let good = |id: &str| goods.iter().position(|d| d.id == id).expect(id);
    let sickle = good("core:good/sickle");
    let knapping = rules
        .catalog
        .skills
        .iter()
        .position(|k| k.id == "core:skill/knapping")
        .expect("knapping");
    let mut families: Vec<(usize, PermanentId)> = sim
        .people()
        .households
        .iter()
        .map(|(_, h)| (h.members.len(), h.id))
        .collect();
    families.sort_unstable_by(|a, b| b.cmp(a));
    let maker = families[0].1;
    // The maker: master knappers with flint and wood to spare and the sickles they need
    // themselves, no more.
    let now = sim.now();
    let ages: Vec<f64> = sim
        .people()
        .household(maker)
        .expect("maker")
        .members
        .iter()
        .filter_map(|m| sim.people().person(*m))
        .map(|p| p.age_years(now))
        .collect();
    let members = sim
        .people()
        .household(maker)
        .expect("maker")
        .members
        .clone();
    let knows = |t: usize| {
        members
            .iter()
            .any(|m| sim.people().person(*m).is_some_and(|p| p.knows(t)))
    };
    let wants = civ_agents::make::tool_wants_for(
        &rules.catalog,
        &ages,
        rules.people.family.independent_age,
        &knows,
    );
    set(
        &mut sim,
        maker,
        &[
            (
                "core:good/sickle",
                wants[sickle] + civ_agents::make::SPARE_TOOL,
            ),
            ("core:good/toolstone", 10.0),
            ("core:good/timber", 20.0),
        ],
    );
    set_skill(&mut sim, maker, knapping, 1.0);
    // Everyone else: no sickle, nothing to make one from, and grain to pay with.
    for &(_, other) in &families[1..] {
        set(
            &mut sim,
            other,
            &[
                ("core:good/sickle", 0.0),
                ("core:good/toolstone", 0.0),
                ("core:good/timber", 0.0),
                ("core:good/grain", 3000.0),
            ],
        );
        set_skill(&mut sim, other, knapping, 0.0);
    }
    let start = held(sim.people());
    let sold = |sim: &Sim| {
        sim.people().firms.iter().any(|f| {
            f.books
                .months
                .iter()
                .any(|m| m.amount(BookKind::Sold, sickle as u16) > 0.0)
        })
    };
    // Buyers keep asking for sickles nobody offers: demand on record (ADR-0006 §4), kept up as
    // if they went on asking, whether or not they would have found the flint to make their own.
    let settlement = sim
        .people()
        .household(maker)
        .and_then(|h| h.settlement)
        .expect("settled");
    let ask = |sim: &mut Sim| {
        let day = sim.now().day_index();
        let goods = sim.rules().catalog.goods.len();
        let pop = sim.people_mut_for_tests();
        if !pop.markets.iter().any(|m| m.settlement == settlement) {
            pop.markets.push(Market::new(settlement, goods, day));
        }
        let m = pop
            .markets
            .iter_mut()
            .find(|m| m.settlement == settlement)
            .expect("a market");
        if m.unmet[sickle] < 2.0 {
            m.record_unmet(
                sickle,
                2.0 - m.unmet[sickle],
                40.0 * (2.0 - m.unmet[sickle]),
            );
        }
    };
    for _ in 0..60 {
        if sold(&sim) {
            break;
        }
        ask(&mut sim);
        sim.advance_minutes(24 * 60).expect("advances");
    }
    let pop = sim.people();
    let firm = pop
        .firms
        .iter()
        .find(|f| f.owner == maker)
        .unwrap_or_else(|| panic!("no workshop; firms {:?}", pop.firms));
    let firm_id = firm.id;
    assert!(sold(&sim), "the workshop sold nothing: {:?}", firm.books);
    assert!(firm.is_open());
    assert_eq!(firm.lines, vec![sickle as u16]);
    // The chronicle notes it (other households may have set up workshops of their own).
    let opened = pop
        .chronicle
        .iter()
        .find(|e| e.kind == ChronicleKind::WorkshopOpened && e.firm == Some(firm.id))
        .expect("the chronicle notes it");
    assert_eq!(opened.firm, Some(firm.id));
    // Its books: what its owners put in and it used, what it made, sold and was paid.
    let total = |kind: BookKind, g: usize| -> f32 {
        firm.books
            .months
            .iter()
            .map(|m| m.amount(kind, g as u16))
            .sum()
    };
    let toolstone = good("core:good/toolstone");
    assert!(total(BookKind::Made, sickle) >= 1.0);
    assert!(total(BookKind::PutIn, toolstone) > 0.0);
    assert_eq!(
        total(BookKind::PutIn, toolstone),
        total(BookKind::Used, toolstone)
    );
    let paid: f32 = (0..goods.len()).map(|g| total(BookKind::Paid, g)).sum();
    assert!(paid > 0.0, "it was paid");
    assert!(firm.books.months.iter().any(|m| m.owner_h > 0.0));
    // The market remembers the workshop as the seller.
    assert_eq!(firm.settlement, Some(settlement));
    let market = pop.market(settlement).expect("a market");
    assert!(
        market
            .recent
            .iter()
            .any(|t| t.seller == firm.id && usize::from(t.good) == sickle)
    );
    // Every good is accounted for, the workshop's included.
    let end = held(pop);
    let gaps = population::unaccounted(goods.len(), (&start.0, &start.1), (&end.0, &end.1));
    assert!(gaps.is_empty(), "unaccounted for: {gaps:?}");

    // The observer sees it: in the list of workshops, on its page with its books, as the seller
    // in its market, and as a link in the chronicle.
    let rev = frames::firms::firms_rev(&sim);
    assert_ne!(rev, 0);
    let payload = frames::firms::firms_response(&sim);
    let list = flatbuffers::root::<wire::Response>(&payload)
        .expect("a response")
        .body_as_firms()
        .expect("workshops");
    assert_eq!(list.rev(), rev);
    let brief = list
        .firms()
        .expect("a list")
        .iter()
        .find(|b| b.id() == firm.id.get())
        .expect("listed");
    assert!(brief.open() && brief.owner() == maker.get());
    let name = brief.name().expect("a name");
    assert!(name.ends_with("'s sickle workshop"), "{name}");
    let record = brief.record().expect("its record");
    assert!(
        record.starts_with("Made ") && !record.ends_with("none."),
        "{record}"
    );
    assert_eq!(
        brief.lines().map(|l| l.iter().collect()),
        Some(vec![sickle as u16])
    );
    let payload = frames::firms::firm_response(&sim, firm.id.get()).expect("its page");
    let page = flatbuffers::root::<wire::Response>(&payload)
        .expect("a response")
        .body_as_firm_info()
        .expect("a page");
    assert_eq!(page.brief().map(|b| b.id()), Some(firm.id.get()));
    let entries = page.entries().expect("its books");
    assert_eq!(entries.len(), firm.books.entries.len());
    let sale = entries
        .iter()
        .find(|e| e.kind() == wire::BookKind::Sold)
        .expect("a sale in its books");
    let text = sale.text().expect("words");
    assert!(text.starts_with("Sold ") && text.contains(" to "), "{text}");
    assert_eq!(
        page.months().map(|m| m.len()),
        Some(firm.books.months.len())
    );
    assert!(frames::firms::firm_response(&sim, 0).is_err());
    let payload = frames::markets::markets_response(&sim);
    let info = flatbuffers::root::<wire::Response>(&payload)
        .expect("a response")
        .body_as_markets()
        .expect("markets")
        .markets()
        .expect("a list")
        .iter()
        .find(|m| m.settlement() == settlement.get())
        .expect("its market");
    let trade = info
        .recent()
        .expect("trades")
        .iter()
        .find(|t| t.seller() == firm.id.get())
        .expect("its sale");
    assert!(trade.seller_firm());
    let text = trade.text().expect("words");
    assert!(text.starts_with(name), "{text}");
    let payload = frames::people::chronicle_response(&sim, 0, 10_000);
    let linked = flatbuffers::root::<wire::Response>(&payload)
        .expect("a response")
        .body_as_chronicle()
        .expect("the chronicle")
        .entries()
        .expect("entries")
        .iter()
        .flat_map(|e| e.spans().into_iter().flatten())
        .any(|x| x.kind() == wire::SpanKind::Firm && x.id() == firm.id.get());
    assert!(linked, "the chronicle links the workshop");

    // It survives a save and load.
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("save dir");
    let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "firms").expect("saves");
    let mut loaded = persist::load(&saved.path, content()).expect("loads");
    let strip = |s: &Sim| {
        s.people()
            .firms
            .iter()
            .map(|f| {
                let mut f = f.clone();
                f.flows = Default::default();
                f
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(strip(&loaded), strip(&sim));

    // Months without a sale and its owners give it up: what it holds goes back to them.
    let id = firm_id;
    let long_ago = loaded.now().plus_minutes(-200 * 24 * 60);
    // Each night, a minute before the day's reviews, it has sold nothing for months (its owners
    // could make and sell another sickle in the day), until its review gives it up.
    for _ in 0..8 {
        let to_midnight = 24 * 60 - loaded.now().minute_of_day();
        loaded.advance_minutes(to_midnight - 1).expect("advances");
        {
            let pop = loaded.people_mut_for_tests();
            let f = pop.firms.iter_mut().find(|f| f.id == id).expect("firm");
            if f.is_open() {
                f.last_sale = Some(long_ago);
                f.founded = long_ago;
            }
        }
        loaded.advance_minutes(2).expect("the day's reviews come");
        if loaded.people().firm(id).is_some_and(|f| !f.is_open()) {
            break;
        }
    }
    let f = loaded.people().firm(id).expect("kept on record");
    assert_eq!(f.closed.map(|(_, why)| why), Some(Exit::Idle));
    assert!(f.stores.iter().all(|&kg| kg == 0.0), "{:?}", f.stores);
    assert!(f.offers.is_empty());
    assert!(
        loaded
            .people()
            .chronicle
            .iter()
            .any(|e| e.kind == ChronicleKind::WorkshopClosed && e.firm == Some(id))
    );
}

#[test]
fn a_workshop_posts_a_wage_and_pays_those_who_take_the_work() {
    // ADR-0006 §5, research 08-10 §1.3: a workshop with more wanted of it than it holds posts a
    // wage on its own; people of a household short of food take work that pays well enough in
    // grain, and it pays them through the ledger for the time they worked.
    let mut sim = new_world(3);
    sim.advance_minutes(24 * 60).expect("advances");
    let rules = sim.rules().clone();
    let goods = &rules.catalog.goods;
    let good = |id: &str| goods.iter().position(|d| d.id == id).expect(id);
    let (sickle, grain) = (good("core:good/sickle"), good("core:good/grain"));
    let knapping = rules
        .catalog
        .skills
        .iter()
        .position(|k| k.id == "core:skill/knapping")
        .expect("knapping");
    let mut families: Vec<(usize, PermanentId)> = sim
        .people()
        .households
        .iter()
        .map(|(_, h)| (h.members.len(), h.id))
        .collect();
    families.sort_unstable_by(|a, b| b.cmp(a));
    let maker = families[0].1;
    let now = sim.now();
    let ages: Vec<f64> = sim
        .people()
        .household(maker)
        .expect("maker")
        .members
        .iter()
        .filter_map(|m| sim.people().person(*m))
        .map(|p| p.age_years(now))
        .collect();
    let members = sim
        .people()
        .household(maker)
        .expect("maker")
        .members
        .clone();
    let knows = |t: usize| {
        members
            .iter()
            .any(|m| sim.people().person(*m).is_some_and(|p| p.knows(t)))
    };
    let wants = civ_agents::make::tool_wants_for(
        &rules.catalog,
        &ages,
        rules.people.family.independent_age,
        &knows,
    );
    // The workshop's household: master knappers with flint and wood, and grain to pay with.
    set(
        &mut sim,
        maker,
        &[
            (
                "core:good/sickle",
                wants[sickle] + civ_agents::make::SPARE_TOOL,
            ),
            ("core:good/toolstone", 30.0),
            ("core:good/timber", 50.0),
            ("core:good/grain", 4000.0),
        ],
    );
    set_skill(&mut sim, maker, knapping, 1.0);
    // Its neighbours: no sickle, nothing to make one from, and no food.
    for &(_, other) in &families[1..] {
        set(
            &mut sim,
            other,
            &[
                ("core:good/sickle", 0.0),
                ("core:good/toolstone", 0.0),
                ("core:good/timber", 0.0),
                ("core:good/grain", 0.0),
                ("core:good/provisions", 0.0),
            ],
        );
    }
    let settlement = sim
        .people()
        .household(maker)
        .and_then(|h| h.settlement)
        .expect("settled");
    let ask = |sim: &mut Sim| {
        let day = sim.now().day_index();
        let goods = sim.rules().catalog.goods.len();
        let pop = sim.people_mut_for_tests();
        if !pop.markets.iter().any(|m| m.settlement == settlement) {
            pop.markets.push(Market::new(settlement, goods, day));
        }
        let m = pop
            .markets
            .iter_mut()
            .find(|m| m.settlement == settlement)
            .expect("a market");
        if m.unmet[sickle] < 4.0 {
            m.record_unmet(
                sickle,
                4.0 - m.unmet[sickle],
                40.0 * (4.0 - m.unmet[sickle]),
            );
        }
    };
    // Until it posts a wage of its own.
    let posted = |sim: &Sim| {
        sim.people()
            .firms
            .iter()
            .find(|f| f.owner == maker)
            .and_then(|f| f.wage)
            .filter(|w| w.hours >= 1.0)
    };
    for _ in 0..40 {
        if posted(&sim).is_some() {
            break;
        }
        ask(&mut sim);
        sim.advance_minutes(24 * 60).expect("advances");
    }
    let first = posted(&sim).expect("the workshop posted a wage");
    assert!(first.per_hour > 0.0 && first.hour_h > 0.0);
    // Then, paying two kilograms of grain an hour, it finds hands.
    let generous = |sim: &mut Sim| {
        let pop = sim.people_mut_for_tests();
        if let Some(w) = pop
            .firms
            .iter_mut()
            .find(|f| f.owner == maker)
            .and_then(|f| f.wage.as_mut())
        {
            w.pay = grain as u16;
            w.per_hour = 2.0;
            w.hours = w.hours.max(w.taken + 6.0);
        }
    };
    let start = held(sim.people());
    // What its workshop has paid in wages, by its own books, as the hours it hired are (§8 36,
    // twenty-sixth: with rain on the open hearth another workshop of this village pays its own
    // hands in grain before this one does, and every workshop's wages summed were then that
    // one's, set against this one's hours).
    let paid_out = |sim: &Sim| {
        sim.people()
            .firms
            .iter()
            .filter(|f| f.owner == maker)
            .flat_map(|f| f.books.months.iter())
            .map(|m| m.amount(BookKind::Wages, grain as u16))
            .sum::<f32>()
    };
    for _ in 0..30 {
        if paid_out(&sim) > 0.0 {
            break;
        }
        ask(&mut sim);
        generous(&mut sim);
        sim.advance_minutes(24 * 60).expect("advances");
    }
    // Its weekly review may have set its wage again since; the page shows the wage it posts.
    generous(&mut sim);
    let pop = sim.people();
    let firm = pop
        .firms
        .iter()
        .find(|f| f.owner == maker)
        .expect("the workshop");
    let paid = paid_out(&sim);
    let hours: f32 = firm.books.months.iter().map(|m| m.hired_h).sum();
    assert!(
        paid > 0.0,
        "nobody took the work: wage {:?}, books {:?}",
        firm.wage,
        firm.books.months
    );
    assert!(
        (paid - 2.0 * hours).abs() <= 1e-3 * paid.max(1.0),
        "paid {paid} kg for {hours} h"
    );
    let worker = firm
        .books
        .entries
        .iter()
        .find(|e| e.kind == BookKind::Wages)
        .and_then(|e| e.other)
        .expect("a worker's household");
    assert_ne!(worker, maker);
    assert!(pop.transfers.get(civ_agents::Channel::Wage, grain) > 0.0);
    assert!(firm.is_open(), "it could pay what it owed");
    // The observer sees its wage and what it paid.
    let payload = frames::firms::firm_response(&sim, firm.id.get()).expect("its page");
    let page = flatbuffers::root::<wire::Response>(&payload)
        .expect("a response")
        .body_as_firm_info()
        .expect("a page");
    let wage = page.wage().expect("its wage");
    assert_eq!((wage.pay(), wage.per_hour()), (grain as u16, 2.0));
    let text = wage.text().expect("words");
    assert!(text.starts_with("Pays 2.0 kg of grain an hour"), "{text}");
    // The page lists its books newest first.
    let wages = page
        .entries()
        .expect("its books")
        .iter()
        .find(|e| e.kind() == wire::BookKind::Wages)
        .expect("wages in its books");
    let newest = firm
        .books
        .entries
        .iter()
        .rev()
        .find(|e| e.kind == BookKind::Wages)
        .and_then(|e| e.other)
        .expect("a worker's household");
    assert_eq!(wages.other(), newest.get());
    let text = wages.text().expect("words");
    assert!(
        text.starts_with("Paid ") && text.ends_with(" in wages."),
        "{text}"
    );
    assert!(
        page.months()
            .expect("months")
            .iter()
            .any(|m| m.hired_h() > 0.0)
    );
    let end = held(pop);
    let gaps = population::unaccounted(goods.len(), (&start.0, &start.1), (&end.0, &end.1));
    assert!(gaps.is_empty(), "unaccounted for: {gaps:?}");
}

/// The village of seed 3 a day in, its largest household master knappers with flint, wood and
/// grain, its neighbours with no sickle, nothing to make one from and no food: the knappers' id.
fn knappers(sim: &mut Sim) -> PermanentId {
    let rules = sim.rules().clone();
    let goods = &rules.catalog.goods;
    let sickle = goods
        .iter()
        .position(|d| d.id == "core:good/sickle")
        .expect("sickle");
    let knapping = rules
        .catalog
        .skills
        .iter()
        .position(|k| k.id == "core:skill/knapping")
        .expect("knapping");
    let mut families: Vec<(usize, PermanentId)> = sim
        .people()
        .households
        .iter()
        .map(|(_, h)| (h.members.len(), h.id))
        .collect();
    families.sort_unstable_by(|a, b| b.cmp(a));
    let maker = families[0].1;
    let now = sim.now();
    let members = sim
        .people()
        .household(maker)
        .expect("maker")
        .members
        .clone();
    let ages: Vec<f64> = members
        .iter()
        .filter_map(|m| sim.people().person(*m))
        .map(|p| p.age_years(now))
        .collect();
    let knows = |t: usize| {
        members
            .iter()
            .any(|m| sim.people().person(*m).is_some_and(|p| p.knows(t)))
    };
    let wants = civ_agents::make::tool_wants_for(
        &rules.catalog,
        &ages,
        rules.people.family.independent_age,
        &knows,
    );
    set(
        sim,
        maker,
        &[
            (
                "core:good/sickle",
                wants[sickle] + civ_agents::make::SPARE_TOOL,
            ),
            ("core:good/toolstone", 30.0),
            ("core:good/timber", 50.0),
            ("core:good/grain", 4000.0),
        ],
    );
    set_skill(sim, maker, knapping, 1.0);
    for &(_, other) in &families[1..] {
        set(
            sim,
            other,
            &[
                ("core:good/sickle", 0.0),
                ("core:good/toolstone", 0.0),
                ("core:good/timber", 0.0),
                ("core:good/grain", 0.0),
                ("core:good/provisions", 0.0),
            ],
        );
    }
    maker
}

/// Its settlement asks for `n` sickles nobody offers (ADR-0006 §4).
fn ask_for_sickles(sim: &mut Sim, settlement: PermanentId, n: f64) {
    let day = sim.now().day_index();
    let goods = sim.rules().catalog.goods.clone();
    let sickle = goods
        .iter()
        .position(|d| d.id == "core:good/sickle")
        .expect("sickle");
    let pop = sim.people_mut_for_tests();
    if !pop.markets.iter().any(|m| m.settlement == settlement) {
        pop.markets.push(Market::new(settlement, goods.len(), day));
    }
    let m = pop
        .markets
        .iter_mut()
        .find(|m| m.settlement == settlement)
        .expect("a market");
    if m.unmet[sickle] < n {
        m.record_unmet(sickle, n - m.unmet[sickle], 40.0 * (n - m.unmet[sickle]));
    }
}

#[test]
fn a_workshop_in_a_building_of_its_own_hires_there() {
    // ADR-0009 §7: once a firm's workshop building has its roof on, the hands it hires walk
    // there, not to its owners' home.
    let mut sim = new_world(3);
    sim.advance_minutes(24 * 60).expect("advances");
    let maker = knappers(&mut sim);
    let (settlement, home) = {
        let h = sim.people().household(maker).expect("maker");
        (h.settlement.expect("settled"), h.home)
    };
    let grain = sim
        .rules()
        .catalog
        .goods
        .iter()
        .position(|d| d.id == "core:good/grain")
        .expect("grain");
    let firm_of = |sim: &Sim| {
        sim.people()
            .firms
            .iter()
            .find(|f| f.owner == maker && f.is_open())
            .map(|f| f.id)
    };
    for _ in 0..40 {
        if firm_of(&sim).is_some() {
            break;
        }
        ask_for_sickles(&mut sim, settlement, 4.0);
        sim.advance_minutes(24 * 60).expect("advances");
    }
    let firm = firm_of(&sim).expect("a workshop is set up");
    // Its building, finished, 15 m east of the knappers' home.
    let catalog = sim.rules().catalog.clone();
    let def = &catalog.buildings[catalog
        .building_index("core:building/workshop")
        .expect("the workshop program")];
    let shape = civ_agents::build::Shape::Bays {
        bays: 2,
        storeys: 1,
        lofts: 0,
    };
    let spec = civ_agents::build::design_shape(
        def,
        &catalog.goods,
        shape,
        (home.0 + 15.0, home.1),
        Some(home),
    )
    .expect("designed");
    let site = civ_agents::build::centre_m(&spec);
    let id = sim
        .place_building_for_tests(maker, spec, civ_grammar::Stage::ALL.len() as u8)
        .expect("placed");
    for b in sim.land_mut_for_tests().buildings.iter_mut() {
        if b.id == id {
            b.firm = Some(firm);
        }
    }
    assert_eq!(
        sim.people().firm_site(sim.land(), &catalog, firm),
        Some(site)
    );
    // Someone of another household at work for it, walking there.
    let hired_there = |sim: &Sim| {
        sim.people().people.iter().any(|(_, p)| {
            p.household != maker
                && p.act.target == Target::Firm(firm)
                && p.act.steps.first() == Some(&Step::Walk { to: site })
        })
    };
    let generous = |sim: &mut Sim| {
        if let Some(w) = sim
            .people_mut_for_tests()
            .firms
            .iter_mut()
            .find(|f| f.id == firm)
            .and_then(|f| f.wage.as_mut())
        {
            w.pay = grain as u16;
            w.per_hour = 2.0;
            w.hours = w.hours.max(w.taken + 6.0);
        }
    };
    // Paying two kilograms of grain an hour, it hires, and those it hires walk there (its owners'
    // own work for it goes there too: see civ-agents' decide tests).
    let mut hired = false;
    for hour in 0..(40 * 24) {
        if hour % 24 == 0 {
            ask_for_sickles(&mut sim, settlement, 4.0);
        }
        generous(&mut sim);
        sim.advance_minutes(60).expect("advances");
        if hired_there(&sim) {
            hired = true;
            break;
        }
    }
    assert!(hired, "nobody hired walked there");
    // It saw them at work, and nobody works for it at its owners' home.
    let f = sim.people().firm(firm).expect("the firm");
    assert!(f.most_at_once >= 1);
    for (_, p) in sim.people().people.iter() {
        if p.act.target == Target::Firm(firm) {
            assert_ne!(p.act.steps.first(), Some(&Step::Walk { to: home }));
        }
    }
}

#[test]
fn a_workshop_holds_its_kiln_wears_it_on_its_books_and_draws_it_back_when_it_closes() {
    // M10a slice DQ, ADR-0033 §4 (ADR-0006 §5 as decided): a firm holds its fixed tools and
    // stations, its recipes wear them on its books, and they pass back to its owners with the rest
    // of its stores when it closes.
    let mut sim = new_world(3);
    sim.advance_minutes(24 * 60).expect("advances");
    let rules = sim.rules().clone();
    let goods = &rules.catalog.goods;
    let good = |id: &str| goods.iter().position(|d| d.id == id).expect(id);
    let (kiln, brick, axe) = (
        good("core:good/kiln"),
        good("core:good/brick"),
        good("core:good/axe"),
    );
    let fire = rules
        .catalog
        .activities
        .iter()
        .position(|a| a.id == "core:activity/fire_bricks")
        .expect("fire_bricks");
    let now = sim.now();
    let (maker, who) = sim
        .people()
        .households
        .iter()
        .find_map(|(_, h)| {
            let grown = h.members.iter().copied().find(|&m| {
                sim.people()
                    .person(m)
                    .is_some_and(|p| p.age_years(now) >= 20.0)
            })?;
            Some((h.id, grown))
        })
        .expect("a household with a grown member");
    set(
        &mut sim,
        maker,
        &[
            ("core:good/kiln", 1.0),
            ("core:good/clay", 400.0),
            ("core:good/firewood", 400.0),
        ],
    );
    let firm = sim
        .with_ctx_for_tests(|pop, ctx| pop.found_firm_for_tests(ctx, maker, who, brick))
        .expect("a workshop");
    let kilns = |sim: &Sim| {
        (
            sim.people().household(maker).expect("maker").stores[kiln],
            // A closed workshop keeps no stores.
            sim.people()
                .firm(firm)
                .expect("firm")
                .stores
                .get(kiln)
                .copied()
                .unwrap_or(0.0),
        )
    };
    // Something that is not a fixed tool is never a station.
    assert!(!sim.with_ctx_for_tests(|pop, ctx| pop.put_in_station(ctx, firm, axe, 1.0)));
    // The owners put their kiln in: it is the workshop's now, on its books.
    assert!(sim.with_ctx_for_tests(|pop, ctx| pop.put_in_station(ctx, firm, kiln, 1.0)));
    assert_eq!(kilns(&sim), (0.0, 1.0));
    let (before, flows_before) = held(sim.people());
    // A session firing bricks for it wears its kiln, not the owners' (they have none), and makes
    // its bricks.
    sim.with_ctx_for_tests(|pop, ctx| pop.firm_make_for_tests(ctx, who, fire, 480, firm));
    let (home, shop) = kilns(&sim);
    assert_eq!(home, 0.0);
    assert!(shop < 1.0 && shop > 0.9, "the kiln wore: {shop}");
    let f = sim.people().firm(firm).expect("firm");
    assert!(f.stores[brick] > 0.0, "bricks were made");
    assert!(
        f.books
            .entries
            .iter()
            .any(|e| e.kind == BookKind::Used && usize::from(e.good) == kiln),
        "the wear is on its books"
    );
    // Every good is accounted for: what is held now is what was held and what the flows say.
    let (after, flows_after) = held(sim.people());
    let net = |f: &civ_agents::person::Flows, g: usize| f.net(g);
    for g in [kiln, brick] {
        let change = after[g] - before[g];
        let flowed = net(&flows_after, g) - net(&flows_before, g);
        assert!(
            (change - flowed).abs() < 1e-6,
            "{}: {change} held against {flowed} flowed",
            goods[g].id
        );
    }
    // Saved and loaded, the station is the workshop's, to the byte.
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "kiln").expect("saves");
    let mut sim = persist::load(&saved.path, content()).expect("loads");
    assert_eq!(kilns(&sim), (home, shop));
    // Closed, the workshop draws its kiln back to its owners with the rest of its stores.
    sim.with_ctx_for_tests(|pop, ctx| pop.close_firm_for_tests(ctx, firm, Exit::Idle));
    assert_eq!(kilns(&sim), (shop, 0.0));
}

#[test]
fn a_works_of_two_lines_smelts_in_a_batch_and_forges_its_own_blooms_into_bar() {
    // M10a slice DQ, ADR-0033 §2 and §4: a works keeps goods in progress between its lines
    // (bloom, then bar), takes them from its own stock before its owners put any in, and a batch
    // worked for it runs and is opened in its own stores, saved with it.
    let mut sim = new_world(3);
    sim.advance_minutes(24 * 60).expect("advances");
    let rules = sim.rules().clone();
    let goods = &rules.catalog.goods;
    let good = |id: &str| goods.iter().position(|d| d.id == id).expect(id);
    let (ore, charcoal, bloom, iron) = (
        good("core:good/iron_ore"),
        good("core:good/charcoal"),
        good("core:good/iron_bloom"),
        good("core:good/iron"),
    );
    let act = |id: &str| {
        rules
            .catalog
            .activities
            .iter()
            .position(|a| a.id == id)
            .expect(id)
    };
    let (smelt, forge) = (
        act("core:activity/smelt_iron"),
        act("core:activity/forge_bar"),
    );
    let now = sim.now();
    let (maker, who) = sim
        .people()
        .households
        .iter()
        .find_map(|(_, h)| {
            let grown = h.members.iter().copied().find(|&m| {
                sim.people()
                    .person(m)
                    .is_some_and(|p| p.age_years(now) >= 20.0)
            })?;
            Some((h.id, grown))
        })
        .expect("a household with a grown member");
    for t in ["core:technique/bloomery", "core:technique/forging"] {
        sim.introduce_technique(who, t, false).expect("introduced");
    }
    set(
        &mut sim,
        maker,
        &[
            ("core:good/iron_ore", 100.0),
            ("core:good/charcoal", 300.0),
            ("core:good/iron_bloom", 0.0),
            ("core:good/iron", 0.0),
        ],
    );
    let firm = sim
        .with_ctx_for_tests(|pop, ctx| pop.found_firm_for_tests(ctx, maker, who, bloom))
        .expect("a works");
    {
        let pop = sim.people_mut_for_tests();
        let f = pop.firms.iter_mut().find(|f| f.id == firm).expect("firm");
        assert!(f.add_line(iron as u16), "bar is its second line");
        assert!(!f.add_line(iron as u16), "only once");
    }
    let stock = |sim: &Sim, g: usize| {
        (
            sim.people().household(maker).expect("maker").stores[g],
            sim.people().firm(firm).expect("firm").stores[g],
        )
    };
    // Charging its furnace takes its owners' ore and charcoal and starts its batch; no bloom yet.
    sim.with_ctx_for_tests(|pop, ctx| pop.firm_make_for_tests(ctx, who, smelt, 480, firm));
    let batches = sim.people().firm(firm).expect("firm").batches.clone();
    assert_eq!(batches.len(), 1, "one smelt under way");
    let units = batches[0].units;
    assert!(units > 0.0);
    assert!((stock(&sim, ore).0 - (100.0 - 8.0 * units)).abs() < 1e-6);
    assert_eq!(stock(&sim, bloom), (0.0, 0.0));
    assert!(
        sim.people()
            .household(maker)
            .expect("maker")
            .batches
            .is_empty()
    );
    // Saved and loaded, its batch is its own, to the byte.
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "works").expect("saves");
    let mut sim = persist::load(&saved.path, content()).expect("loads");
    assert_eq!(sim.people().firm(firm).expect("firm").batches, batches);
    // The next day a session opens it into the works' stores and charges the furnace again.
    sim.advance_minutes(24 * 60).expect("advances");
    sim.with_ctx_for_tests(|pop, ctx| pop.firm_make_for_tests(ctx, who, smelt, 480, firm));
    let (home, shop) = stock(&sim, bloom);
    assert_eq!(home, 0.0);
    assert!((shop - units).abs() < 1e-9, "{shop} of a bloom of {units}");
    // Forging bar takes its own blooms, not its owners' (they have none), and their charcoal.
    let coal_before = stock(&sim, charcoal).0;
    sim.with_ctx_for_tests(|pop, ctx| pop.firm_make_for_tests(ctx, who, forge, 480, firm));
    let (_, bar) = stock(&sim, iron);
    assert!(bar > 0.0, "bar was forged");
    let (home, left) = stock(&sim, bloom);
    assert_eq!(home, 0.0);
    assert!(
        (shop - left - 1.25 * bar).abs() < 1e-6,
        "{shop} to {left} for {bar}"
    );
    assert!((coal_before - stock(&sim, charcoal).0 - 8.0 * bar).abs() < 1e-6);
    let f = sim.people().firm(firm).expect("firm");
    assert!(
        f.books
            .entries
            .iter()
            .any(|e| e.kind == BookKind::Used && usize::from(e.good) == bloom && e.other.is_none()),
        "its own blooms used, not put in"
    );
}

#[test]
fn a_mill_grinds_what_its_wheel_turns_more_when_the_river_runs_and_none_when_it_is_dry() {
    // M10a slice DR, ADR-0033 §5: a powered recipe makes the least of what its hands, its inputs
    // and its installations' power over the session allow; a dry month idles the mill.
    let mut sim = new_world(3);
    sim.advance_minutes(24 * 60).expect("advances");
    let rules = sim.rules().clone();
    let goods = &rules.catalog.goods;
    let good = |id: &str| goods.iter().position(|d| d.id == id).expect(id);
    let (wheel, flour) = (good("core:good/water_wheel"), good("core:good/flour"));
    let mill = rules
        .catalog
        .activities
        .iter()
        .position(|a| a.id == "core:activity/grind_grain_water")
        .expect("grind_grain_water");
    let kwh = rules
        .catalog
        .recipes
        .iter()
        .find(|r| r.id == "core:recipe/grind_grain_water")
        .expect("recipe")
        .kwh_per_unit;
    let now = sim.now();
    let (miller, who) = sim
        .people()
        .households
        .iter()
        .find_map(|(_, h)| {
            let grown = h.members.iter().copied().find(|&m| {
                sim.people()
                    .person(m)
                    .is_some_and(|p| p.age_years(now) >= 20.0)
            })?;
            Some((h.id, grown))
        })
        .expect("a household with a grown member");
    set(
        &mut sim,
        miller,
        &[("core:good/water_wheel", 1.0), ("core:good/grain", 5000.0)],
    );
    let firm = sim
        .with_ctx_for_tests(|pop, ctx| pop.found_firm_for_tests(ctx, miller, who, flour))
        .expect("a mill");
    assert!(sim.with_ctx_for_tests(|pop, ctx| pop.put_in_station(ctx, firm, wheel, 1.0)));
    // Its installation: a wheel at reach 0 falling half a metre, its headrace carrying 0.5 m³/s.
    let reach = 0u32;
    sim.land_mut_for_tests()
        .installations
        .push(civ_land::power::Installation {
            id: PermanentId::from_raw(9_000_002).expect("id"),
            reach,
            at: [0.0, 0.0],
            head_m: 0.5,
            race_m3s: 0.5,
            efficiency: 0.3,
            rated_kw: 3.0,
            owner: firm,
            building: None,
        });
    let share = sim.rules().land.ditches.max_share;
    let ground = |sim: &mut Sim, discharge: f32| {
        sim.land_mut_for_tests().reach_discharges[reach as usize] = discharge;
        let before = sim.people().firm(firm).expect("firm").stores[flour];
        sim.with_ctx_for_tests(|pop, ctx| pop.firm_make_for_tests(ctx, who, mill, 600, firm));
        sim.people().firm(firm).expect("firm").stores[flour] - before
    };
    let by_power = |discharge: f64| {
        let q = (share * discharge).min(0.5);
        (9.81 * q * 0.5 * 0.3).min(3.0) * 10.0 / kwh * 0.98
    };
    // A full river: the wheel's power over ten hours, not the hands', sets what is ground.
    let full = ground(&mut sim, 5.0);
    assert!(
        (full - by_power(5.0)).abs() < 1e-6,
        "{full} against {}",
        by_power(5.0)
    );
    // A low one: less, by its share of the flow.
    let low = ground(&mut sim, 0.4);
    assert!(
        (low - by_power(0.4)).abs() < 1e-6,
        "{low} against {}",
        by_power(0.4)
    );
    assert!(low < full);
    // A dry one idles the mill.
    assert_eq!(ground(&mut sim, 0.0), 0.0);
    // Its wheel wore on its own books.
    assert!(sim.people().firm(firm).expect("firm").stores[wheel] < 1.0);
}

/// Lime is burnt by somebody who has never tended a kiln (F01): a day at it leaves quicklime, of
/// its stone and its wood, where a burn once took a day's work before the first kilogram.
#[test]
fn a_beginner_burns_lime_in_a_day() {
    let mut sim = new_world(3);
    sim.advance_minutes(24 * 60).expect("advances");
    let rules = sim.rules().clone();
    let (goods, skills) = (&rules.catalog.goods, &rules.catalog.skills);
    let good = |id: &str| goods.iter().position(|d| d.id == id).expect(id);
    let (kiln, stone, wood, lime) = (
        good("core:good/kiln"),
        good("core:good/stone"),
        good("core:good/firewood"),
        good("core:good/quicklime"),
    );
    let burn = rules
        .catalog
        .activities
        .iter()
        .position(|a| a.id == "core:activity/burn_lime")
        .expect("burn_lime");
    let minutes = rules.catalog.activities[burn].max_minutes;
    let pottery = skills
        .iter()
        .position(|s| s.id == "core:skill/pottery")
        .expect("pottery");
    let now = sim.now();
    let (maker, who) = sim
        .people()
        .households
        .iter()
        .find_map(|(_, h)| {
            let grown = h.members.iter().copied().find(|&m| {
                sim.people()
                    .person(m)
                    .is_some_and(|p| (20.0..45.0).contains(&p.age_years(now)))
            })?;
            Some((h.id, grown))
        })
        .expect("a household with a grown member");
    set_skill(&mut sim, maker, pottery, 0.0);
    set(
        &mut sim,
        maker,
        &[
            ("core:good/kiln", 1.0),
            ("core:good/stone", 1_000.0),
            ("core:good/firewood", 1_000.0),
        ],
    );
    let firm = sim
        .with_ctx_for_tests(|pop, ctx| pop.found_firm_for_tests(ctx, maker, who, lime))
        .expect("a workshop");
    assert!(sim.with_ctx_for_tests(|pop, ctx| pop.put_in_station(ctx, firm, kiln, 1.0)));
    let has = |sim: &Sim, g: usize| {
        let at = |s: &[f64]| s.get(g).copied().unwrap_or(0.0);
        at(&sim.people().household(maker).expect("maker").stores)
            + at(&sim.people().firm(firm).expect("firm").stores)
    };
    let before = [stone, wood, lime].map(|g| has(&sim, g));
    sim.with_ctx_for_tests(|pop, ctx| {
        pop.firm_make_for_tests(ctx, who, burn, minutes, firm);
    });
    let [took, burnt, made] = {
        let after = [stone, wood, lime].map(|g| has(&sim, g));
        [
            before[0] - after[0],
            before[1] - after[1],
            after[2] - before[2],
        ]
    };
    eprintln!("{made:.0} kg of quicklime of {took:.0} kg of stone and {burnt:.0} kg of wood");
    assert!(made > 100.0, "{made} kg of quicklime in {minutes} minutes");
    assert!((took - 2.0 * made).abs() < 0.5, "{took} kg of stone");
    assert!((burnt - 150.0).abs() < 1.0, "{burnt} kg of wood");
}

/// Coverage (backlog E; ADR-0006 §5): a workshop passes with its owners' household: their people
/// joining another household, the workshop stays open, its stores and stations with it, and is
/// the other household's from that day.
#[test]
fn a_workshop_passes_to_the_household_its_owners_people_join() {
    let mut sim = new_world(3);
    sim.advance_minutes(24 * 60).expect("advances");
    let rules = sim.rules().clone();
    let goods = &rules.catalog.goods;
    let good = |id: &str| goods.iter().position(|d| d.id == id).expect(id);
    let (kiln, brick) = (good("core:good/kiln"), good("core:good/brick"));
    let now = sim.now();
    let grown_of = |sim: &Sim, h: &civ_agents::person::Household| {
        h.members.iter().copied().find(|&m| {
            sim.people()
                .person(m)
                .is_some_and(|p| p.age_years(now) >= 20.0)
        })
    };
    let mut pairs = sim
        .people()
        .households
        .iter()
        .filter_map(|(_, h)| Some((h.id, grown_of(&sim, h)?)));
    let (maker, who) = pairs.next().expect("a household with a grown member");
    let (heir, _) = pairs.next().expect("another");
    drop(pairs);
    set(
        &mut sim,
        maker,
        &[
            ("core:good/kiln", 1.0),
            ("core:good/clay", 400.0),
            ("core:good/firewood", 400.0),
        ],
    );
    let firm = sim
        .with_ctx_for_tests(|pop, ctx| pop.found_firm_for_tests(ctx, maker, who, brick))
        .expect("a workshop");
    assert!(sim.with_ctx_for_tests(|pop, ctx| pop.put_in_station(ctx, firm, kiln, 1.0)));
    sim.advance_minutes(60).expect("advances");
    let joined = sim.now();
    sim.with_ctx_for_tests(|pop, ctx| pop.merge_household_for_tests(ctx, maker, heir));
    assert!(sim.people().household(maker).is_none());
    let f = sim.people().firm(firm).expect("the workshop");
    assert!(f.is_open(), "it stays open");
    assert_eq!((f.owner, f.owner_since), (heir, joined));
    assert_eq!(f.stores[kiln], 1.0, "its station with it");
}

/// Coverage (backlog E; ADR-0006 §5): a workshop whose owners' household ends with nobody to go
/// to closes, its owner gone: in a household none of whose people has living kin elsewhere (the
/// founders' families of this world, their parents and children all within it), its people die,
/// the youngest first, and the workshop is closed as its owner gone.
#[test]
fn a_workshop_whose_owners_end_with_no_heir_closes_as_its_owner_gone() {
    use std::collections::BTreeSet;
    let mut sim = new_world(3);
    sim.advance_minutes(24 * 60).expect("advances");
    let rules = sim.rules().clone();
    let brick = rules
        .catalog
        .goods
        .iter()
        .position(|d| d.id == "core:good/brick")
        .expect("brick");
    let now = sim.now();
    // Everyone a person is linked to through parents and children, a few steps out.
    let kin = |sim: &Sim, from: PermanentId| -> BTreeSet<PermanentId> {
        let records = &sim.people().records;
        let mut seen: BTreeSet<PermanentId> = [from].into();
        let mut layer = vec![from];
        for _ in 0..8 {
            let mut next = Vec::new();
            for &x in &layer {
                let mut near: Vec<PermanentId> = Vec::new();
                if let Some(r) = records.get(&x) {
                    near.extend(r.mother);
                    near.extend(r.father);
                }
                near.extend(
                    records
                        .values()
                        .filter(|r| r.mother == Some(x) || r.father == Some(x))
                        .map(|r| r.id),
                );
                for n in near {
                    if seen.insert(n) {
                        next.push(n);
                    }
                }
            }
            layer = next;
        }
        seen
    };
    let lone = sim
        .people()
        .households
        .iter()
        .map(|(_, h)| h)
        .filter(|h| !h.members.is_empty())
        .filter(|h| {
            h.members.iter().all(|&m| {
                kin(&sim, m)
                    .into_iter()
                    .all(|k| sim.people().person(k).is_none_or(|p| p.household == h.id))
            })
        })
        .filter_map(|h| {
            let grown = h.members.iter().copied().find(|&m| {
                sim.people()
                    .person(m)
                    .is_some_and(|p| p.age_years(now) >= 20.0)
            })?;
            Some((h.id, grown, h.members.clone()))
        })
        .collect::<Vec<_>>();
    let mut found = None;
    for (h, who, members) in lone {
        set(
            &mut sim,
            h,
            &[
                ("core:good/kiln", 1.0),
                ("core:good/clay", 400.0),
                ("core:good/firewood", 400.0),
            ],
        );
        if let Some(firm) =
            sim.with_ctx_for_tests(|pop, ctx| pop.found_firm_for_tests(ctx, h, who, brick))
        {
            found = Some((h, firm, members));
            break;
        }
    }
    let (owner, firm, mut members) =
        found.expect("a household with no kin elsewhere that sets up a workshop");
    // The youngest first, so that none is left without a grown member to keep them.
    members.sort_by(|&a, &b| {
        let age = |p: PermanentId| sim.people().person(p).map_or(0.0, |x| x.age_years(now));
        age(a).total_cmp(&age(b))
    });
    for m in members {
        sim.with_ctx_for_tests(|pop, ctx| pop.die_for_tests(ctx, m));
    }
    assert!(
        sim.people().household(owner).is_none(),
        "the household is no more"
    );
    let f = sim.people().firm(firm).expect("the workshop's record");
    assert!(!f.is_open());
    assert_eq!(f.closed.map(|(_, why)| why), Some(Exit::OwnerGone));
}

/// Two founding groups of 30 on a river valley with a fixed identity, a day old.
fn two_villages() -> Sim {
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Workshops".to_owned(),
            seed: 10,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 768,
            band_size: 30,
            neighbours: vec![30],
            neighbours_known: true,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content(),
        [7; 16],
    )
    .expect("generates");
    assert_eq!(sim.land().settlements.len(), 2);
    sim.advance_minutes(24 * 60).expect("advances");
    sim
}

/// The households of settlement `s` with a grown member, and that member, in id order.
fn keepers(sim: &Sim, s: PermanentId) -> Vec<(PermanentId, PermanentId)> {
    let (pop, now) = (sim.people(), sim.now());
    let mut out: Vec<(PermanentId, PermanentId)> = pop
        .households
        .iter()
        .filter(|(_, h)| h.settlement == Some(s))
        .filter_map(|(_, h)| {
            let grown = h
                .members
                .iter()
                .copied()
                .find(|&m| pop.person(m).is_some_and(|p| p.age_years(now) >= 20.0))?;
            Some((h.id, grown))
        })
        .collect();
    out.sort_unstable();
    out
}

/// Household `keeper` sets up a workshop making `good`.
fn found(sim: &mut Sim, keeper: (PermanentId, PermanentId), good: usize) -> PermanentId {
    sim.with_ctx_for_tests(|pop, ctx| pop.found_firm_for_tests(ctx, keeper.0, keeper.1, good))
        .expect("a workshop")
}

/// What the index of workshops finds is what a walk of every workshop there has been finds: each
/// by its id, the open ones in the order they were founded, and whose makes what.
fn index_agrees(sim: &Sim, when: &str) {
    let pop = sim.people();
    for f in &pop.firms {
        let found = pop.firm(f.id).expect("on record");
        assert!(std::ptr::eq(found, f), "{when}: firm {}", f.id);
    }
    let open: Vec<PermanentId> = pop.open_firms().map(|f| f.id).collect();
    let walked: Vec<PermanentId> = pop
        .firms
        .iter()
        .filter(|f| f.is_open())
        .map(|f| f.id)
        .collect();
    assert_eq!(open, walked, "{when}");
    for (_, h) in pop.households.iter() {
        assert!(pop.firm(h.id).is_none(), "{when}: a household is no firm");
        for g in pop.firms.iter().flat_map(|f| &f.lines) {
            let walked = pop
                .firms
                .iter()
                .find(|f| f.is_open() && f.owner == h.id && f.lines.contains(g))
                .map(|f| f.id);
            let found = pop.workshop_of(h.id, usize::from(*g));
            assert_eq!(found, walked, "{when}: good {g} of household {}", h.id);
        }
    }
}

#[test]
fn the_index_of_workshops_finds_what_a_walk_of_them_all_does() {
    // L14: a closed workshop stays on record for good, and nothing walks it any more.
    let mut sim = two_villages();
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let goods = sim.rules().catalog.goods.clone();
    let good = |id: &str| goods.iter().position(|d| d.id == id).expect(id);
    let (brick, sickle) = (good("core:good/brick"), good("core:good/sickle"));
    let (here, there) = (keepers(&sim, a), keepers(&sim, b));
    assert!(here.len() >= 3 && !there.is_empty());
    let closed = |sim: &Sim, id: PermanentId| {
        let f = sim.people().firm(id).expect("on record");
        f.closed.map(|(_, why)| why)
    };

    // Founded, and founded again: the same one.
    let own = sim.people().open_firms().count();
    let one = found(&mut sim, here[0], brick);
    index_agrees(&sim, "one founded");
    assert_eq!(found(&mut sim, here[0], brick), one);
    let two = found(&mut sim, here[1], brick);
    let other_line = found(&mut sim, here[1], sickle);
    let three = found(&mut sim, here[2], brick);
    let far = found(&mut sim, there[0], brick);
    index_agrees(&sim, "five founded");
    assert_eq!(sim.people().open_firms().count(), own + 5);

    // Closed, and another set up in its place by the same household.
    sim.with_ctx_for_tests(|pop, ctx| pop.close_firm_for_tests(ctx, two, Exit::Idle));
    index_agrees(&sim, "one closed");
    assert_eq!(closed(&sim, two), Some(Exit::Idle));
    assert_eq!(sim.people().workshop_of(here[1].0, brick), None);
    let again = found(&mut sim, here[1], brick);
    assert_ne!(again, two, "a closed workshop does not open again");
    index_agrees(&sim, "another in its place");

    // Its owners join another household, and it goes with them.
    sim.with_ctx_for_tests(|pop, ctx| pop.merge_household_for_tests(ctx, here[0].0, here[1].0));
    index_agrees(&sim, "its owners joined another household");
    assert_eq!(closed(&sim, one), None);
    let owner = sim.people().firm(one).map(|f| f.owner);
    assert_eq!(owner, Some(here[1].0));

    // Its owners all die: it goes to an heir's household or closes.
    let dying = sim
        .people()
        .household(here[2].0)
        .expect("it")
        .members
        .clone();
    for m in dying {
        sim.with_ctx_for_tests(|pop, ctx| pop.die_for_tests(ctx, m));
        index_agrees(&sim, "one of its owners died");
    }
    assert!(sim.people().household(here[2].0).is_none(), "nobody left");
    let kept = sim.people().firm(three).expect("on record");
    assert!(!kept.is_open() || kept.owner != here[2].0);

    // Its owners move away: it closes.
    sim.with_ctx_for_tests(|pop, ctx| pop.relocate_for_tests(ctx, there[0].0, a));
    index_agrees(&sim, "its owners moved away");
    assert_eq!(closed(&sim, far), Some(Exit::OwnerGone));
    assert_eq!(closed(&sim, other_line), None);

    // Lived on, and put on record by hand as tests do.
    sim.advance_minutes(2 * 24 * 60).expect("advances");
    index_agrees(&sim, "two days on");
    let (id, now) = (sim.allocate_id_for_tests(), sim.now());
    let (keeper, who) = keepers(&sim, a)[0];
    sim.people_mut_for_tests().firms.push(Firm::new(
        id,
        keeper,
        who,
        Some(a),
        brick as u16,
        goods.len(),
        now,
    ));
    index_agrees(&sim, "one put on record by hand");
    sim.advance_minutes(60).expect("advances");
    index_agrees(&sim, "an hour on");

    // Loaded, the index is worked out again.
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("save dir");
    let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "index").expect("saves");
    let mut loaded = persist::load(&saved.path, content()).expect("loads");
    index_agrees(&loaded, "loaded");
    let ids = |s: &Sim| {
        let open = s.people().open_firms();
        open.map(|f| f.id).collect::<Vec<_>>()
    };
    assert_eq!(ids(&loaded), ids(&sim));
    loaded.with_ctx_for_tests(|pop, ctx| pop.close_firm_for_tests(ctx, again, Exit::Idle));
    index_agrees(&loaded, "one closed after loading");
    let fresh = keepers(&loaded, b)[0];
    found(&mut loaded, fresh, sickle);
    index_agrees(&loaded, "one founded after loading");
}

#[test]
fn a_closed_workshop_lets_go_of_what_it_held_and_every_good_is_still_accounted_for() {
    // L14: a closed workshop's record stays for good, so the lists of what it held go with it:
    // its goods to its owners or left behind, its flows to those of all that is gone.
    let mut sim = two_villages();
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let rules = sim.rules().clone();
    let goods = &rules.catalog.goods;
    let good = |id: &str| goods.iter().position(|d| d.id == id).expect(id);
    let (kiln, brick) = (good("core:good/kiln"), good("core:good/brick"));
    let fire = rules
        .catalog
        .activities
        .iter()
        .position(|a| a.id == "core:activity/fire_bricks")
        .expect("fire_bricks");
    let (stays, leaves) = (keepers(&sim, a)[0], keepers(&sim, b)[0]);
    for (h, _) in [stays, leaves] {
        set(
            &mut sim,
            h,
            &[
                ("core:good/kiln", 1.0),
                ("core:good/clay", 400.0),
                ("core:good/firewood", 400.0),
            ],
        );
    }
    let start = held(sim.people());
    let mut shops = Vec::new();
    for keeper in [stays, leaves] {
        let firm = found(&mut sim, keeper, brick);
        sim.with_ctx_for_tests(|pop, ctx| {
            assert!(pop.put_in_station(ctx, firm, kiln, 1.0));
            pop.firm_make_for_tests(ctx, keeper.1, fire, 480, firm);
        });
        let f = sim.people().firm(firm).expect("a workshop");
        assert!(f.stores[brick] > 0.0 && f.stores[kiln] > 0.0);
        shops.push(firm);
    }
    let balanced = |sim: &Sim, when: &str| {
        let end = held(sim.people());
        let gaps = population::unaccounted(goods.len(), (&start.0, &start.1), (&end.0, &end.1));
        assert!(gaps.is_empty(), "{when}, unaccounted for: {gaps:?}");
    };
    let let_go = |sim: &Sim, id: PermanentId| {
        let f = sim.people().firm(id).expect("on record");
        assert!(!f.is_open());
        assert!(f.stores.is_empty() && f.offers.is_empty());
        assert_eq!(f.flows, Flows::default());
        assert!(!f.books.months.is_empty(), "its books stay");
    };
    balanced(&sim, "before any closes");

    // Closed by its owners: the kiln and the bricks are theirs again.
    let kg = |sim: &Sim, h: PermanentId, g: usize| sim.people().household(h).expect("it").stores[g];
    let (had, bricks) = {
        let f = sim.people().firm(shops[0]).expect("a workshop");
        (f.stores[kiln], f.stores[brick])
    };
    let before = (kg(&sim, stays.0, kiln), kg(&sim, stays.0, brick));
    sim.with_ctx_for_tests(|pop, ctx| pop.close_firm_for_tests(ctx, shops[0], Exit::Idle));
    let_go(&sim, shops[0]);
    assert!((kg(&sim, stays.0, kiln) - before.0 - had).abs() < 1e-9);
    assert!((kg(&sim, stays.0, brick) - before.1 - bricks).abs() < 1e-9);
    balanced(&sim, "closed by its owners");

    // Its owners gone to the other village: what it held is left behind.
    let gone = |sim: &Sim| sim.people().flows().get(Flow::Departed, kiln).abs();
    let (left, had) = (
        gone(&sim),
        sim.people().firm(shops[1]).expect("a workshop").stores[kiln],
    );
    sim.with_ctx_for_tests(|pop, ctx| pop.relocate_for_tests(ctx, leaves.0, a));
    let_go(&sim, shops[1]);
    assert!((gone(&sim) - left - had).abs() < 1e-9);
    balanced(&sim, "left by its owners");

    // Its page is told as ever, and days on every sum still holds.
    for &id in &shops {
        assert!(frames::firms::firm_response(&sim, id.get()).is_ok());
    }
    sim.advance_minutes(2 * 24 * 60).expect("advances");
    balanced(&sim, "two days on");

    // Saved as it always was, whether the list is gone or full of nothing, and loaded without it.
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("save dir");
    let bytes = |sim: &Sim| {
        let sections = persist::encode_sections(sim);
        let firms = sections.into_iter().find(|s| s.tag.to_string() == "firms");
        firms.expect("a section of firms").bytes
    };
    let slim = bytes(&sim);
    for f in &mut sim.people_mut_for_tests().firms {
        if !f.is_open() {
            f.stores = vec![0.0; goods.len()];
        }
    }
    assert!(bytes(&sim) == slim, "the save is what it was");
    let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "closed").expect("saves");
    let loaded = persist::load(&saved.path, content()).expect("loads");
    for &id in &shops {
        let f = loaded.people().firm(id).expect("on record");
        assert!(!f.is_open() && f.stores.is_empty());
    }
    assert!(bytes(&loaded) == slim, "saved again, the same");
}

#[test]
fn a_save_whose_closed_workshop_holds_goods_is_refused() {
    // L14: loading lets go only a list of nothing at all; however little a closed workshop holds,
    // the save is wrong and says so.
    let mut sim = two_villages();
    let a = sim.land().settlements[0].id;
    let goods = sim.rules().catalog.goods.clone();
    let brick = goods
        .iter()
        .position(|d| d.id == "core:good/brick")
        .expect("brick");
    let keeper = keepers(&sim, a)[0];
    let firm = found(&mut sim, keeper, brick);
    sim.with_ctx_for_tests(|pop, ctx| pop.close_firm_for_tests(ctx, firm, Exit::Idle));
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("save dir");
    for kg in [2.0, 1e-300, -1e-300] {
        let pop = sim.people_mut_for_tests();
        let f = pop.firms.iter_mut().find(|f| f.id == firm).expect("it");
        f.stores = vec![0.0; goods.len()];
        f.stores[brick] = kg;
        let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "holds").expect("saves");
        match persist::load(&saved.path, content()) {
            Err(persist::LoadError::Invalid(problems)) => {
                assert!(
                    problems.iter().any(|p| p.contains("outlived it")),
                    "{kg} kg: {problems:?}"
                );
            }
            Err(e) => panic!("{kg} kg: refused for something else: {e}"),
            Ok(_) => panic!("{kg} kg: a closed workshop holding goods was taken"),
        }
    }
}
