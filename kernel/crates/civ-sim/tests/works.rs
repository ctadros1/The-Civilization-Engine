//! The works (M10a slice DT, first part; ADR-0033 §8): a machine names the hands it wants at it
//! together, and a missing hand idles it; a works whose machine wants a crew rings a bell at
//! sunrise and hires for its shift, so its hands are at it together; and a save keeps the bell.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::market::Market;
use civ_content::ContentRegistry;
use civ_core::{PermanentId, SimTime};
use civ_sim::{NewWorld, Sim};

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
            name: "Works".to_owned(),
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

fn good(sim: &Sim, id: &str) -> usize {
    sim.rules()
        .catalog
        .goods
        .iter()
        .position(|d| d.id == id)
        .expect(id)
}

fn activity(sim: &Sim, id: &str) -> usize {
    sim.rules()
        .catalog
        .activities
        .iter()
        .position(|a| a.id == id)
        .expect(id)
}

/// Sets a household's stores of the goods given by content id.
fn set(sim: &mut Sim, household: PermanentId, kg: &[(&str, f64)]) {
    let goods = sim.rules().catalog.goods.clone();
    let h = sim
        .people_mut_for_tests()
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

/// Grown people, with their households, oldest households first.
fn grown(sim: &Sim) -> Vec<(PermanentId, PermanentId)> {
    let now = sim.now();
    let mut out: Vec<(PermanentId, PermanentId)> = sim
        .people()
        .people
        .iter()
        .filter(|(_, p)| p.age_years(now) >= 20.0)
        .map(|(_, p)| (p.household, p.id))
        .collect();
    out.sort();
    out
}

/// A works forging bar under a tilt hammer driven by a wheel of its own, its owners holding blooms
/// and charcoal: the owning household, the person of it who works there, and the works.
fn a_hammer_works(sim: &mut Sim, with_hammer: bool) -> (PermanentId, PermanentId, PermanentId) {
    sim.advance_minutes(24 * 60).expect("advances");
    let (iron, hammer, wheel) = (
        good(sim, "core:good/iron"),
        good(sim, "core:good/tilt_hammer"),
        good(sim, "core:good/water_wheel"),
    );
    let (owner, who) = grown(sim)[0];
    set(
        sim,
        owner,
        &[
            ("core:good/iron_bloom", 200.0),
            ("core:good/charcoal", 2000.0),
            ("core:good/water_wheel", 1.0),
            ("core:good/tilt_hammer", if with_hammer { 1.0 } else { 0.0 }),
            ("core:good/grain", 5000.0),
        ],
    );
    let firm = sim
        .with_ctx_for_tests(|pop, ctx| pop.found_firm_for_tests(ctx, owner, who, iron))
        .expect("a works");
    assert!(sim.with_ctx_for_tests(|pop, ctx| pop.put_in_station(ctx, firm, wheel, 1.0)));
    if with_hammer {
        assert!(sim.with_ctx_for_tests(|pop, ctx| pop.put_in_station(ctx, firm, hammer, 1.0)));
    }
    // Its wheel: at reach 0, falling two metres, its race carrying 0.5 m³/s of a full river.
    sim.land_mut_for_tests()
        .installations
        .push(civ_land::power::Installation {
            id: PermanentId::from_raw(9_000_003).expect("id"),
            reach: 0,
            at: [0.0, 0.0],
            head_m: 2.0,
            race_m3s: 0.5,
            efficiency: 0.3,
            rated_kw: 3.0,
            owner: firm,
            building: None,
        });
    sim.land_mut_for_tests().reach_discharges[0] = 5.0;
    (owner, who, firm)
}

#[test]
fn a_two_hand_machine_idles_without_its_second_hand() {
    let mut sim = new_world(3);
    let (owner, who, firm) = a_hammer_works(&mut sim, true);
    let iron = good(&sim, "core:good/iron");
    let forge = activity(&sim, "core:activity/forge_bar_by_hammer");
    let hand = grown(&sim)
        .into_iter()
        .find(|&(h, _)| h != owner)
        .map(|(_, p)| p)
        .expect("a hand from another household");
    let start = sim.now();
    let forged = |sim: &mut Sim, by: PermanentId| {
        let before = sim.people().firm(firm).expect("works").stores[iron];
        sim.with_ctx_for_tests(|pop, ctx| pop.firm_make_for_tests(ctx, by, forge, 120, firm));
        sim.people().firm(firm).expect("works").stores[iron] - before
    };
    // Alone at it, the hammer idles.
    sim.with_ctx_for_tests(|pop, _| pop.at_work_for_tests(who, forge, firm, start));
    assert_eq!(
        forged(&mut sim, who),
        0.0,
        "one hand idles a two-hand hammer"
    );
    // With a second hand there since the session began, it forges.
    sim.with_ctx_for_tests(|pop, _| pop.at_work_for_tests(hand, forge, firm, start));
    let two = forged(&mut sim, who);
    assert!(two > 0.0, "two hands work it: {two}");
    // A hand who came half an hour later makes a crew from then on: the hammer works the hour and
    // a half both are at it. (Until breadth-first slice B11a the first hand's session was idle for
    // the wait and the later hand's worked in full; a machine now runs while its crew is there.)
    let later = SimTime::from_minutes(start.minutes() + 30);
    sim.with_ctx_for_tests(|pop, _| pop.at_work_for_tests(hand, forge, firm, later));
    let waited = forged(&mut sim, who);
    assert!(
        (waited / two - 0.75).abs() < 0.01,
        "{waited} of {two} in a session half an hour of which was waiting"
    );
    // The first hand gone, the last half hour of the other's makes nothing, and what they did
    // together is not made again.
    for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
        if p.id == who {
            p.act.step = 1;
        }
    }
    assert_eq!(forged(&mut sim, hand), 0.0);
}

/// The settlement of household `owner` wants `n` kilograms of iron it could not buy.
fn ask_for_iron(sim: &mut Sim, owner: PermanentId, n: f64) {
    let day = sim.now().day_index();
    let goods = sim.rules().catalog.goods.clone();
    let iron = good(sim, "core:good/iron");
    let settlement = sim
        .people()
        .household(owner)
        .and_then(|h| h.settlement)
        .expect("a settlement");
    let pop = sim.people_mut_for_tests();
    if !pop.markets.iter().any(|m| m.settlement == settlement) {
        pop.markets.push(Market::new(settlement, goods.len(), day));
    }
    let m = pop
        .markets
        .iter_mut()
        .find(|m| m.settlement == settlement)
        .expect("a market");
    m.record_unmet(iron, n, 40.0 * n);
}

/// Everyone of household `owner` knows the ways to iron: charcoal, the bloomery, forging and the
/// water hammer.
fn teach_iron(sim: &mut Sim, owner: PermanentId) {
    let ids = [
        "core:technique/charcoal_burning",
        "core:technique/bloomery",
        "core:technique/forging",
        "core:technique/water_hammer",
    ];
    let techniques: Vec<(usize, f64)> = ids
        .iter()
        .map(|id| {
            let t = sim
                .rules()
                .catalog
                .techniques
                .iter()
                .position(|t| t.id == *id)
                .expect(id);
            (t, sim.rules().catalog.techniques[t].learn_h)
        })
        .collect();
    let now = sim.now();
    let members = sim
        .people()
        .household(owner)
        .expect("owner")
        .members
        .clone();
    for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
        if members.contains(&p.id) {
            for &(t, learn_h) in &techniques {
                p.learn(t, learn_h, members[0], learn_h, now);
            }
        }
    }
}

#[test]
fn a_works_whose_machine_wants_a_crew_hires_for_a_shift_from_its_bell() {
    // With the hammer: the hammer's way, a bell at sunrise and a shift by daylight.
    let mut sim = new_world(3);
    let (owner, _, firm) = a_hammer_works(&mut sim, true);
    teach_iron(&mut sim, owner);
    ask_for_iron(&mut sim, owner, 50.0);
    let iron = good(&sim, "core:good/iron");
    let forge = activity(&sim, "core:activity/forge_bar_by_hammer");
    let wage = sim
        .with_ctx_for_tests(|pop, ctx| pop.plan_wage_for_tests(ctx, firm, iron))
        .expect("the works hires");
    assert_eq!(usize::from(wage.activity), forge);
    assert!(wage.shift_min > 0, "a shift");
    assert!(wage.shift_min <= 600, "no longer than ten hours");
    let doy = civ_land::day_of_year(sim.now().day_index());
    let sun = civ_agents::needs::daylight(sim.rules().people.latitude_deg, doy);
    assert_eq!(i64::from(wage.bell_min), sun.0, "the bell at sunrise");
    assert!(
        i64::from(wage.bell_min) + i64::from(wage.shift_min) <= sun.1,
        "by daylight"
    );
    // Without the hammer: the hand's way, and no bell.
    let mut sim = new_world(3);
    let (owner, _, firm) = a_hammer_works(&mut sim, false);
    teach_iron(&mut sim, owner);
    ask_for_iron(&mut sim, owner, 50.0);
    let wage = sim
        .with_ctx_for_tests(|pop, ctx| pop.plan_wage_for_tests(ctx, firm, iron))
        .expect("the workshop hires");
    assert_ne!(usize::from(wage.activity), forge);
    assert_eq!((wage.bell_min, wage.shift_min), (0, 0));
}

/// Slice B14a: what a works asks for its iron falls with the hours its place has come to need, and
/// what it pays for an hour does not, for each hour makes more.
#[test]
fn a_works_in_a_practised_place_pays_an_hour_no_less() {
    let mut sim = new_world(3);
    let (owner, _, firm) = a_hammer_works(&mut sim, false);
    teach_iron(&mut sim, owner);
    ask_for_iron(&mut sim, owner, 50.0);
    let iron = good(&sim, "core:good/iron");
    // Forged by hand only: the water hammer is a craft of its own, with practice of its own.
    let hammer = sim
        .rules()
        .catalog
        .technique_index("core:technique/water_hammer")
        .expect("the hammer");
    for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
        p.knows.retain(|k| usize::from(k.technique) != hammer);
    }
    let look = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| {
            let cost = pop.own_costs_for_tests(ctx, owner)[iron];
            let wage = pop.plan_wage_for_tests(ctx, firm, iron);
            (cost.expect("they can forge it"), wage.expect("it hires"))
        })
    };
    let (first, before) = look(&mut sim);
    let place = sim
        .people()
        .household(owner)
        .and_then(|h| h.settlement)
        .expect("a settlement");
    let forging = sim
        .rules()
        .catalog
        .technique_index("core:technique/forging")
        .expect("forging") as u16;
    let rows = &mut sim.people_mut_for_tests().levels.rows;
    rows.insert((place, forging), 3_000.0);
    let (then, after) = look(&mut sim);
    assert_eq!(before.activity, after.activity, "forged by hand in both");
    assert!(then < first, "a bar costs {then} hours, and cost {first}");
    assert!(
        after.hour_h >= before.hour_h,
        "an hour is paid {} hours' worth, and was paid {}",
        after.hour_h,
        before.hour_h
    );
}

#[test]
fn a_bell_is_saved_and_loaded() {
    let mut sim = new_world(3);
    let (owner, _, firm) = a_hammer_works(&mut sim, true);
    teach_iron(&mut sim, owner);
    ask_for_iron(&mut sim, owner, 50.0);
    let iron = good(&sim, "core:good/iron");
    let wage = sim
        .with_ctx_for_tests(|pop, ctx| pop.plan_wage_for_tests(ctx, firm, iron))
        .expect("the works hires");
    sim.people_mut_for_tests()
        .firms
        .iter_mut()
        .find(|f| f.id == firm)
        .expect("works")
        .wage = Some(wage);
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved = civ_sim::persist::save(&mut sim, &saves, commons_persist::SaveKind::Manual, "bell")
        .expect("saves");
    let loaded = civ_sim::persist::load(&saved.path, content()).expect("loads");
    let bell = |s: &Sim| s.people().firm(firm).and_then(|f| f.wage);
    assert_eq!(bell(&loaded), bell(&sim));
    assert!(bell(&sim).is_some_and(|w| w.shift_min > 0));
    assert_eq!(
        civ_sim::persist::encode_sections(&sim),
        civ_sim::persist::encode_sections(&loaded)
    );
}

#[test]
fn in_a_household_resolved_day_a_crew_is_met_in_aggregate() {
    // ADR-0032 §2 (M10a slice DT): sessions at a machine wanting a crew are held while the day is
    // lived, then it runs for as long as its crew was there, all beginning at the bell (B11a).
    let detailed = {
        let mut sim = new_world(3);
        let (owner, who, firm) = a_hammer_works(&mut sim, true);
        let iron = good(&sim, "core:good/iron");
        let forge = activity(&sim, "core:activity/forge_bar_by_hammer");
        let hand = grown(&sim)
            .into_iter()
            .find(|&(h, _)| h != owner)
            .map(|(_, p)| p)
            .expect("a hand");
        let start = sim.now();
        sim.with_ctx_for_tests(|pop, _| pop.at_work_for_tests(who, forge, firm, start));
        sim.with_ctx_for_tests(|pop, _| pop.at_work_for_tests(hand, forge, firm, start));
        sim.with_ctx_for_tests(|pop, ctx| pop.firm_make_for_tests(ctx, who, forge, 120, firm));
        sim.people().firm(firm).expect("works").stores[iron]
    };
    let resolved = |hands: usize| {
        let mut sim = new_world(3);
        let (owner, who, firm) = a_hammer_works(&mut sim, true);
        let iron = good(&sim, "core:good/iron");
        let forge = activity(&sim, "core:activity/forge_bar_by_hammer");
        let hand = grown(&sim)
            .into_iter()
            .find(|&(h, _)| h != owner)
            .map(|(_, p)| p)
            .expect("a hand");
        sim.with_ctx_for_tests(|pop, ctx| pop.resolving_for_tests(ctx, true));
        sim.with_ctx_for_tests(|pop, ctx| pop.firm_make_for_tests(ctx, who, forge, 120, firm));
        if hands > 1 {
            sim.with_ctx_for_tests(|pop, ctx| pop.firm_make_for_tests(ctx, hand, forge, 120, firm));
        }
        // Nothing is made while the day is lived.
        assert_eq!(sim.people().firm(firm).expect("works").stores[iron], 0.0);
        sim.with_ctx_for_tests(|pop, ctx| pop.resolving_for_tests(ctx, false));
        sim.people().firm(firm).expect("works").stores[iron]
    };
    assert!(detailed > 0.0);
    // One hand came: the hammer stood idle all day.
    assert_eq!(resolved(1), 0.0);
    // Two came for two hours each: two hours of the hammer, as a shift of them together.
    let two = resolved(2);
    assert!(
        (two - detailed).abs() < 1e-9,
        "{two} in aggregate against {detailed} in detail"
    );
}

#[test]
fn the_works_page_shows_its_bell_its_machines_and_its_hands_at_work() {
    // The observer's works page (wire 1.98, M10a slice DT): the bell and shift with its wage, each
    // machine and the crew it wants, and how many are at work for it now.
    use civ_schema::{flatbuffers, wire};
    let mut sim = new_world(3);
    let (owner, who, firm) = a_hammer_works(&mut sim, true);
    teach_iron(&mut sim, owner);
    ask_for_iron(&mut sim, owner, 50.0);
    let (iron, hammer, wheel) = (
        good(&sim, "core:good/iron"),
        good(&sim, "core:good/tilt_hammer"),
        good(&sim, "core:good/water_wheel"),
    );
    let forge = activity(&sim, "core:activity/forge_bar_by_hammer");
    let wage = sim
        .with_ctx_for_tests(|pop, ctx| pop.plan_wage_for_tests(ctx, firm, iron))
        .expect("the works hires");
    sim.people_mut_for_tests()
        .firms
        .iter_mut()
        .find(|f| f.id == firm)
        .expect("works")
        .wage = Some(wage);
    let start = sim.now();
    sim.with_ctx_for_tests(|pop, _| pop.at_work_for_tests(who, forge, firm, start));
    let page =
        |sim: &Sim| civ_sim::frames::firms::firm_response(sim, firm.get()).expect("its page");
    let payload = page(&sim);
    let info = flatbuffers::root::<wire::Response>(&payload)
        .expect("a response")
        .body_as_firm_info()
        .expect("a page");
    let w = info.wage().expect("its wage");
    assert_eq!(
        (w.bell_minute(), w.shift_minutes()),
        (wage.bell_min, wage.shift_min)
    );
    let text = w.text().expect("words");
    let bell = format!("{:02}:{:02}", wage.bell_min / 60, wage.bell_min % 60);
    assert!(
        text.contains(&format!("rings its bell at {bell}")),
        "{text}"
    );
    let machines: Vec<(u16, u8, f32)> = info
        .machines()
        .expect("its machines")
        .iter()
        .map(|m| (m.good(), m.crew(), m.units()))
        .collect();
    assert!(machines.contains(&(hammer as u16, 2, 1.0)), "{machines:?}");
    assert!(machines.contains(&(wheel as u16, 1, 1.0)), "{machines:?}");
    assert_eq!(info.at_work(), 1, "one hand at the hammer");
    // A workshop with no bell says nothing of one, and holds no machine.
    let mut plain = new_world(3);
    let (_, _, shop) = a_hammer_works(&mut plain, false);
    plain
        .people_mut_for_tests()
        .firms
        .iter_mut()
        .find(|f| f.id == shop)
        .expect("workshop")
        .wage = Some(civ_agents::firm::WageOffer {
        bell_min: 0,
        shift_min: 0,
        ..wage
    });
    let payload = civ_sim::frames::firms::firm_response(&plain, shop.get()).expect("its page");
    let info = flatbuffers::root::<wire::Response>(&payload)
        .expect("a response")
        .body_as_firm_info()
        .expect("a page");
    let w = info.wage().expect("its wage");
    assert_eq!(w.shift_minutes(), 0);
    assert!(!w.text().unwrap_or_default().contains("bell"));
    assert_eq!(info.at_work(), 0);
}

#[test]
fn a_blast_furnace_wants_four_hands_and_its_pig_is_fined_under_the_hammer() {
    // M10a slice DT, fourth part: a blast furnace blown by the works' wheel smelts pig iron only
    // with its four hands at it, on charcoal or on coke, and the hammer's two fine the pig to bar.
    let mut sim = new_world(3);
    let (owner, who, firm) = a_hammer_works(&mut sim, true);
    let (iron, pig, furnace, coke) = (
        good(&sim, "core:good/iron"),
        good(&sim, "core:good/pig_iron"),
        good(&sim, "core:good/blast_furnace"),
        good(&sim, "core:good/coke"),
    );
    set(
        &mut sim,
        owner,
        &[
            ("core:good/blast_furnace", 1.0),
            ("core:good/iron_ore", 400.0),
            ("core:good/coke", 400.0),
        ],
    );
    assert!(sim.with_ctx_for_tests(|pop, ctx| pop.put_in_station(ctx, firm, furnace, 1.0)));
    let works = |sim: &mut Sim| {
        sim.people_mut_for_tests()
            .firms
            .iter_mut()
            .find(|f| f.id == firm)
            .expect("works")
            .add_line(pig as u16);
    };
    works(&mut sim);
    let (smelt, smelt_coke, fine) = (
        activity(&sim, "core:activity/smelt_pig_iron"),
        activity(&sim, "core:activity/smelt_pig_iron_with_coke"),
        activity(&sim, "core:activity/fine_pig_iron"),
    );
    let hands: Vec<PermanentId> = grown(&sim)
        .into_iter()
        .map(|(_, p)| p)
        .filter(|&p| p != who)
        .take(3)
        .collect();
    assert_eq!(hands.len(), 3, "three more hands");
    let start = sim.now();
    let held = |sim: &Sim, g: usize| sim.people().firm(firm).expect("works").stores[g];
    let made = |sim: &mut Sim, act: usize, g: usize| {
        let before = held(sim, g);
        sim.with_ctx_for_tests(|pop, ctx| pop.firm_make_for_tests(ctx, who, act, 120, firm));
        held(sim, g) - before
    };
    // Three at the furnace are one too few: it stands.
    sim.with_ctx_for_tests(|pop, _| pop.at_work_for_tests(who, smelt, firm, start));
    for &h in &hands[..2] {
        sim.with_ctx_for_tests(|pop, _| pop.at_work_for_tests(h, smelt, firm, start));
    }
    assert_eq!(
        made(&mut sim, smelt, pig),
        0.0,
        "three hands idle a furnace of four"
    );
    // The fourth hand runs it: pig iron, on charcoal and then on coke.
    sim.with_ctx_for_tests(|pop, _| pop.at_work_for_tests(hands[2], smelt, firm, start));
    let on_charcoal = made(&mut sim, smelt, pig);
    assert!(on_charcoal > 0.0, "four hands smelt: {on_charcoal}");
    for &h in std::iter::once(&who).chain(&hands) {
        sim.with_ctx_for_tests(|pop, _| pop.at_work_for_tests(h, smelt_coke, firm, start));
    }
    let coke_before = sim
        .people()
        .household(owner)
        .map(|x| x.stores[coke])
        .expect("owner");
    let on_coke = made(&mut sim, smelt_coke, pig);
    assert!(on_coke > 0.0, "and on coke: {on_coke}");
    let coke_after = sim
        .people()
        .household(owner)
        .map(|x| x.stores[coke])
        .expect("owner");
    assert!(
        (coke_before - coke_after - 3.5 * on_coke).abs() < 1e-6,
        "3.5 kg of coke a kilogram of pig: {coke_before} - {coke_after} for {on_coke}"
    );
    // Two at the hammer fine the works' own pig into bar, 1.35 kg of pig a kilogram.
    sim.with_ctx_for_tests(|pop, _| pop.at_work_for_tests(who, fine, firm, start));
    sim.with_ctx_for_tests(|pop, _| pop.at_work_for_tests(hands[0], fine, firm, start));
    let pig_before = held(&sim, pig);
    let bar = made(&mut sim, fine, iron);
    assert!(bar > 0.0, "the pig is fined: {bar}");
    assert!(
        (pig_before - held(&sim, pig) - 1.35 * bar).abs() < 1e-6,
        "{pig_before} of pig for {bar} of bar"
    );
}

/// A works' fuel is an input it buys (§8 18, eighth; research 08-16 §1.4, 07-12): the household
/// whose works forges bar, holding blooms and grain but no charcoal, buys the charcoal a neighbour
/// offers, as much as one person carries, and keeps what its works burns for the days a hearth
/// keeps its fuel. Before, charcoal was a material no household bought, and a works' owners kept
/// none of it for their works.
#[test]
fn a_works_buys_the_charcoal_it_burns_from_a_neighbour() {
    let mut sim = new_world(1);
    sim.advance_minutes(24 * 60).expect("advances");
    let (charcoal, grain, iron) = (
        good(&sim, "core:good/charcoal"),
        good(&sim, "core:good/grain"),
        good(&sim, "core:good/iron"),
    );
    let (owner, who) = grown(&sim)[0];
    let neighbour = grown(&sim)
        .into_iter()
        .map(|(h, _)| h)
        .find(|&h| h != owner)
        .expect("a neighbour");
    set(
        &mut sim,
        owner,
        &[
            ("core:good/iron_bloom", 200.0),
            ("core:good/charcoal", 0.0),
            ("core:good/grain", 5000.0),
        ],
    );
    let firm = sim
        .with_ctx_for_tests(|pop, ctx| pop.found_firm_for_tests(ctx, owner, who, iron))
        .expect("a works");
    assert!(sim.people().firm(firm).is_some_and(|f| f.is_open()));
    // Only by a way its people know (the ninth coverage pass's follow-up, §8 19, second): with
    // nobody of the household knowing how to forge, its works' charcoal is kept for nothing.
    let knows_forging = sim.people().households.iter().any(|(_, x)| {
        x.id == owner
            && x.members.iter().any(|&m| {
                sim.people().person(m).is_some_and(|p| {
                    p.knows(
                        sim.rules()
                            .catalog
                            .technique_index("core:technique/forging")
                            .expect("forging"),
                    )
                })
            })
    });
    if !knows_forging {
        let keep = sim.with_ctx_for_tests(|pop, ctx| pop.keep_for_tests(ctx, owner));
        assert_eq!(keep[charcoal], 0.0, "no way known, nothing kept for it");
    }
    if !sim.people().person(who).is_some_and(|p| {
        p.knows(
            sim.rules()
                .catalog
                .technique_index("core:technique/forging")
                .expect("forging"),
        )
    }) {
        sim.introduce_technique(who, "core:technique/forging", false)
            .expect("introduced");
    }
    // What the works burns is kept: blooms forged by hand at 8 kg a kilogram, two at a session,
    // for the hearth's days.
    let keep = sim.with_ctx_for_tests(|pop, ctx| pop.keep_for_tests(ctx, owner));
    assert!(keep[charcoal] >= 16.0, "{}", keep[charcoal]);
    // A neighbour offers charcoal for grain.
    set(&mut sim, neighbour, &[("core:good/charcoal", 500.0)]);
    {
        let h = sim
            .people_mut_for_tests()
            .households
            .iter_mut()
            .map(|(_, h)| h)
            .find(|h| h.id == neighbour)
            .expect("neighbour");
        h.offers = vec![civ_agents::market::Offer {
            good: charcoal as u16,
            payment: grain as u16,
            price: 0.5,
            units: 100.0,
            ask_h: 0.5,
        }];
    }
    let deal = sim
        .with_ctx_for_tests(|pop, ctx| pop.neighbours_deal_for_tests(ctx, owner, Some(neighbour)));
    let carry = sim.rules().people.household.carry_kg;
    assert!(
        deal.is_some_and(|(g, units, _)| g == charcoal && units > 1.0 && units <= carry + 1e-9),
        "the works' household buys the charcoal its works burns: {deal:?}"
    );
    // A works closed keeps nothing of its fuel, and its household buys none for it.
    sim.with_ctx_for_tests(|pop, ctx| {
        pop.close_firm_for_tests(ctx, firm, civ_agents::firm::Exit::Idle)
    });
    let keep = sim.with_ctx_for_tests(|pop, ctx| pop.keep_for_tests(ctx, owner));
    assert_eq!(keep[charcoal], 0.0, "a closed works keeps nothing");
    let deal = sim
        .with_ctx_for_tests(|pop, ctx| pop.neighbours_deal_for_tests(ctx, owner, Some(neighbour)));
    assert!(
        deal.is_none_or(|(g, _, _)| g != charcoal),
        "nobody buys charcoal for a closed works: {deal:?}"
    );
}

#[test]
fn a_works_machines_are_told_in_use_only_where_its_books_show_them_at_work() {
    // Breadth slice B04: the hammer's bar leaves slag, as a blast furnace's iron does; the furnace
    // and the converter standing beside it are not told in use for that.
    let mut sim = new_world(3);
    let (owner, who, firm) = a_hammer_works(&mut sim, true);
    let forge = activity(&sim, "core:activity/forge_bar_by_hammer");
    let idle = ["core:good/blast_furnace", "core:good/converter"];
    for id in idle {
        set(&mut sim, owner, &[(id, 1.0)]);
        let g = good(&sim, id);
        assert!(sim.with_ctx_for_tests(|pop, ctx| pop.put_in_station(ctx, firm, g, 1.0)));
    }
    let of = |sim: &Sim, id: &str| {
        civ_sim::look::machines_of(sim, firm)
            .into_iter()
            .find(|m| m.key == id)
            .map(|m| (m.standing, m.in_use))
    };
    let hammer = "core:good/tilt_hammer";
    // Its wheel turns with the river; nothing else has worked.
    assert_eq!(of(&sim, "core:good/water_wheel"), Some((1, Some(1))));
    assert_eq!(of(&sim, hammer), Some((1, Some(0))));
    // A session a missing hand left idle makes nothing (and since B11a wears nothing).
    let start = sim.now();
    let session = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.firm_make_for_tests(ctx, who, forge, 120, firm));
    };
    sim.with_ctx_for_tests(|pop, _| pop.at_work_for_tests(who, forge, firm, start));
    session(&mut sim);
    assert_eq!(of(&sim, hammer), Some((1, Some(0))));
    // With its second hand it forges.
    let hand = grown(&sim)
        .into_iter()
        .find(|&(h, _)| h != owner)
        .map(|(_, p)| p)
        .expect("a hand from another household");
    sim.with_ctx_for_tests(|pop, _| pop.at_work_for_tests(hand, forge, firm, start));
    session(&mut sim);
    assert_eq!(of(&sim, hammer), Some((1, Some(1))));
    for id in idle {
        assert_eq!(of(&sim, id), Some((1, Some(0))), "{id} was not touched");
    }
    // The workshop's page, its settlement and the world say the same.
    let row = civ_sim::frames::facts::rows(&sim, civ_schema::wire::FactSubject::Firm, firm.get())
        .expect("rows")
        .into_iter()
        .find(|r| r.key == "machines.in_use")
        .expect("its machines");
    assert!(row.value.contains("1 of 1 tilt hammers"), "{row:?}");
    assert!(row.value.contains("0 of 1 blast furnaces"), "{row:?}");
    let place = sim.people().firm(firm).and_then(|f| f.settlement);
    assert!(place.is_some());
    for at in [place, None] {
        let rows = civ_sim::look::installed(&sim, at);
        let row = rows.iter().find(|m| m.key == hammer).expect("the hammer");
        assert_eq!((row.standing, row.in_use), (1, Some(1)));
    }
    // Two months on, with nothing more forged, it stands idle.
    if let Some(f) = sim
        .people_mut_for_tests()
        .firms
        .iter_mut()
        .find(|f| f.id == firm)
    {
        for m in &mut f.books.months {
            m.month = m.month.saturating_sub(2);
        }
    }
    assert!(civ_agents::market::month_of(sim.now()) >= 2);
    assert_eq!(of(&sim, hammer), Some((1, Some(0))));
}

/// Works `firm` hires for `activity`, for a shift of ten hours from six.
fn hire_for(sim: &mut Sim, firm: PermanentId, activity: usize) {
    let reviewed = sim.now().day_index();
    for f in &mut sim.people_mut_for_tests().firms {
        if f.id == firm {
            f.wage = Some(civ_agents::firm::WageOffer {
                activity: activity as u16,
                pay: 0,
                per_hour: 1.0,
                hour_h: 1.0,
                hours: 100.0,
                taken: 0.0,
                reviewed,
                bell_min: 360,
                shift_min: 600,
            });
        }
    }
}

/// Person `who` is at their work no longer.
fn step_away(sim: &mut Sim, who: PermanentId) {
    for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
        if p.id == who {
            p.act.step = 1;
        }
    }
}

/// How a shift is lived, for the crowd round one machine (breadth-first slice B11a).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Day {
    /// Everyone there from the bell to the shift's end, each leaving in turn at the same minute.
    ByTheMinute,
    /// Their sessions held while the day is lived, and settled once it is.
    ByHousehold,
}

/// What a shift at a works' machine came to.
#[derive(Clone, Copy, Debug)]
struct Shift {
    /// Kilograms of the line made, and of its by-product.
    made: f64,
    slag: f64,
    /// The machine's hours by its wear.
    worn_h: f64,
    /// Hours of work on the works' books, its owners' and its hired hands'.
    labour_h: f64,
    /// Kilograms taken of what goes in, ore and fuel or bloom and fuel.
    taken: [f64; 2],
    /// Kilowatt-hours its wheel gave.
    kwh: f64,
}

/// One session at the works: whose it is, the minute after the bell it begins, and its minutes.
type Session = (usize, i64, u32);

/// Hands of like age and skill work at `machines` furnaces of four, all there from the bell, each
/// for its `minutes`; whoever leaves first is named first.
fn a_shift_at_the_furnace(day: Day, machines: f64, minutes: &[u32]) -> Shift {
    let sessions: Vec<Session> = minutes
        .iter()
        .copied()
        .enumerate()
        .map(|(i, m)| (i, 0, m))
        .collect();
    a_day_at_the_furnace(day, machines, &sessions)
}

/// Hands of like age and skill work `sessions` at `machines` furnaces of four, named in the order
/// they end (by household nobody has a minute to begin at). The owner's own household works for
/// itself, the rest for its works' wage, for a shift of ten hours.
fn a_day_at_the_furnace(day: Day, machines: f64, sessions: &[Session]) -> Shift {
    let n = sessions.iter().map(|s| s.0 + 1).max().expect("someone");
    let ends = |s: &Session| s.1 + i64::from(s.2);
    assert!(sessions.is_sorted_by_key(ends), "in the order they end");
    let mut sim = new_world(3);
    let (owner, who, firm) = a_hammer_works(&mut sim, true);
    let [pig, slag, furnace, ore, charcoal] = [
        "core:good/pig_iron",
        "core:good/slag",
        "core:good/blast_furnace",
        "core:good/iron_ore",
        "core:good/charcoal",
    ]
    .map(|id| good(&sim, id));
    let smelt = activity(&sim, "core:activity/smelt_pig_iron");
    let hired = activity(&sim, "core:activity/hired_work");
    hire_for(&mut sim, firm, smelt);
    set(
        &mut sim,
        owner,
        &[
            ("core:good/blast_furnace", machines),
            ("core:good/iron_ore", 5000.0),
            ("core:good/charcoal", 5000.0),
        ],
    );
    assert!(sim.with_ctx_for_tests(|pop, ctx| pop.put_in_station(ctx, firm, furnace, machines)));
    // The owner's own, and hands of other households.
    let mut hands: Vec<(PermanentId, usize)> = grown(&sim)
        .into_iter()
        .filter(|&(h, _)| h != owner)
        .map(|(_, p)| (p, hired))
        .take(n - 1)
        .collect();
    hands.insert(0, (who, smelt));
    assert_eq!(hands.len(), n, "enough grown people");
    let smithing = sim
        .rules()
        .catalog
        .skills
        .iter()
        .position(|s| s.id == "core:skill/smithing")
        .expect("smithing");
    let start = sim.now();
    for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
        if hands.iter().any(|h| h.0 == p.id) {
            p.born = SimTime::from_minutes(start.minutes() - 30 * civ_core::time::MINUTES_PER_YEAR);
            p.set_skill(smithing, 0.5);
        }
    }
    let works = |sim: &Sim| sim.people().firm(firm).expect("works").clone();
    let owned = |sim: &Sim, g: usize| sim.people().household(owner).expect("owner").stores[g];
    let before = [owned(&sim, ore), owned(&sim, charcoal)];
    match day {
        Day::ByTheMinute => {
            let mut begun = vec![false; sessions.len()];
            for (i, &(k, _, minutes)) in sessions.iter().enumerate() {
                // Whoever has come by the time this one ends is at work by then.
                for (j, &(other, from, _)) in sessions.iter().enumerate().skip(i) {
                    if !begun[j] && from < ends(&sessions[i]) {
                        begun[j] = true;
                        let (h, at) = hands[other];
                        let since = SimTime::from_minutes(start.minutes() + from);
                        sim.with_ctx_for_tests(|pop, _| pop.at_work_for_tests(h, at, firm, since));
                    }
                }
                sim.with_ctx_for_tests(|pop, ctx| {
                    pop.firm_make_for_tests(ctx, hands[k].0, smelt, minutes, firm)
                });
                // Their work done, they are at it no longer, as when a step ends.
                step_away(&mut sim, hands[k].0);
            }
        }
        Day::ByHousehold => {
            sim.with_ctx_for_tests(|pop, ctx| pop.resolving_for_tests(ctx, true));
            for &(k, _, minutes) in sessions {
                sim.with_ctx_for_tests(|pop, ctx| {
                    pop.firm_make_for_tests(ctx, hands[k].0, smelt, minutes, firm)
                });
            }
            sim.with_ctx_for_tests(|pop, ctx| pop.resolving_for_tests(ctx, false));
        }
    }
    let f = works(&sim);
    let life = sim.rules().catalog.goods[furnace]
        .tool
        .as_ref()
        .expect("a tool")
        .life_h;
    let labour = |h: f64, m: &civ_agents::firm::Statement| h + f64::from(m.owner_h + m.hired_h);
    Shift {
        made: f.stores[pig],
        slag: f.stores[slag],
        worn_h: (machines - f.stores[furnace]) * life,
        labour_h: f.books.months.iter().fold(0.0, labour),
        taken: [
            before[0] - owned(&sim, ore),
            before[1] - owned(&sim, charcoal),
        ],
        kwh: sim
            .people()
            .drive_day(firm, start.day_index())
            .map_or(0.0, |d| d.given.values().sum()),
    }
}

#[test]
fn no_crowd_gets_more_out_of_a_machine_than_the_hours_it_stands_ready() {
    // Breadth-first slice B11a: one blast furnace of four and a shift of ten hours. Four hands run
    // it for the shift; five and eight run the same shift and not more, by the minute (where each
    // hand's end once ran it again) and by household (where all their minutes once did).
    let shift = 600;
    let four = a_shift_at_the_furnace(Day::ByTheMinute, 1.0, &[shift; 4]);
    assert!(four.made > 0.0, "{four:?}");
    let one: Vec<(Day, usize, Shift)> = [Day::ByTheMinute, Day::ByHousehold]
        .into_iter()
        .flat_map(|day| {
            [3, 4, 5, 8].map(|n| (day, n, a_shift_at_the_furnace(day, 1.0, &vec![shift; n])))
        })
        .collect();
    for (day, n, s) in &one {
        println!("{day:?}, {n} hands: {s:?}");
    }
    for day in [Day::ByTheMinute, Day::ByHousehold] {
        for &(_, n, s) in one.iter().filter(|x| x.0 == day) {
            let ran_h = if n < 4 { 0.0 } else { 10.0 };
            // The same to the rounding of a sum in either way of living the day, as these hands are
            // of one age and skill: what a crew makes goes at the pace and quality of the hand
            // whose session's end settles it, and which hand that is differs between the two.
            let due = if n < 4 { 0.0 } else { four.made };
            assert!((s.made - due).abs() < 1e-9, "{day:?}, {n} hands: {s:?}");
            // Its wear is a machine-hour's for each hour it ran, however many stood by.
            assert!((s.worn_h - ran_h).abs() < 1e-6, "{day:?}, {n} hands: {s:?}");
            // Everyone's hours are on the books, whether or not the furnace had room for them.
            let worked = n as f64 * 10.0;
            assert!((s.labour_h - worked).abs() < 1e-3, "{day:?}, {n}: {s:?}");
            // And what went in is what came out and what it takes a kilogram.
            assert!((s.taken[0] - 2.0 * s.made).abs() < 1e-6, "{day:?}: {s:?}");
            assert!((s.taken[1] - 3.0 * s.made).abs() < 1e-6, "{day:?}: {s:?}");
            assert!((s.slag - 0.6 * s.made).abs() < 1e-6, "{day:?}: {s:?}");
            assert!((s.kwh - 0.5 * s.made).abs() < 1e-6, "{day:?}: {s:?}");
        }
        // Two furnaces: seven hands run one, eight both, and twelve no more than both.
        for (n, ran_h) in [(7, 10.0), (8, 20.0), (12, 20.0)] {
            let s = a_shift_at_the_furnace(day, 2.0, &vec![shift; n]);
            assert!((s.worn_h - ran_h).abs() < 1e-6, "{day:?}, {n} hands: {s:?}");
            let due = four.made * ran_h / 10.0;
            assert!((s.made - due).abs() < 1e-9, "{day:?}, {n} hands: {s:?}");
        }
    }
    // Hands who leave one by one: the furnace runs until fewer than four are left, eight hours of
    // the ten, whichever way the day is lived. (By household nobody has an hour to come at, so
    // hands who came later than the bell would count from it.)
    for day in [Day::ByTheMinute, Day::ByHousehold] {
        let s = a_shift_at_the_furnace(day, 1.0, &[300, 480, 540, 600, 600]);
        assert!((s.worn_h - 8.0).abs() < 1e-6, "{day:?}: {s:?}");
        assert!((s.made - 0.8 * four.made).abs() < 1e-9, "{day:?}: {s:?}");
        assert!((s.labour_h - 42.0).abs() < 1e-3, "{day:?}: {s:?}");
    }
}

#[test]
fn a_machine_stands_no_longer_than_its_shift_and_two_worn_ones_are_still_two() {
    // Breadth-first slice B11a, as its review found. A household-resolved day weighs each half of
    // the day for itself, so a hand may give a shift in the first and most of one again in the
    // second: ten hours of the furnace and not fourteen and a half, though all they gave is booked.
    let twice = |a: u32, b: u32| -> Vec<Session> {
        let first = (0..4).map(|k| (k, 0, a));
        first.chain((0..4).map(|k| (k, i64::from(a), b))).collect()
    };
    let four = a_shift_at_the_furnace(Day::ByTheMinute, 1.0, &[600; 4]);
    let s = a_day_at_the_furnace(Day::ByHousehold, 1.0, &twice(600, 276));
    assert!((s.worn_h - 10.0).abs() < 1e-6, "{s:?}");
    assert!((s.made - four.made).abs() < 1e-9, "{s:?}");
    assert!((s.labour_h - 4.0 * 14.6).abs() < 1e-3, "{s:?}");
    // A shift worked in two sessions is one shift, either way.
    for day in [Day::ByTheMinute, Day::ByHousehold] {
        let s = a_day_at_the_furnace(day, 1.0, &twice(240, 360));
        assert!((s.worn_h - 10.0).abs() < 1e-6, "{day:?}: {s:?}");
        assert!((s.labour_h - 40.0).abs() < 1e-3, "{day:?}: {s:?}");
        // Practised a little by the first session, they go no slower at the second.
        let gain = s.made / four.made;
        assert!((1.0 - 1e-9..1.01).contains(&gain), "{day:?}: {s:?}");
    }
    // Two furnaces, eight hands from the bell and one who comes at five hours: one goes at six
    // hours and forty minutes and wears both a little below whole, and both run on under the eight
    // left, to the end. Taken for one furnace from then, the second would answer for nothing.
    let mut late: Vec<Session> = vec![(0, 0, 400)];
    late.extend((1..8).map(|k| (k, 0, 600)));
    late.push((8, 300, 300));
    let s = a_day_at_the_furnace(Day::ByTheMinute, 2.0, &late);
    assert!((s.worn_h - 20.0).abs() < 1e-6, "{s:?}");
}

#[test]
fn hands_at_another_works_machine_are_no_crew_of_this_one() {
    // Breadth-first slice B11a: two works with a hammer each and one hand at each hammer. Neither
    // has its two, whichever way the day is lived; the second hand come over makes the crew.
    let forged = |day: Day, together: bool| {
        let mut sim = new_world(3);
        let (owner, who, firm) = a_hammer_works(&mut sim, true);
        let iron = good(&sim, "core:good/iron");
        let hammer = good(&sim, "core:good/tilt_hammer");
        let forge = activity(&sim, "core:activity/forge_bar_by_hammer");
        let (other, hand) = grown(&sim)
            .into_iter()
            .find(|&(h, _)| h != owner)
            .expect("another household");
        set(&mut sim, other, &[("core:good/tilt_hammer", 1.0)]);
        let second = sim
            .with_ctx_for_tests(|pop, ctx| pop.found_firm_for_tests(ctx, other, hand, iron))
            .expect("a second works");
        assert!(sim.with_ctx_for_tests(|pop, ctx| pop.put_in_station(ctx, second, hammer, 1.0)));
        let at = if together { firm } else { second };
        let start = sim.now();
        if day == Day::ByHousehold {
            sim.with_ctx_for_tests(|pop, ctx| pop.resolving_for_tests(ctx, true));
        } else {
            sim.with_ctx_for_tests(|pop, _| pop.at_work_for_tests(who, forge, firm, start));
            sim.with_ctx_for_tests(|pop, _| pop.at_work_for_tests(hand, forge, at, start));
        }
        for (p, works) in [(who, firm), (hand, at)] {
            sim.with_ctx_for_tests(|pop, ctx| pop.firm_make_for_tests(ctx, p, forge, 120, works));
            if day == Day::ByTheMinute {
                step_away(&mut sim, p);
            }
        }
        if day == Day::ByHousehold {
            sim.with_ctx_for_tests(|pop, ctx| pop.resolving_for_tests(ctx, false));
        }
        sim.people().firm(firm).expect("works").stores[iron]
    };
    for day in [Day::ByTheMinute, Day::ByHousehold] {
        assert_eq!(forged(day, false), 0.0, "{day:?}");
        assert!(forged(day, true) > 0.0, "{day:?}");
    }
}

#[test]
fn a_works_wage_and_backlog_count_every_hand_of_a_machine_s_crew() {
    // Breadth-first slice B11a: what an hour at the hammer adds is shared by the two it takes, so a
    // wage at its most, paid to both, comes to what the bar brings less what went into it; and the
    // hours wanted are both hands' too.
    let mut sim = new_world(3);
    let (owner, _, firm) = a_hammer_works(&mut sim, true);
    teach_iron(&mut sim, owner);
    let asked = 2.0;
    ask_for_iron(&mut sim, owner, asked);
    let iron = good(&sim, "core:good/iron");
    let forge = activity(&sim, "core:activity/forge_bar_by_hammer");
    let recipe = {
        let c = &sim.rules().catalog;
        c.recipes[c.activities[forge].recipe.expect("a recipe")].clone()
    };
    let plan = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.plan_wage_for_tests(ctx, firm, iron))
            .expect("the works hires")
    };
    let first = plan(&mut sim);
    assert_eq!(usize::from(first.activity), forge);
    let hands_h = 2.0 * recipe.unit_h;
    assert!(
        (f64::from(first.hours) - asked * hands_h).abs() < 1e-4,
        "{} h for {asked} kg at {hands_h} h of two hands' work",
        first.hours
    );
    // A wage already past all an hour adds comes back to that.
    let high = civ_agents::firm::WageOffer {
        hour_h: 1e6,
        reviewed: sim.now().day_index(),
        ..first
    };
    for f in &mut sim.people_mut_for_tests().firms {
        if f.id == firm {
            f.wage = Some(high);
        }
    }
    let costs = sim.with_ctx_for_tests(|pop, ctx| pop.own_costs_for_tests(ctx, owner));
    let ask = costs[iron].expect("a cost") * (1.0 + sim.rules().people.market.margin);
    let inputs: f64 = recipe
        .inputs
        .iter()
        .map(|&(g, a)| a * costs[g].unwrap_or(0.0))
        .sum();
    let most = f64::from(plan(&mut sim).hour_h);
    let paid = most * hands_h;
    assert!(
        (paid + inputs - ask).abs() < 1e-3 * ask,
        "{paid} h of wages and {inputs} of makings a kilogram that brings {ask}"
    );
}

#[test]
fn a_household_resolved_day_counts_the_hands_who_worked_and_not_a_crowd() {
    // Breadth-first slice B11a, for the arc report: each lives such a day alone, so how many were
    // there at once is not known of it, but how many worked that day is. By hand tools here, as
    // every lived works yet.
    let mut sim = new_world(3);
    let (_, _, firm) = a_hammer_works(&mut sim, true);
    let forge = activity(&sim, "core:activity/forge_bar");
    let hands: Vec<PermanentId> = grown(&sim).into_iter().map(|x| x.1).take(3).collect();
    assert_eq!(hands.len(), 3, "enough grown people");
    let today = sim.now().day_index();
    let work = |sim: &mut Sim, who: PermanentId| {
        sim.with_ctx_for_tests(|pop, ctx| pop.firm_make_for_tests(ctx, who, forge, 60, firm));
    };
    let counted = |sim: &Sim, day: i64| sim.people().hands_in_a_day(firm, day);
    // A day by the minute is none of its business.
    work(&mut sim, hands[0]);
    assert_eq!(counted(&sim, today), 0);
    // Three came, one of them twice.
    sim.with_ctx_for_tests(|pop, ctx| pop.resolving_for_tests(ctx, true));
    for k in [0, 1, 0, 2] {
        work(&mut sim, hands[k]);
    }
    sim.with_ctx_for_tests(|pop, ctx| pop.resolving_for_tests(ctx, false));
    assert_eq!(counted(&sim, today), 3);
    // Remembered as long as a crowd seen there is.
    assert_eq!(counted(&sim, today + 60), 3);
    assert_eq!(counted(&sim, today + 61), 0);
}
