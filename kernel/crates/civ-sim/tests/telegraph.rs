//! The telegraph (M11c; ADR-0036 §8): offices, the wire between them, and what is sent.

use std::path::Path;
use std::sync::OnceLock;

use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_sim::{NewWorld, Sim, persist};

fn content() -> &'static ContentRegistry {
    static C: OnceLock<ContentRegistry> = OnceLock::new();
    C.get_or_init(|| {
        civ_content::load(
            &civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR"))).expect("root"),
        )
        .registry
        .expect("content")
    })
}

/// Two settlements founded apart.
pub(crate) fn world() -> Sim {
    world_of([7; 16])
}

/// [`world`] of identity `identity`.
fn world_of(identity: [u8; 16]) -> Sim {
    let sim = Sim::create_for_tests(
        &NewWorld {
            name: "Telegraph".to_owned(),
            seed: 3,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 768,
            band_size: 0,
            neighbours: vec![0],
            neighbours_known: true,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content(),
        identity,
    )
    .expect("generates");
    assert_eq!(sim.land().settlements.len(), 2);
    sim
}

fn good(sim: &Sim, id: &str) -> usize {
    sim.rules()
        .catalog
        .goods
        .iter()
        .position(|g| g.id == id)
        .expect("a good")
}

pub(crate) fn teach(sim: &mut Sim, household: PermanentId, id: &str) {
    let t = sim
        .rules()
        .catalog
        .techniques
        .iter()
        .position(|t| t.id == id)
        .expect("a technique");
    let learn_h = sim.rules().catalog.techniques[t].learn_h;
    let members = sim
        .people()
        .household(household)
        .expect("household")
        .members
        .clone();
    let now = sim.now();
    for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
        if members.contains(&p.id) {
            p.learn(t, learn_h, members[0], learn_h, now);
        }
    }
}

pub(crate) fn set(sim: &mut Sim, household: PermanentId, g: usize, kg: f64) {
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == household {
            x.stores[g] = kg;
        }
    }
}

fn straight(width: u32, a: u32, b: u32) -> Vec<u32> {
    let w = i64::from(width);
    let (mut x, mut y) = (i64::from(a) % w, i64::from(a) / w);
    let (bx, by) = (i64::from(b) % w, i64::from(b) / w);
    let mut cells = vec![a];
    while (x, y) != (bx, by) {
        x += (bx - x).signum();
        y += (by - y).signum();
        cells.push((y * w + x) as u32);
    }
    cells
}

/// A household of each settlement and their settlements and home cells.
pub(crate) fn pair(sim: &Sim) -> [(PermanentId, PermanentId, u32); 2] {
    let map = sim.map().clone();
    let first = |s: PermanentId| {
        sim.people()
            .households
            .iter()
            .map(|(_, h)| h)
            .filter(|h| h.settlement == Some(s) && !h.members.is_empty())
            .map(|h| {
                (
                    h.id,
                    s,
                    civ_agents::population::cell_of(&map, h.home) as u32,
                )
            })
            .min_by_key(|h| h.0)
            .expect("a household")
    };
    let s = &sim.land().settlements;
    [first(s[0].id), first(s[1].id)]
}

/// Makes `household` an office: an instrument, and its people write and know the code.
fn office(sim: &mut Sim, household: PermanentId) {
    let instrument = good(sim, "core:good/telegraph_instrument");
    set(sim, household, instrument, 1.0);
    teach(sim, household, "core:technique/writing");
    teach(sim, household, "core:technique/telegraphy");
}

#[test]
fn an_office_strings_a_wire_to_another_where_its_errands_there_would_repay_it() {
    use civ_land::ways::{Keeper, Rank, Segment, Surface, WALK, Way};
    let mut sim = world();
    let [(a, sa, from), (b, sb, to)] = pair(&sim);
    let is_office =
        |sim: &mut Sim, h| sim.with_ctx_for_tests(|pop, ctx| pop.telegraph_office(ctx, h));
    assert_eq!(is_office(&mut sim, a), None, "nobody knows the telegraph");
    let instrument = good(&sim, "core:good/telegraph_instrument");
    set(&mut sim, a, instrument, 1.0);
    teach(&mut sim, a, "core:technique/telegraphy");
    assert_eq!(is_office(&mut sim, a), None, "nobody of it can write");
    teach(&mut sim, a, "core:technique/writing");
    let (operator, rate) = is_office(&mut sim, a).expect("an office");
    assert_eq!(rate, 6.0);
    assert!(
        sim.people()
            .household(a)
            .expect("a")
            .members
            .contains(&operator)
    );
    office(&mut sim, b);
    let reckon = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.telegraph_reckonings_for_tests(ctx, a))
    };
    // Nobody of its settlement has run an errand to the other's market: nothing to repay it.
    assert!(reckon(&mut sim).is_empty());
    let year = sim
        .now()
        .day_index()
        .div_euclid(civ_core::time::DAYS_PER_YEAR);
    sim.people_mut_for_tests()
        .contacts
        .years
        .entry((year, sa, sb))
        .or_default()
        .bought = 5_000;
    // No way between the offices: no route.
    assert!(reckon(&mut sim).is_empty());
    let cells = straight(sim.map().width, from, to);
    let way = sim.allocate_id_for_tests();
    let today = sim.now().day_index();
    sim.land_mut_for_tests().ways.add(Way {
        id: way,
        begun: today,
        segments: vec![Segment {
            cells: cells[1..cells.len() - 1].to_vec(),
            corridor_m: 4.0,
            built_m: 4.0,
            usable_m: 4.0,
            surface: Surface::Cleared,
            keeper: Keeper::Nobody,
            kept: today,
        }],
        modes: WALK,
        trips: 0.0,
        trips_day: today,
        rank: Rank::Lane,
        track: None,
    });
    let params = sim.rules().land.wire.expect("the core lays wire");
    set(&mut sim, a, params.good, 1e6);
    let r = reckon(&mut sim);
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].to, b);
    assert_eq!(
        (r[0].cells.first(), r[0].cells.last()),
        (Some(&from), Some(&to))
    );
    assert!(r[0].worth_h_year > 0.0);
    assert!(
        (r[0].cost_h - r[0].length_m * params.lay_h_m).abs() < 1e-6,
        "copper in hand costs nothing more: {}",
        r[0].cost_h
    );
    let worth = r[0].worth_h_year;
    assert!(worth * params.life_years > r[0].cost_h, "it repays");
    // Half the errands, half the worth: a fee each.
    sim.people_mut_for_tests()
        .contacts
        .years
        .get_mut(&(year, sa, sb))
        .expect("contacts")
        .bought = 2_500;
    assert!((reckon(&mut sim)[0].worth_h_year * 2.0 - worth).abs() < 1e-6 * worth.max(1.0));
    // It begins it, marked out with what it reckoned, and strings it a metre each lay_h_m hours
    // of work from its copper; only whole does it carry.
    sim.with_ctx_for_tests(|pop, ctx| pop.review_telegraph_for_tests(ctx, a));
    let t = sim.land().wires.telegraphs[0].clone();
    assert_eq!((t.a, t.b, t.laid_m), (a, b, 0.0));
    assert!(t.worth_h > 0.0 && !t.whole());
    // Already joined to it: nothing more to weigh there.
    assert!(reckon(&mut sim).is_empty());
    sim.with_ctx_for_tests(|pop, ctx| pop.telegraph_work_for_tests(ctx, a, t.id, 10.0));
    let laid = sim.land().wires.telegraphs[0].laid_m;
    assert!((laid - 10.0 / params.lay_h_m).abs() < 1e-9, "{laid}");
    // The far office strings none of it.
    sim.with_ctx_for_tests(|pop, ctx| pop.telegraph_work_for_tests(ctx, b, t.id, 10.0));
    assert_eq!(sim.land().wires.telegraphs[0].laid_m, laid);
    sim.with_ctx_for_tests(|pop, ctx| pop.telegraph_work_for_tests(ctx, a, t.id, 1e9));
    assert!(sim.land().wires.telegraphs[0].whole());
    // Saved and loaded exactly.
    let before = sim.land().wires.clone();
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved = persist::save(
        &mut sim,
        &saves,
        commons_persist::SaveKind::Manual,
        "telegraph",
    )
    .expect("saves");
    let loaded = persist::load(&saved.path, content()).expect("loads");
    assert_eq!(loaded.land().wires, before);
    let (x, y) = (
        persist::encode_sections(&sim),
        persist::encode_sections(&loaded),
    );
    for (p, q) in x.iter().zip(&y) {
        assert!(p.bytes == q.bytes, "section `{}` differs", p.tag);
    }
}

/// The chronicle's entries telling a conveyance laid whole, oldest first.
fn laid_entries(sim: &Sim) -> Vec<civ_agents::ChronicleEvent> {
    sim.people()
        .chronicle
        .iter()
        .filter(|e| e.kind == civ_agents::ChronicleKind::ConveyanceLaid)
        .cloned()
        .collect()
}

/// Saves `sim` and loads it: every section of the loaded world is the same.
fn saves_alike(sim: &mut Sim) -> Sim {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved =
        persist::save(sim, &saves, commons_persist::SaveKind::Manual, "telegraph").expect("saves");
    let loaded = persist::load(&saved.path, content()).expect("loads");
    let (a, b) = (
        persist::encode_sections(sim),
        persist::encode_sections(&loaded),
    );
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(&b) {
        assert!(x.bytes == y.bytes, "section `{}` differs", x.tag);
    }
    loaded
}

#[test]
fn a_wire_an_office_strings_whole_is_told_once_in_the_chronicle() {
    use civ_agents::Conveyance;
    use civ_land::ways::{Keeper, Rank, Segment, Surface, WALK, Way};
    let mut sim = world();
    let map = sim.map().clone();
    let [(a, sa, from), (b, sb, to)] = pair(&sim);
    office(&mut sim, a);
    office(&mut sim, b);
    let cells = straight(map.width, from, to);
    let way = sim.allocate_id_for_tests();
    let today = sim.now().day_index();
    sim.land_mut_for_tests().ways.add(Way {
        id: way,
        begun: today,
        segments: vec![Segment {
            cells: cells[1..cells.len() - 1].to_vec(),
            corridor_m: 4.0,
            built_m: 4.0,
            usable_m: 4.0,
            surface: Surface::Cleared,
            keeper: Keeper::Nobody,
            kept: today,
        }],
        modes: WALK,
        trips: 0.0,
        trips_day: today,
        rank: Rank::Lane,
        track: None,
    });
    let params = sim.rules().land.wire.expect("the core lays wire");
    let wire = sim
        .with_ctx_for_tests(|pop, ctx| pop.begin_telegraph(ctx, a, b))
        .expect("a route along the way");
    let t = sim.land().wires.telegraphs[0].clone();
    assert_eq!((t.id, t.laid_m), (wire, 0.0));
    let work = |sim: &mut Sim, h: PermanentId, hours: f64| {
        sim.with_ctx_for_tests(|pop, ctx| pop.telegraph_work_for_tests(ctx, h, wire, hours));
    };
    // Marked out, and ten hours of it strung, it is told nowhere.
    assert!(laid_entries(&sim).is_empty());
    set(&mut sim, a, params.good, 1e6);
    work(&mut sim, a, 10.0);
    assert!(sim.land().wires.telegraphs[0].laid_m > 0.0);
    assert!(!sim.land().wires.telegraphs[0].whole());
    assert!(laid_entries(&sim).is_empty());
    // What stands there, as the observer tells it (breadth slice B04).
    let stands = |sim: &Sim, at: Option<PermanentId>, key: &str| {
        civ_sim::look::installed(sim, at)
            .into_iter()
            .find(|m| m.key == key)
            .map(|m| (m.standing, m.in_use))
    };
    let wires = "telegraph_line";
    assert_eq!(stands(&sim, None, wires), None, "part strung, no line");
    // The rest strung, it is told once: the office's elder, its length from its office to the
    // far office's household and settlement, and that the two can send messages along it, at its
    // far end.
    work(&mut sim, a, 1e9);
    assert!(sim.land().wires.telegraphs[0].whole());
    let told = laid_entries(&sim);
    assert_eq!(told.len(), 1, "{told:?}");
    let e = &told[0];
    assert_eq!(e.number, f64::from(Conveyance::Telegraph as u8));
    assert_eq!(e.settlement, Some(sa));
    let x = sim.people().household(a).expect("the office");
    assert_eq!(e.people.len(), 1);
    assert!(x.members.contains(&e.people[0]));
    assert_eq!(
        e.place,
        Some(civ_agents::population::cell_centre(&map, to as usize))
    );
    let elder = sim.people().name_of(e.people[0]);
    let village = sim
        .land()
        .settlements
        .iter()
        .find(|s| s.id == sb)
        .expect("the far settlement")
        .name
        .clone();
    let words = sim.chronicle_words(e);
    eprintln!("{words}");
    // The far office's household is named by its elder, one of its members.
    let keepers = &sim.people().household(b).expect("the far office").members;
    assert!(
        keepers.iter().any(|&k| words
            == format!(
                "{elder}'s household finished stringing its telegraph wire: it runs {:.0} m from \
                 its office to the office of {}'s household in {village}, and the two offices can \
                 send messages along it.",
                t.length_m,
                sim.people().name_of(k)
            )),
        "{words}"
    );
    // More work on it, whole, by either office tells nothing more; it saves and loads exactly,
    // the entry with it.
    work(&mut sim, a, 1e9);
    work(&mut sim, b, 1e9);
    assert_eq!(laid_entries(&sim).len(), 1);
    let loaded = saves_alike(&mut sim);
    assert_eq!(laid_entries(&loaded), told);
    // It stands once in the world, and in each of the places it joins; broken, it is not in use,
    // and neither are the instruments at its ends.
    let instrument = "core:good/telegraph_instrument";
    for (at, instruments) in [(None, 2), (Some(sa), 1), (Some(sb), 1)] {
        for broken in [false, true] {
            sim.land_mut_for_tests().wires.telegraphs[0].broken = broken;
            let on = u32::from(!broken);
            assert_eq!(stands(&sim, at, wires), Some((1, Some(on))));
            assert_eq!(
                stands(&sim, at, instrument),
                Some((instruments, Some(instruments * on)))
            );
        }
    }
}

/// The second household of settlement `s` (with people), other than `not`.
fn another(sim: &Sim, s: PermanentId, not: PermanentId) -> PermanentId {
    sim.people()
        .households
        .iter()
        .map(|(_, h)| h)
        .filter(|h| h.settlement == Some(s) && !h.members.is_empty() && h.id != not)
        .map(|h| h.id)
        .min()
        .expect("another household")
}

#[test]
fn a_household_asks_by_wire_what_is_offered_before_it_walks_and_acts_on_the_answer() {
    use civ_agents::ledger::Channel;
    use civ_agents::market::Offer;
    use civ_agents::reports::{Errand, ReportHow, TelegramStage};
    let mut sim = world();
    let [(a, sa, _), (b, sb, _)] = pair(&sim);
    office(&mut sim, a);
    office(&mut sim, b);
    let (h, y) = (another(&sim, sa, a), another(&sim, sb, b));
    let food = sim
        .rules()
        .catalog
        .goods
        .iter()
        .position(|g| g.purpose == civ_agents::params::GoodUse::Food && g.kcal_per_kg > 0.0)
        .expect("a food");
    let offer = Offer {
        good: food as u16,
        payment: food as u16,
        price: 1.0,
        units: 40.0,
        ask_h: 0.5,
    };
    let errand = Errand {
        market: sb,
        seller: y,
        firm: false,
        good: food as u16,
        payment: food as u16,
        units: 10.0,
        home_h: 1.0,
        share: 0.5,
        day: sim.now().day_index(),
        by_boat: None,
        by_cart: None,
        by_ride: None,
    };
    let setup = |sim: &mut Sim| {
        for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
            if x.id == y {
                x.offers = vec![offer];
            }
        }
        sim.people_mut_for_tests().reports.errands.insert(h, errand);
    };
    setup(&mut sim);
    let year = sim
        .now()
        .day_index()
        .div_euclid(civ_core::time::DAYS_PER_YEAR);
    sim.people_mut_for_tests()
        .contacts
        .years
        .entry((year, sa, sb))
        .or_default()
        .missed[0] = 50;
    let ask =
        |sim: &mut Sim| sim.with_ctx_for_tests(|pop, ctx| pop.hand_in_telegram_for_tests(ctx, h));
    // No wire between the offices: nothing to ask by.
    assert!(!ask(&mut sim));
    let wire = sim.allocate_id_for_tests();
    sim.land_mut_for_tests()
        .wires
        .telegraphs
        .push(civ_land::wire::Telegraph {
            id: wire,
            a,
            b,
            cells: vec![0, 1],
            length_m: 100.0,
            laid_m: 50.0,
            broken: false,
            worth_h: 1.0,
        });
    assert!(!ask(&mut sim), "not while it is being strung");
    sim.land_mut_for_tests().wires.telegraphs[0].laid_m = 100.0;
    // With trips there going for nothing, it asks, and only once.
    assert!(ask(&mut sim));
    assert!(!ask(&mut sim));
    let waits =
        |sim: &mut Sim| sim.with_ctx_for_tests(|pop, ctx| pop.waits_on_telegram_for_tests(ctx, h));
    assert!(waits(&mut sim), "it waits on the answer before it sets out");
    let t = sim.people().reports.telegrams[&h].clone();
    assert_eq!(
        (t.near, t.far, t.market, t.stage),
        (a, b, sb, TelegramStage::Handed)
    );
    // Handed in, it pays the office a fee in food and waits in its operator's queue: sent within
    // the hours the office is kept.
    let paid = |sim: &Sim| -> f64 {
        let goods = &sim.rules().catalog.goods;
        (0..goods.len())
            .map(|g| sim.people().transfers.get(Channel::Telegraph, g) * goods[g].kcal_per_kg)
            .sum()
    };
    sim.with_ctx_for_tests(|pop, ctx| pop.telegrams_handed_for_tests(ctx));
    let fee = civ_agents::population::TELEGRAM_FEE_FOOD_DAYS
        * sim.rules().people.household.daily_kcal_per_person;
    assert!(
        (paid(&sim) - fee).abs() < 1e-6 * fee,
        "{} of {fee}",
        paid(&sim)
    );
    let t = sim.people().reports.telegrams[&h].clone();
    assert_eq!(t.stage, TelegramStage::Asked);
    let of_day = t.due.rem_euclid(1440);
    assert!(t.due > sim.now().minutes() && (8 * 60..=20 * 60 + 10).contains(&of_day));
    // Sent at its minute, it waits in the far office's queue.
    sim.advance_minutes(t.due - sim.now().minutes() + 1)
        .expect("lives");
    let t2 = sim.people().reports.telegrams[&h].clone();
    assert_eq!(t2.stage, TelegramStage::Answering);
    assert!(t2.due > t.due);
    // Answered at its minute with what the market's sellers offer as they stand, told by the far
    // operator, and walked home; with it the word the operator heard of a fire there.
    setup(&mut sim);
    let far_operator = sim
        .with_ctx_for_tests(|pop, ctx| pop.telegraph_office(ctx, b))
        .expect("an office")
        .0;
    let today = sim.now().day_index();
    let fire = {
        let word = &mut sim.people_mut_for_tests().word;
        let c = word.make(civ_agents::word::Claim {
            id: 0,
            kind: civ_agents::word::ClaimKind::Fire,
            settlement: sb,
            day: today,
            subject: None,
            grievance: None,
            suspected: None,
            fire: None,
            event: None,
        });
        word.hear(far_operator, c, today, None, None);
        c
    };
    sim.advance_minutes(t2.due - sim.now().minutes() + 1)
        .expect("lives");
    let t3 = sim.people().reports.telegrams[&h].clone();
    assert_eq!(t3.stage, TelegramStage::Walking);
    let operator = sim
        .with_ctx_for_tests(|pop, ctx| pop.telegraph_office(ctx, b))
        .expect("an office")
        .0;
    let told = t3
        .answer
        .iter()
        .find(|r| r.seller == y)
        .copied()
        .expect("the seller's offer");
    assert_eq!(
        (told.market, told.good, told.units, told.how, told.from),
        (sb, food as u16, 40.0, ReportHow::Told, Some(operator))
    );
    assert_eq!(told.day, t2.due.div_euclid(1440));
    // Delivered, it holds it as a report, and its errand stands: the seller still offers it.
    setup(&mut sim);
    sim.advance_minutes(t3.due - sim.now().minutes() + 1)
        .expect("lives");
    assert!(!sim.people().reports.telegrams.contains_key(&h));
    assert!(
        sim.people()
            .reports
            .of(h)
            .iter()
            .any(|r| r.market == sb && r.how == ReportHow::Told && r.from == Some(operator))
    );
    assert!(sim.people().reports.errands.contains_key(&h));
    // Each of its people heard of the fire, told by the far operator.
    let members = sim.people().household(h).expect("h").members.clone();
    assert!(!members.is_empty());
    for m in members {
        let heard = sim
            .people()
            .word
            .heard_by(m)
            .iter()
            .find(|x| x.claim == fire)
            .copied()
            .expect("heard of the fire");
        assert_eq!(heard.from, Some(far_operator));
    }
    assert!(!waits(&mut sim));
    // Asked again where the seller has nothing left: the answer lets the errand go.
    sim.people_mut_for_tests().reports.errands.insert(h, errand);
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == y {
            x.offers.clear();
        }
    }
    let now = sim.now().minutes();
    let blank = |stage| civ_agents::reports::Telegram {
        near: a,
        far: b,
        market: sb,
        handed: now,
        due: now,
        stage,
        answer: Vec::new(),
        claims: Vec::new(),
        teller: None,
    };
    sim.people_mut_for_tests()
        .reports
        .telegrams
        .insert(h, blank(TelegramStage::Walking));
    sim.with_ctx_for_tests(|pop, ctx| pop.telegrams_due_for_tests(ctx));
    assert!(!sim.people().reports.telegrams.contains_key(&h));
    assert!(!sim.people().reports.errands.contains_key(&h));
    // A telegram whose wire is down is lost.
    sim.land_mut_for_tests().wires.telegraphs[0].broken = true;
    sim.people_mut_for_tests()
        .reports
        .telegrams
        .insert(h, blank(TelegramStage::Asked));
    sim.with_ctx_for_tests(|pop, ctx| pop.telegrams_due_for_tests(ctx));
    assert!(!sim.people().reports.telegrams.contains_key(&h));
}

#[test]
fn a_telegram_waiting_on_its_answer_saves_and_loads_exactly() {
    use civ_agents::reports::{PriceReport, ReportHow, Telegram, TelegramStage};
    let mut sim = world();
    let [(a, _, _), (b, sb, _)] = pair(&sim);
    let h = another(&sim, sim.land().settlements[0].id, a);
    sim.people_mut_for_tests().reports.telegrams.insert(
        h,
        Telegram {
            near: a,
            far: b,
            market: sb,
            handed: 120,
            due: 610,
            stage: TelegramStage::Walking,
            answer: vec![PriceReport {
                market: sb,
                seller: b,
                firm: false,
                good: 3,
                payment: 4,
                price: 1.5,
                ask_h: 0.25,
                units: 12.0,
                day: 0,
                how: ReportHow::Told,
                from: Some(b),
            }],
            claims: vec![7, 9],
            teller: Some(b),
        },
    );
    let before = sim.people().reports.clone();
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved = persist::save(
        &mut sim,
        &saves,
        commons_persist::SaveKind::Manual,
        "telegrams",
    )
    .expect("saves");
    let loaded = persist::load(&saved.path, content()).expect("loads");
    assert_eq!(loaded.people().reports, before);
    let (x, y) = (
        persist::encode_sections(&sim),
        persist::encode_sections(&loaded),
    );
    for (p, q) in x.iter().zip(&y) {
        assert!(p.bytes == q.bytes, "section `{}` differs", p.tag);
    }
}

#[test]
fn the_observer_shows_offices_their_wires_and_who_waits_on_an_answer() {
    use civ_agents::reports::{Errand, Telegram, TelegramStage};
    let mut sim = world();
    // Ten days for homes to stand.
    sim.advance_minutes(10 * 24 * 60).expect("lives");
    let [(_, sa, _), (b, sb, _)] = pair(&sim);
    let a = sim
        .land()
        .buildings
        .iter()
        .map(|x| x.household)
        .filter(|&h| sim.people().household(h).and_then(|x| x.settlement) == Some(sa))
        .min()
        .expect("a household with a building");
    office(&mut sim, a);
    office(&mut sim, b);
    let wire = sim.allocate_id_for_tests();
    sim.land_mut_for_tests()
        .wires
        .telegraphs
        .push(civ_land::wire::Telegraph {
            id: wire,
            a,
            b,
            cells: vec![0, 1, 2],
            length_m: 2400.0,
            laid_m: 960.0,
            broken: false,
            worth_h: 1.0,
        });
    let seen = |sim: &Sim| -> Vec<(bool, f32, String)> {
        let bytes = civ_sim::frames::ways::ways_response(sim);
        let response =
            civ_schema::flatbuffers::root::<civ_schema::wire::Response>(&bytes).expect("wire");
        response
            .body_as_ways()
            .expect("ways")
            .currents()
            .expect("lines")
            .iter()
            .map(|l| {
                (
                    l.telegraph(),
                    l.laid(),
                    l.words().unwrap_or_default().to_owned(),
                )
            })
            .collect()
    };
    let rev = civ_sim::frames::ways::ways_rev(&sim);
    let s = seen(&sim);
    assert_eq!(s.len(), 1);
    assert!(s[0].0 && (s[0].1 - 0.4).abs() < 1e-6, "{s:?}");
    assert!(
        s[0].2.starts_with("Telegraph wire of 2400 m from ") && s[0].2.ends_with(", 40% strung."),
        "{}",
        s[0].2
    );
    sim.land_mut_for_tests().wires.telegraphs[0].laid_m = 2400.0;
    assert_ne!(
        civ_sim::frames::ways::ways_rev(&sim),
        rev,
        "strung, the layer changes"
    );
    // A household of the first settlement waits on an answer about its errand there.
    let h = another(&sim, sa, a);
    let errand = Errand {
        market: sb,
        seller: b,
        firm: false,
        good: 0,
        payment: 0,
        units: 1.0,
        home_h: 1.0,
        share: 0.5,
        day: sim.now().day_index(),
        by_boat: None,
        by_cart: None,
        by_ride: None,
    };
    sim.people_mut_for_tests().reports.errands.insert(h, errand);
    let now = sim.now().minutes();
    sim.people_mut_for_tests().reports.telegrams.insert(
        h,
        Telegram {
            near: a,
            far: b,
            market: sb,
            handed: now,
            due: now + 600,
            stage: TelegramStage::Asked,
            answer: Vec::new(),
            claims: Vec::new(),
            teller: None,
        },
    );
    assert!(seen(&sim)[0].2.ends_with(", strung; 1 telegram on it now."));
    let words = civ_sim::frames::markets::errand_words(&sim, h);
    assert!(
        words.contains("; waiting on an answer by telegraph, asked at "),
        "{words}"
    );
    // The office's home says it is one, who keeps it and what waits in its queue.
    let home = sim
        .land()
        .buildings
        .iter()
        .find(|x| x.household == a)
        .map(|x| x.id)
        .expect("its first building");
    let bytes = civ_sim::frames::buildings::buildings_response(&sim);
    let response =
        civ_schema::flatbuffers::root::<civ_schema::wire::Response>(&bytes).expect("wire");
    let words = response
        .body_as_buildings()
        .expect("buildings")
        .buildings()
        .expect("a list")
        .iter()
        .find(|x| x.id() == home.get())
        .expect("its home")
        .wire()
        .unwrap_or_default()
        .to_owned();
    assert!(
        words.contains("Telegraph office kept by ")
            && words.contains("; 1 wire, 1 telegram in its queue"),
        "{words}"
    );
}

#[test]
fn a_household_that_knows_the_telegraph_and_writes_wants_an_instrument_where_another_settlement_knows_it()
 {
    let mut sim = world();
    let [(a, _, _), (b, _, _)] = pair(&sim);
    let instrument = good(&sim, "core:good/telegraph_instrument");
    let keep =
        |sim: &mut Sim| sim.with_ctx_for_tests(|pop, ctx| pop.keep_for_tests(ctx, a)[instrument]);
    assert_eq!(keep(&mut sim), 0.0, "nobody knows the telegraph");
    teach(&mut sim, a, "core:technique/telegraphy");
    teach(&mut sim, a, "core:technique/writing");
    assert_eq!(keep(&mut sim), 0.0, "nobody elsewhere to wire to");
    teach(&mut sim, b, "core:technique/telegraphy");
    assert!(keep(&mut sim) >= 1.0, "one, to be an office");
}

/// A tool's materials are kept as many steps back as the household knows the way (M11d, from the
/// demo): an office to be short of the instrument's iron keeps the bloom it is forged from, and
/// the bog ore and charcoal the bloom is smelted with, once it knows how to burn charcoal; until
/// then the bloomery is no way it can work and no ore is kept.
#[test]
fn an_office_to_be_short_of_iron_keeps_bog_ore_toward_its_instrument_once_it_knows_the_whole_way() {
    let mut sim = world();
    let [(a, _, _), (b, _, _)] = pair(&sim);
    let [instrument, copper, timber, iron, bloom, ore, charcoal] = [
        "core:good/telegraph_instrument",
        "core:good/copper",
        "core:good/timber",
        "core:good/iron",
        "core:good/iron_bloom",
        "core:good/iron_ore",
        "core:good/charcoal",
    ]
    .map(|id| good(&sim, id));
    for t in [
        "core:technique/telegraphy",
        "core:technique/writing",
        "core:technique/bloomery",
        "core:technique/forging",
    ] {
        teach(&mut sim, a, t);
    }
    teach(&mut sim, b, "core:technique/telegraphy");
    for (g, kg) in [
        (copper, 10.0),
        (timber, 4.0),
        (iron, 0.0),
        (bloom, 0.0),
        (ore, 0.0),
        (charcoal, 0.0),
    ] {
        set(&mut sim, a, g, kg);
    }
    let keep = |sim: &mut Sim| sim.with_ctx_for_tests(|pop, ctx| pop.keep_for_tests(ctx, a));
    let k = keep(&mut sim);
    assert!(k[instrument] >= 1.0, "wanted");
    assert!(k[iron] >= 8.0, "its iron is kept: {}", k[iron]);
    assert_eq!(
        k[ore], 0.0,
        "no charcoal to be had: the bloomery is no way yet"
    );
    teach(&mut sim, a, "core:technique/charcoal_burning");
    let k = keep(&mut sim);
    // Eight kilograms of bar from ten of bloom, and that from eighty of ore and its charcoal.
    assert!(k[bloom] >= 10.0 - 1e-6, "the bloom: {}", k[bloom]);
    assert!(k[ore] >= 80.0 - 1e-6, "the ore: {}", k[ore]);
    assert!(k[charcoal] > 0.0, "the charcoal: {}", k[charcoal]);
}

/// Iron by trade (§8 19, tenth; M11d's fourteenth part's "Not yet": no settlement sells any; research
/// 08-03: a smith works from bar stock bought as working capital): an office to be, short only of
/// its instrument's iron, which it keeps and cannot make, weighs the bar iron a neighbour offers
/// as salvage toward a tool is weighed, and would buy what it is short of, a load at a time.
/// Before, no household bought a worked material: iron was kept toward the instrument but only
/// ever made.
#[test]
fn an_office_to_be_short_of_iron_buys_the_bar_iron_a_neighbour_offers() {
    let mut sim = world();
    let [(a, sa, _), (b, _, _)] = pair(&sim);
    let [copper, timber, iron, grain] = [
        "core:good/copper",
        "core:good/timber",
        "core:good/iron",
        "core:good/grain",
    ]
    .map(|id| good(&sim, id));
    for t in [
        "core:technique/telegraphy",
        "core:technique/writing",
        "core:technique/bloomery",
        "core:technique/forging",
    ] {
        teach(&mut sim, a, t);
    }
    teach(&mut sim, b, "core:technique/telegraphy");
    for (g, kg) in [(copper, 10.0), (timber, 4.0), (iron, 0.0), (grain, 800.0)] {
        set(&mut sim, a, g, kg);
    }
    let k = sim.with_ctx_for_tests(|pop, ctx| pop.keep_for_tests(ctx, a));
    assert!(k[iron] >= 8.0, "its iron is kept: {}", k[iron]);
    // A neighbour holds bar iron and offers it for grain.
    let seller = another(&sim, sa, a);
    set(&mut sim, seller, iron, 50.0);
    if let Some(h) = sim
        .people_mut_for_tests()
        .households
        .iter_mut()
        .map(|(_, h)| h)
        .find(|h| h.id == seller)
    {
        h.offers = vec![civ_agents::market::Offer {
            good: iron as u16,
            payment: grain as u16,
            price: 2.0,
            units: 50.0,
            ask_h: 1.0,
        }];
    }
    let deal =
        sim.with_ctx_for_tests(|pop, ctx| pop.neighbours_deal_for_tests(ctx, a, Some(seller)));
    assert!(
        deal.is_some_and(|(g, units, _)| g == iron && units >= 1.0 && units <= k[iron] + 1e-6),
        "it would buy the iron it is short of: {deal:?}"
    );
}

/// Prospecting (M11d): an office to be short of its instrument's copper, whose settlement knows no
/// body of copper ore, sends someone to look over the kind of ground it lies in, and finds an
/// outcrop where they look; the same household without the want does not go, and in the same days
/// nobody's other walks pass near it.
#[test]
fn an_office_to_be_short_of_copper_looks_for_it_and_finds_an_outcrop_nobody_passed() {
    let found = |want: bool| -> bool {
        let mut sim = world();
        let [(a, sa, _), (b, _, _)] = pair(&sim);
        let ore = good(&sim, "core:good/copper_ore");
        let max_walk = sim
            .rules()
            .catalog
            .activities
            .iter()
            .find(|x| x.id == "core:activity/dig_ore")
            .map(|x| f64::from(x.max_walk_minutes))
            .expect("digging ore");
        // An outcrop at each place the household would look on the coming days that lies twenty
        // minutes out or more, beyond the ground its daily round crosses: the same places whether
        // or not it wants copper. At each, as which day it finds the time to go hangs on its other
        // work (its homes to build, whether it wants an oven).
        let today = sim.now().day_index();
        let places: Vec<(f32, f32)> = (today + 1..today + 30)
            .filter_map(|day| {
                sim.with_ctx_for_tests(|pop, ctx| {
                    pop.prospect_points_for_tests(ctx, a, ore, max_walk, day)
                })
                .filter(|p| p.walk_min >= 20.0)
                .map(|p| p.at)
            })
            .collect();
        assert!(!places.is_empty(), "copper ground beyond the daily round");
        // The only copper to be had: a household that comes on ore lying loose on the uplands
        // first gathers it there and looks for no body, so what lies loose is gone.
        let loose = sim
            .rules()
            .land
            .resources
            .iter()
            .position(|r| r.good == ore);
        if let Some(r) = loose {
            sim.land_mut_for_tests().stocks[r].fill(0.0);
        }
        let bodies: Vec<PermanentId> = places
            .into_iter()
            .map(|at| {
                sim.place_deposit(at, "core:good/copper_ore", 10.0, true)
                    .expect("placed")
            })
            .collect();
        if want {
            for t in [
                "core:technique/telegraphy",
                "core:technique/writing",
                "core:technique/copper_smelting",
            ] {
                teach(&mut sim, a, t);
            }
            teach(&mut sim, b, "core:technique/telegraphy");
            for (g, kg) in [("core:good/iron", 8.0), ("core:good/timber", 4.0)] {
                let g = good(&sim, g);
                set(&mut sim, a, g, kg);
            }
        }
        for _ in 0..30 {
            sim.advance_minutes(24 * 60).expect("advances");
            if bodies.iter().any(|&b| sim.people().knows_deposit(sa, b)) {
                return true;
            }
        }
        false
    };
    assert!(found(true), "it looked and found an outcrop");
    assert!(!found(false), "nobody passed near one without looking");
}

/// Gives `household` its first home, where and as it would lay it out now, built whole: begun, then
/// put up finished in its place.
fn settle_in_first_home(sim: &mut Sim, household: PermanentId) -> PermanentId {
    let spec = sim
        .with_ctx_for_tests(|pop, ctx| {
            let id = pop.begin_home_for_tests(ctx, household)?;
            let begun = ctx.land.buildings.iter().find(|b| b.id == id)?.clone();
            ctx.land.buildings.retain(|b| b.id != id);
            ctx.land.plots.retain(|p| p.id != begun.plot);
            ctx.land.earthworks.retain(|w| w.plot != Some(begun.plot));
            Some(begun.spec)
        })
        .expect("a first home");
    sim.place_building_for_tests(household, spec, civ_grammar::Stage::ALL.len() as u8)
        .expect("placed")
}

/// A household that wants an instrument and holds what it is made of builds it (M11d, fourth
/// part): until the recipe had a work that made it, an instrument wanted was never built. It lives
/// in a finished home, the first it would have built, so the making does not wait on that home's
/// building: the scene once lived its household through its first hut, and whether it made an
/// instrument before the hut took its timber came down to who began a hut when (§9, "A home site
/// is planned afresh at every call"). What it made is accounted for, and a world saved as it
/// begins goes on as the unsaved one does.
#[test]
fn an_office_to_be_holding_its_copper_iron_and_timber_builds_its_instrument() {
    an_office_to_be_builds_its_instrument(world());
}

/// [`an_office_to_be_holding_its_copper_iron_and_timber_builds_its_instrument`] in `sim` (of any
/// identity, [`world_of`]).
fn an_office_to_be_builds_its_instrument(mut sim: Sim) {
    let [(a, _, _), (b, _, _)] = pair(&sim);
    let [instrument, copper, timber, iron] = [
        "core:good/telegraph_instrument",
        "core:good/copper",
        "core:good/timber",
        "core:good/iron",
    ]
    .map(|id| good(&sim, id));
    teach(&mut sim, a, "core:technique/telegraphy");
    teach(&mut sim, a, "core:technique/writing");
    teach(&mut sim, b, "core:technique/telegraphy");
    for (g, kg) in [(copper, 20.0), (timber, 10.0), (iron, 16.0)] {
        set(&mut sim, a, g, kg);
    }
    let home = settle_in_first_home(&mut sim, a);
    // What the scene stands on: a finished home of its own and nothing of its under way, an
    // instrument wanted, and what the recipe asks of each good held.
    let catalog = sim.rules().catalog.clone();
    let mine: Vec<_> = sim
        .land()
        .buildings
        .iter()
        .filter(|x| x.household == a)
        .collect();
    assert!(
        mine.iter().any(|x| x.id == home
            && x.finished()
            && x.standing()
            && catalog.is_dwelling(&x.spec.program)),
        "it lives in a finished home"
    );
    assert!(
        mine.iter().all(|x| x.finished()),
        "nothing of it is under way"
    );
    assert!(
        sim.with_ctx_for_tests(|pop, ctx| pop.keep_for_tests(ctx, a)[instrument]) >= 1.0,
        "it wants an instrument"
    );
    let hh = sim.people().household(a).expect("household");
    assert!(hh.sheltered, "its stores are under its roof");
    let recipe = catalog
        .recipes
        .iter()
        .find(|r| r.id == "core:recipe/build_telegraph_instrument")
        .expect("the recipe");
    assert_eq!(recipe.outputs, vec![(instrument, 1.0)]);
    let before = hh.stores.clone();
    for &(g, kg) in &recipe.inputs {
        assert!(
            before[g] >= kg,
            "it holds the {kg} kg of {g} an instrument takes"
        );
    }
    let mut loaded = saves_alike(&mut sim);
    for s in [&mut sim, &mut loaded] {
        for _ in 0..10 {
            s.advance_minutes(24 * 60).expect("advances");
        }
    }
    for s in [&sim, &loaded] {
        let held = |g: usize| s.people().household(a).expect("household").stores[g];
        let made = held(instrument);
        assert!(made > 0.0, "building it: {made} of an instrument");
        assert!(held(iron) < 16.0, "its iron went into it");
        // What was made took the recipe's copper and iron for it from the household's stores (at
        // least: a tool made by a hand new to the work is less than a whole one, its quality).
        for g in [copper, iron] {
            let per = recipe
                .inputs
                .iter()
                .find(|i| i.0 == g)
                .map(|i| i.1)
                .expect("an input");
            let used = before[g] - held(g);
            assert!(
                used >= per * made - 1e-9,
                "{used} kg of good {g} used for {made} of an instrument"
            );
        }
    }
    let (x, y) = (
        persist::encode_sections(&sim),
        persist::encode_sections(&loaded),
    );
    for (x, y) in x.iter().zip(&y) {
        assert!(x.bytes == y.bytes, "section `{}` differs", x.tag);
    }
}

/// A material made toward a tool is worth a session whatever its length, and its effort grows
/// with its hours, so a household works the shortest session (M11d, fourth part): one holding the
/// bloom and charcoal for a whole day at the hearth forges its instrument's bar, where before it
/// never did (the session it weighed was a whole day of heavy work, never worth its effort).
#[test]
fn a_household_with_bloom_and_charcoal_enough_for_a_long_day_forges_its_bar() {
    let mut sim = world();
    let [(a, _, _), (b, _, _)] = pair(&sim);
    let [instrument, timber, iron, bloom, charcoal] = [
        "core:good/telegraph_instrument",
        "core:good/timber",
        "core:good/iron",
        "core:good/iron_bloom",
        "core:good/charcoal",
    ]
    .map(|id| good(&sim, id));
    // Forging alone: the bloom it holds is all the bloom it has.
    for t in [
        "core:technique/telegraphy",
        "core:technique/writing",
        "core:technique/forging",
    ] {
        teach(&mut sim, a, t);
    }
    teach(&mut sim, b, "core:technique/telegraphy");
    for (g, kg) in [
        (timber, 10.0),
        (iron, 0.0),
        (bloom, 10.0),
        (charcoal, 100.0),
    ] {
        set(&mut sim, a, g, kg);
    }
    let k = sim.with_ctx_for_tests(|pop, ctx| pop.keep_for_tests(ctx, a));
    assert!(
        k[instrument] >= 1.0 && k[iron] >= 8.0,
        "it wants the instrument's iron"
    );
    for _ in 0..20 {
        sim.advance_minutes(24 * 60).expect("advances");
    }
    let left = sim.people().household(a).expect("household").stores[bloom];
    assert!(
        left <= 5.0,
        "it forged bar from its bloom: {left:.1} kg of 10 left"
    );
}

/// Telegraphy's way on from a find: a smith of iron and copper who writes finds it over a day at
/// the forge. Nobody elsewhere knows it, so their household wants no instrument: there is nobody
/// to send to. Once someone of another settlement knows it too, the household, living on, builds
/// one of what it holds and is an office. Only the odds and the build's hours are shortened, and
/// its people are practised smiths.
#[test]
fn a_smith_who_finds_the_telegraph_opens_an_office_once_another_settlement_knows_it() {
    let mut sim = world();
    let [(a, _, _), (b, _, _)] = pair(&sim);
    let t = sim
        .rules()
        .catalog
        .technique_index("core:technique/telegraphy")
        .expect("telegraphy");
    let catalog = &mut sim.rules_mut_for_tests().expect("rules").catalog;
    catalog.techniques[t].e50_h = 0.01;
    let build = catalog
        .recipes
        .iter()
        .position(|r| r.id == "core:recipe/build_telegraph_instrument")
        .expect("the recipe");
    catalog.recipes[build].unit_h = 10.0;
    let smithing = catalog
        .skills
        .iter()
        .position(|k| k.id == "core:skill/smithing")
        .expect("smithing");
    for id in ["writing", "forging", "copper_smelting"] {
        teach(&mut sim, a, &format!("core:technique/{id}"));
    }
    let [instrument, copper, iron, timber] = ["telegraph_instrument", "copper", "iron", "timber"]
        .map(|id| good(&sim, &format!("core:good/{id}")));
    for g in [copper, iron, timber] {
        set(&mut sim, a, g, 60.0);
    }
    settle_in_first_home(&mut sim, a);
    let found = |sim: &Sim| {
        let pop = sim.people();
        let members = &pop.household(a).expect("household").members;
        members.iter().any(|&m| {
            pop.person(m)
                .and_then(|p| p.know(t))
                .is_some_and(|k| k.known && k.source == civ_agents::person::KnowSource::Found)
        })
    };
    let forge = sim
        .rules()
        .catalog
        .activities
        .iter()
        .position(|x| x.id == "core:activity/forge_bar")
        .expect("forging bar");
    let now = sim.now();
    let members = sim
        .people()
        .household(a)
        .expect("household")
        .members
        .clone();
    for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
        if members.contains(&p.id) {
            p.set_skill(smithing, 1.0);
        }
    }
    for who in members {
        sim.with_ctx_for_tests(|pop, ctx| pop.discover_for_tests(ctx, who, forge, 8.0, now));
    }
    assert!(found(&sim), "forging bar finds the telegraph");
    let keep =
        |sim: &mut Sim| sim.with_ctx_for_tests(|pop, ctx| pop.keep_for_tests(ctx, a)[instrument]);
    assert!(keep(&mut sim) < 1.0, "nobody elsewhere to send to yet");
    teach(&mut sim, b, "core:technique/telegraphy");
    assert!(keep(&mut sim) >= 1.0, "now it wants an instrument");
    let kept = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.telegraph_office(ctx, a))
            .is_some()
    };
    for _ in 0..60 {
        sim.advance_minutes(24 * 60).expect("advances");
        if kept(&mut sim) {
            break;
        }
    }
    let made = sim.people().household(a).expect("household").stores[instrument];
    assert!(kept(&mut sim), "an office: {made} of an instrument");
}

/// Wood toward a tool's charcoal (M11d, sixth part): a household that wants an instrument, holds
/// its copper, timber and the ore for its iron, and knows the whole way from wood to bar gathers
/// wood beyond its hearth's for charcoal and burns it in mounds the size its shortfall calls for,
/// so the bloom and bar follow and the iron goes toward the instrument. Before, it burned only the
/// hearth's spare wood, a few kilograms a mound, and in 120 days held at most 15 kg of charcoal and
/// 0.3 kg of bar.
#[test]
fn a_household_short_of_charcoal_for_its_instruments_iron_gathers_wood_and_burns_it() {
    let mut sim = world();
    // Nobody tries at anything (slice B06): the hours it takes are a life's, not this chain of
    // work's, and which day they fall on moves the smelting. In four worlds, this one first, the
    // household had 1.5, 5.4, 8.0 and 7.5 kg of bar within the 60 days while it tried, and 7.4 to
    // 7.7 while nobody did; it burned as much charcoal either way.
    let k = &mut sim.rules_mut_for_tests().expect("rules").people.knowledge;
    (k.w_try, k.trying.w_least) = (0.0, 0.0);
    let [(a, _, _), (b, _, _)] = pair(&sim);
    let [instrument, copper, timber, iron, ore, charcoal] = [
        "core:good/telegraph_instrument",
        "core:good/copper",
        "core:good/timber",
        "core:good/iron",
        "core:good/iron_ore",
        "core:good/charcoal",
    ]
    .map(|id| good(&sim, id));
    for t in [
        "core:technique/telegraphy",
        "core:technique/writing",
        "core:technique/charcoal_burning",
        "core:technique/bloomery",
        "core:technique/forging",
    ] {
        teach(&mut sim, a, t);
    }
    teach(&mut sim, b, "core:technique/telegraphy");
    for (g, kg) in [
        (copper, 10.0),
        (timber, 4.0),
        (iron, 0.0),
        (ore, 80.0),
        (charcoal, 0.0),
    ] {
        set(&mut sim, a, g, kg);
    }
    // The ore it holds is the ore for its iron: none lies on the land to cut. (With bog ore near
    // home expected, since M11d's thirteenth part, at what cutting it gives, the household cut 46
    // kg of it in its first 18 days, 32 before, and burned more charcoal later; its charcoal ran
    // out on day 34, not 24, when its fields' sowing outweighed another mound for a week, and 45
    // kg of charcoal and 76 of ore lay unused through the sowing.)
    let r = sim
        .rules()
        .land
        .resources
        .iter()
        .position(|x| x.id == "iron_ore")
        .expect("bog ore");
    sim.land_mut_for_tests().stocks[r]
        .iter_mut()
        .for_each(|s| *s = 0.0);
    sim.people_mut_for_tests().rebuild_indexes();
    let (mut most_charcoal, mut most_iron) = (0.0f64, 0.0f64);
    for _ in 0..60 {
        sim.advance_minutes(24 * 60).expect("advances");
        let s = &sim.people().household(a).expect("household").stores;
        most_charcoal = most_charcoal.max(s[charcoal]);
        // Its bar, and the bar built into the instrument so far.
        most_iron = most_iron.max(s[iron] + 8.0 * s[instrument]);
    }
    assert!(
        most_charcoal >= 40.0,
        "it burned charcoal: {most_charcoal:.1} kg at most"
    );
    assert!(
        most_iron >= 4.0,
        "half the instrument's iron: {most_iron:.1} kg at most"
    );
}

/// A place 300 m from the home of `household` (its cell `home_cell`), on the first bearing whose
/// ground round it is within a quarter of an hour's walk on worn trails (in [`world`], the first
/// bearing, east, lies across a river): there, open arable ground south of the settlement.
fn open_ground_near(sim: &mut Sim, household: PermanentId, home_cell: u32) -> (f32, f32) {
    let home = sim.people().household(household).expect("household").home;
    let map = sim.map().clone();
    let w = map.width as i64;
    (0..16)
        .map(|k| {
            let bearing = k as f32 * std::f32::consts::TAU / 16.0;
            (
                home.0 + 300.0 * bearing.cos(),
                home.1 + 300.0 * bearing.sin(),
            )
        })
        .find(|&at| {
            let cell = civ_agents::population::cell_of(&map, at) as i64;
            sim.with_ctx_for_tests(|_, ctx| {
                let field =
                    ctx.nav
                        .travel_field(&ctx.map.elevation, home_cell as usize, 900.0, &|_| 1.0);
                (-2..=2).all(|dy| {
                    (-2..=2).all(|dx| field.seconds_to((cell + dy * w + dx) as usize).is_some())
                })
            })
        })
        .expect("open ground 300 m from home")
}

/// Iron ore dug from a body (B18): a household short only of iron for its instrument, knowing the
/// whole way from ore to bar and holding charcoal, with no bog ore on the land and a body of iron
/// ore showing a few minutes' walk from home, finds the body, digs it, and smelts what it dug.
#[test]
fn a_household_short_of_iron_digs_an_ore_body_showing_near_home_and_smelts_it() {
    let mut sim = world();
    let [(a, sa, home_cell), (b, _, _)] = pair(&sim);
    let [instrument, copper, timber, iron, bloom, ore, charcoal] = [
        "core:good/telegraph_instrument",
        "core:good/copper",
        "core:good/timber",
        "core:good/iron",
        "core:good/iron_bloom",
        "core:good/iron_ore",
        "core:good/charcoal",
    ]
    .map(|id| good(&sim, id));
    for t in [
        "core:technique/telegraphy",
        "core:technique/writing",
        "core:technique/charcoal_burning",
        "core:technique/bloomery",
        "core:technique/forging",
    ] {
        teach(&mut sim, a, t);
    }
    teach(&mut sim, b, "core:technique/telegraphy");
    for (g, kg) in [
        (copper, 10.0),
        (timber, 4.0),
        (iron, 0.0),
        (ore, 0.0),
        (charcoal, 200.0),
    ] {
        set(&mut sim, a, g, kg);
    }
    // No bog ore anywhere: what ore it gets it digs.
    let r = sim.rules().land.resource("iron_ore").expect("bog ore");
    sim.land_mut_for_tests().stocks[r].fill(0.0);
    sim.people_mut_for_tests().rebuild_indexes();
    let at = open_ground_near(&mut sim, a, home_cell);
    let body = sim
        .place_deposit(at, "core:good/iron_ore", 20.0, true)
        .expect("placed");
    let (mut most_ore, mut most_iron) = (0.0f64, 0.0f64);
    for _ in 0..90 {
        sim.advance_minutes(24 * 60).expect("advances");
        let s = &sim.people().household(a).expect("household").stores;
        most_ore = most_ore.max(s[ore]);
        // Its bloom as the bar it makes, its bar, and the bar built into the instrument so far.
        most_iron = most_iron.max(s[bloom] / 1.25 + s[iron] + 8.0 * s[instrument]);
    }
    let dug = sim
        .land()
        .deposits
        .iter()
        .filter(|d| usize::from(d.body.good) == ore)
        .map(|d| (d.id, d.taken_kg))
        .collect::<Vec<_>>();
    println!("ore held at most {most_ore:.1} kg, iron {most_iron:.2} kg, dug {dug:?}");
    assert!(sim.people().knows_deposit(sa, body), "the body was found");
    let taken: f64 = dug.iter().map(|d| d.1).sum();
    assert!(
        dug.iter().any(|&(id, kg)| id == body && kg > 0.0),
        "its ore was dug: {dug:?}"
    );
    assert!(most_ore > 0.0, "ore was carried home");
    assert!(most_iron > 0.0, "iron was smelted from it");
    // Eight kilograms of ore a kilogram of bloom, and a quarter more bloom than bar: no more iron
    // than was dug for it.
    assert!(most_iron <= taken / 10.0 + 1e-6, "{most_iron} of {taken}");
}

/// Bog ore worked out sends people to look for a body (B18): in a world saved before iron ore lay
/// in bodies, whose people had cut all its bog ore, remember a patch they emptied and had looked
/// over all the ground, a household short only of iron for its instrument goes out over the upland
/// once the world is loaded, finds a body showing twenty minutes to half an hour out, digs it and
/// smelts what it dug. Before, any patch remembered, even an empty one, kept them from looking.
#[test]
fn an_older_world_that_worked_out_its_bog_ore_looks_for_a_body_and_smelts_its_ore() {
    let mut sim = world();
    let [(a, sa, _), (b, _, _)] = pair(&sim);
    let ids = [
        "core:good/copper",
        "core:good/timber",
        "core:good/iron",
        "core:good/iron_bloom",
        "core:good/iron_ore",
        "core:good/charcoal",
        "core:good/telegraph_instrument",
    ];
    let [copper, timber, iron, bloom, ore, charcoal, instrument] = ids.map(|id| good(&sim, id));
    for t in [
        "core:technique/telegraphy",
        "core:technique/writing",
        "core:technique/charcoal_burning",
        "core:technique/bloomery",
        "core:technique/forging",
    ] {
        teach(&mut sim, a, t);
    }
    teach(&mut sim, b, "core:technique/telegraphy");
    for (g, kg) in [
        (copper, 10.0),
        (timber, 4.0),
        (iron, 0.0),
        (ore, 0.0),
        (charcoal, 200.0),
    ] {
        set(&mut sim, a, g, kg);
    }
    // The bog ore is worked out, and its settlement remembers a patch as it left it: empty.
    let r = sim.rules().land.resource("iron_ore").expect("bog ore");
    let emptied = sim.land().stocks[r]
        .iter()
        .position(|&s| s > 0.0)
        .expect("bog ore somewhere");
    sim.land_mut_for_tests().stocks[r].fill(0.0);
    let today = sim.now().day_index();
    let mut patch = civ_agents::person::KnownPatch {
        resource: r as u16,
        patch: emptied as u32,
        rate: 0.0,
        hours: 0.0,
        seen_day: today,
    };
    patch.saw_left(2.0, 0.0, 3.0, today);
    let blocks = {
        let map = sim.map();
        civ_agents::population::looked_block(map, map.water.len() - 1)
    };
    let people = sim.people_mut_for_tests();
    for (_, x) in people.households.iter_mut() {
        if x.settlement == Some(sa) {
            x.known.push(patch);
        }
    }
    for block in 0..=blocks {
        people.ground_looked.mark(sa, block, today as i32);
    }
    people.rebuild_indexes();
    let mut sim = crate::deposits::as_saved_before(&mut sim, (persist::SCHEMA_V232, 0), &|d| {
        usize::from(d.body.good) == ore
    });
    assert!(
        sim.people()
            .household(a)
            .expect("household")
            .known
            .contains(&patch),
        "the emptied patch is still remembered"
    );
    // Its walking field is drawn as it lives its first day here.
    sim.advance_minutes(24 * 60).expect("advances");
    let (max_walk, dig) = {
        let acts = &sim.rules().catalog.activities;
        let dig = acts
            .iter()
            .position(|x| x.id == "core:activity/dig_iron_ore")
            .expect("digging iron ore");
        (f64::from(acts[dig].max_walk_minutes), dig as u16)
    };
    // A body where it would look on one of the coming days.
    let today = sim.now().day_index();
    let at = (today + 1..today + 30)
        .find_map(|day| {
            sim.with_ctx_for_tests(|pop, ctx| {
                pop.prospect_points_for_tests(ctx, a, ore, max_walk, day)
            })
            .filter(|p| (20.0..30.0).contains(&p.walk_min))
            .map(|p| p.at)
        })
        .expect("ground to look over within half an hour of home");
    let body = sim
        .place_deposit(at, "core:good/iron_ore", 40.0, true)
        .expect("placed");
    let (mut looked, mut most_iron) = (false, 0.0f64);
    for _ in 0..60 * 24 {
        sim.advance_minutes(60).expect("advances");
        looked |= sim
            .people()
            .people
            .iter()
            .any(|(_, p)| p.act.def == dig && p.act.target == civ_agents::Target::None);
        let s = &sim.people().household(a).expect("household").stores;
        most_iron = most_iron.max(s[bloom] / 1.25 + s[iron] + 8.0 * s[instrument]);
    }
    let dug: f64 = sim
        .land()
        .deposits
        .iter()
        .filter(|d| usize::from(d.body.good) == ore)
        .map(|d| d.taken_kg)
        .sum();
    println!("looked {looked}, dug {dug:.0} kg, iron {most_iron:.2} kg");
    assert!(looked, "someone went out to look for a body");
    assert!(sim.people().knows_deposit(sa, body), "the body was found");
    assert!(dug > 0.0, "iron ore was dug");
    assert!(most_iron > 0.0, "iron was smelted from it");
}

/// Ground where a body shows at the surface is not broken for a field (M11d, ninth part): a
/// household short only of copper for its instrument, with copper ore showing on open ground a
/// few minutes' walk from home, finds it, digs it and smelts the copper. Before, a neighbour's
/// field was marked out over the outcrop on the fifth day; no pit could go on a field, so the body
/// was known and could never be dug, and the household walked out looking for another every day
/// for 120 days and held no ore.
#[test]
fn a_household_short_of_copper_digs_ore_showing_near_home_where_a_field_would_have_covered_it() {
    let mut sim = world();
    let [(a, sa, home_cell), (b, _, _)] = pair(&sim);
    let [instrument, copper, timber, iron] = [
        "core:good/telegraph_instrument",
        "core:good/copper",
        "core:good/timber",
        "core:good/iron",
    ]
    .map(|id| good(&sim, id));
    for t in [
        "core:technique/telegraphy",
        "core:technique/writing",
        "core:technique/copper_smelting",
    ] {
        teach(&mut sim, a, t);
    }
    teach(&mut sim, b, "core:technique/telegraphy");
    set(&mut sim, a, iron, 8.0);
    set(&mut sim, a, timber, 4.0);
    let at = open_ground_near(&mut sim, a, home_cell);
    let body = sim
        .place_deposit(at, "core:good/copper_ore", 10.0, true)
        .expect("placed");
    let mut made = 0.0f64;
    for _ in 0..60 {
        sim.advance_minutes(24 * 60).expect("advances");
        let s = &sim.people().household(a).expect("household").stores;
        // Its copper, and the copper built into the instrument so far.
        made = made.max(s[copper] + 10.0 * s[instrument]);
    }
    let dug = sim
        .land()
        .deposits
        .iter()
        .find(|d| d.id == body)
        .map_or(0.0, |d| d.taken_kg);
    assert!(
        sim.people().knows_deposit(sa, body),
        "the outcrop was found"
    );
    assert!(dug > 0.0, "its ore was dug: {dug:.1} kg");
    assert!(made >= 1.0, "copper was smelted from it: {made:.2} kg");
}

/// The bog-ore scene (M11d, tenth part): a household of the first settlement that wants an
/// instrument, holds its copper, timber and charcoal and knows the whole way from ore to bar, its
/// bog ore only in one patch of `near_units` about half an hour from the hearth, and a block of
/// bog ground holding `far_units` in each of its patches `far_walk` minutes out. The world, the
/// household and its settlement, the resource, the near patch and the far block's patches, and
/// the walks to the near block and the far one, minutes.
struct BogOre {
    sim: Sim,
    a: PermanentId,
    settlement: PermanentId,
    r: usize,
    rich: usize,
    far: Vec<usize>,
    walks: (f64, f64),
}

fn bog_ore_scene(near_units: f64, far_units: f64, far_walk: std::ops::Range<f64>) -> BogOre {
    let mut sim = world();
    let [(a, sa, _), (b, _, _)] = pair(&sim);
    let [copper, timber, iron, ore, charcoal] = [
        "core:good/copper",
        "core:good/timber",
        "core:good/iron",
        "core:good/iron_ore",
        "core:good/charcoal",
    ]
    .map(|id| good(&sim, id));
    for t in [
        "core:technique/telegraphy",
        "core:technique/writing",
        "core:technique/charcoal_burning",
        "core:technique/bloomery",
        "core:technique/forging",
    ] {
        teach(&mut sim, a, t);
    }
    teach(&mut sim, b, "core:technique/telegraphy");
    for (g, kg) in [
        (copper, 10.0),
        (timber, 4.0),
        (iron, 0.0),
        (ore, 0.0),
        (charcoal, 200.0),
    ] {
        set(&mut sim, a, g, kg);
    }
    // The ground: blocks of three patches a side, as trips work them, by the walk from the hearth
    // to their middle on the ground as it is worn.
    let hearth = sim
        .land()
        .settlements
        .iter()
        .find(|s| s.id == sa)
        .expect("settlement")
        .hearth_m;
    let map = sim.map().clone();
    let (cols, rows, pc) = {
        let p = &sim.land().patches;
        (p.cols, p.rows, p.patch_cells)
    };
    let r = sim
        .rules()
        .land
        .resources
        .iter()
        .position(|x| x.id == "iron_ore")
        .expect("bog ore");
    let walks: Vec<(f64, Vec<usize>)> = sim.with_ctx_for_tests(|_, ctx| {
        let wear = &ctx.land.wear;
        let field = ctx.nav.travel_field(
            &ctx.map.elevation,
            civ_agents::population::cell_of(&map, hearth),
            90.0 * 60.0,
            &|c| wear.factor(c),
        );
        let mut out = Vec::new();
        for by in 0..rows / 3 {
            for bx in 0..cols / 3 {
                let patches: Vec<usize> = (0..9)
                    .map(|k| ((by * 3 + k / 3) * cols + bx * 3 + k % 3) as usize)
                    .collect();
                // Dry ground throughout, so the whole block is land.
                if patches.iter().any(|&p| ctx.land.patches.water[p] > 0.0) {
                    continue;
                }
                let (cx, cy) = ((bx * 3 + 1) * pc + pc / 2, (by * 3 + 1) * pc + pc / 2);
                let cell = (cy * map.width + cx) as usize;
                if let Some(s) = field.seconds_to(cell) {
                    out.push((f64::from(s) / 60.0, patches));
                }
            }
        }
        out
    });
    let near = walks
        .iter()
        .find(|w| (25.0..35.0).contains(&w.0))
        .expect("a block about half an hour out")
        .clone();
    let far = walks
        .iter()
        .find(|w| far_walk.contains(&w.0))
        .expect("a block further out")
        .clone();
    // Bog ore only there: `near_units` in the near block's middle patch, alone, and `far_units` in
    // each of the far block's, on ground of a class of its own that grows nothing else.
    let class = {
        let rules = sim.rules_mut_for_tests().expect("rules of its own");
        let mut bog = rules.land.habitats[1].clone();
        bog.id = "bog".to_owned();
        rules.land.habitats.push(bog);
        let class = rules.land.habitats.len() - 1;
        let civ_land::Growth::Deposit { stock_per_ha } = &mut rules.land.resources[r].growth else {
            panic!("bog ore is a deposit");
        };
        *stock_per_ha = vec![0.0; class];
        stock_per_ha.push(10.0);
        u8::try_from(class).expect("a class")
    };
    let rich = near.1[4];
    let ha = sim.land().patches.area_ha();
    let land = sim.land_mut_for_tests();
    for s in land.stocks[r].iter_mut() {
        *s = 0.0;
    }
    for (p, units) in
        std::iter::once((rich, near_units)).chain(far.1.iter().map(|&p| (p, far_units)))
    {
        land.patches.class[p] = class;
        land.patches.richness[p] = (units / (10.0 * ha)) as f32;
        land.stocks[r][p] = units as f32;
    }
    sim.people_mut_for_tests().rebuild_indexes();
    BogOre {
        sim,
        a,
        settlement: sa,
        r,
        rich,
        far: far.1,
        walks: (near.0, far.0),
    }
}

/// Where bog ore is expected (M11d, thirteenth part): in the bog-ore scene, knowing neither place,
/// a household short of bog ore for its instrument's iron, whose ore lies in one patch of 45 units
/// half an hour from the hearth and, over an hour out, 12 in each patch of a whole block, cuts it
/// from the near patch. A trip works the richest patch of its block at that patch's density
/// (`Land::gather_around`), and what is expected of a block not yet worked is now what that
/// harvest would take there; before, the block's ore was pooled over all its ground, bare patches
/// too, so the near patch was expected to give a third of what it gives and the far block, holding
/// more, looked better: in the M11 demo Thorndale's wanter never went to such a patch.
#[test]
fn a_household_short_of_bog_ore_cuts_it_from_one_rich_patch_half_an_hour_out() {
    let BogOre {
        mut sim,
        r,
        rich,
        far,
        walks,
        settlement,
        ..
    } = bog_ore_scene(45.0, 12.0, 65.0..80.0);
    assert!(
        sim.people()
            .households
            .iter()
            .filter(|(_, x)| x.settlement == Some(settlement))
            .all(|(_, x)| x.known.iter().all(|k| usize::from(k.resource) != r)),
        "nobody knows where bog ore lies"
    );
    let left = |sim: &Sim, p: &[usize]| -> f64 {
        p.iter().map(|&q| f64::from(sim.land().stocks[r][q])).sum()
    };
    for _ in 0..30 {
        sim.advance_minutes(24 * 60).expect("advances");
    }
    let (near_left, far_left) = (left(&sim, &[rich]), left(&sim, &far));
    assert!(
        near_left <= 25.0,
        "the near patch, {:.0} minutes out, was cut: {near_left:.1} of 45 units left ({far_left:.1} \
         of 108 in the far block, {:.0} minutes out)",
        walks.0,
        walks.1
    );
}

/// A stock that only falls is judged by what is left of it (ADR-0043 §1): in the bog-ore scene
/// with no other ore, a household cutting the near patch for its instrument's iron goes back to it
/// only while what is left repays the walk, never for a trip that brings almost nothing, and in the
/// end expects of it about what it now gives; once ore lies elsewhere, it goes there. Its
/// settlement begins knowing the near patch from three hours' work there (written when land of its
/// kind, pooled over the bare ground round it, was not expected to repay the walk; the scene above
/// has it go there unknowing). Before, a place was
/// remembered by the mean of every hour worked there: the household scraped the patch empty and
/// walked back to it for almost nothing, still believing it rich.
#[test]
fn a_household_that_cuts_a_patch_of_bog_ore_down_judges_it_by_what_is_left() {
    let BogOre {
        mut sim,
        a,
        settlement,
        r,
        rich,
        far,
        ..
    } = bog_ore_scene(45.0, 0.0, 45.0..55.0);
    let res = sim.rules().land.resources[r].clone();
    let hours = sim
        .rules()
        .catalog
        .activities
        .iter()
        .find(|x| x.id == "core:activity/gather_bog_ore")
        .map(|x| f64::from(x.max_minutes) / 60.0)
        .expect("cutting bog ore");
    // What three hours there gave, as the settlement heard it at the hearth.
    let rate = sim
        .land()
        .yield_around(&sim.rules().land, r, rich, 3.0, 1.0)
        / 3.0;
    let today = sim.now().day_index();
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.settlement == Some(settlement) {
            x.known.push(civ_agents::person::KnownPatch {
                resource: r as u16,
                patch: rich as u32,
                rate: rate as f32,
                hours: 3.0,
                seen_day: today,
            });
        }
    }
    let stock = |sim: &Sim, p: usize| f64::from(sim.land().stocks[r][p]);
    let seen = |sim: &Sim| {
        sim.people()
            .household(a)
            .expect("household")
            .known
            .iter()
            .find(|k| usize::from(k.resource) == r && k.patch as usize == rich)
            .copied()
    };
    let (mut before, mut last_seen) = (stock(&sim, rich), seen(&sim).map(|k| k.seen_day));
    let (mut trips, mut idle_trips) = (0, Vec::new());
    for day in 0..150 {
        sim.advance_minutes(24 * 60).expect("advances");
        let now = stock(&sim, rich);
        let k = seen(&sim).map(|k| k.seen_day);
        // A day the patch was worked: what was cut from it.
        if k != last_seen {
            trips += 1;
            if before - now < 0.5 {
                idle_trips.push((day, before - now));
            }
        }
        (before, last_seen) = (now, k);
    }
    assert!(
        stock(&sim, rich) < 30.0,
        "the near patch was cut: {:.1} units of 45 left after {trips} days' work",
        stock(&sim, rich)
    );
    assert!(
        idle_trips.is_empty(),
        "trips to the near patch that brought almost nothing (day, units): {idle_trips:?}"
    );
    // What it expects of the patch, as its decisions weigh it, against what a session there gives.
    let day = sim.now().day_index();
    let fresh = rate;
    let land_expects =
        f64::from(sim.land().typical_yields(&sim.rules().land, r, hours, day)[rich]) / hours;
    let gives = sim
        .land()
        .yield_around(&sim.rules().land, r, rich, hours, 1.0)
        / hours;
    let k = seen(&sim).expect("the near patch is known");
    let expects = k.belief(land_expects, day, res.memory_days());
    assert!(
        expects <= gives + 0.1 * fresh,
        "it expects {expects:.2} units an hour of the near patch, which gives {gives:.2} ({:.1} \
         units left; {fresh:.2} when first worked)",
        stock(&sim, rich)
    );
    // Ore over the whole of a block three quarters of an hour out: it goes there.
    let ha = sim.land().patches.area_ha();
    let land = sim.land_mut_for_tests();
    for &p in &far {
        land.patches.richness[p] = (30.0 / (10.0 * ha)) as f32;
        land.stocks[r][p] = 30.0;
    }
    sim.people_mut_for_tests().rebuild_indexes();
    for _ in 0..30 {
        sim.advance_minutes(24 * 60).expect("advances");
    }
    let cut: f64 = far.iter().map(|&p| 30.0 - stock(&sim, p)).sum();
    assert!(cut >= 5.0, "it cut {cut:.1} units of the ore further out");
}

/// The ground any walk crosses is looked over (§8 19, eleventh; ADR-0043 §2's "Not yet": ground
/// looked over on errands): every walk finds the bodies showing beside it, so a settlement whose
/// people go about their days, nobody out looking for a body, has looked over the ground they
/// crossed, and its prospectors will not walk it again for hope of one. Before, only a walk out to
/// look for a body counted.
#[test]
fn the_ground_an_errand_crosses_is_looked_over() {
    let mut sim = world();
    let [(_, sa, _), _] = pair(&sim);
    let dig = sim
        .rules()
        .catalog
        .activities
        .iter()
        .position(|x| x.id == "core:activity/dig_ore")
        .expect("digging ore") as u16;
    let before = sim.people().ground_looked.blocks(sa);
    let mut prospected = false;
    for _ in 0..3 * 144 {
        sim.advance_minutes(10).expect("advances");
        prospected |= sim
            .people()
            .people
            .iter()
            .any(|(_, p)| p.act.def == dig && p.act.target == civ_agents::Target::None);
    }
    assert!(!prospected, "nobody went out to look for a body");
    let after = sim.people().ground_looked.blocks(sa);
    assert!(
        after > before,
        "their days' walks looked over ground: {before} blocks to {after}"
    );
}

/// Prospecting remembers where people have looked (ADR-0043 §2-§3): an office to be short of its
/// instrument's copper, where no copper ore lies anywhere (no body, nothing to pick from the
/// surface), looks over the ground of the kind within its reach, its hope falling as the ground is
/// covered, and so looks for a bounded time; what it looked over is saved and loaded exactly.
/// Before, each day's walk was drawn afresh and worth the same: in these six months the household
/// walked 7,430 person-hours looking (627 in the first month, 1,907 in the fourth).
#[test]
fn an_office_to_be_short_of_copper_where_none_lies_stops_looking_once_its_ground_is_covered() {
    let mut sim = world();
    let [(a, sa, _), (b, _, _)] = pair(&sim);
    let ore = good(&sim, "core:good/copper_ore");
    // No copper ore anywhere: no body, and none to pick from the surface.
    let r = sim
        .rules()
        .land
        .resources
        .iter()
        .position(|x| x.good == ore)
        .expect("surface copper ore");
    {
        let rules = sim.rules_mut_for_tests().expect("rules of its own");
        let civ_land::Growth::Deposit { stock_per_ha } = &mut rules.land.resources[r].growth else {
            panic!("copper ore is a deposit");
        };
        stock_per_ha.iter_mut().for_each(|s| *s = 0.0);
    }
    let land = sim.land_mut_for_tests();
    land.deposits.retain(|d| usize::from(d.body.good) != ore);
    land.stocks[r].iter_mut().for_each(|s| *s = 0.0);
    sim.people_mut_for_tests().rebuild_indexes();
    for t in [
        "core:technique/telegraphy",
        "core:technique/writing",
        "core:technique/copper_smelting",
    ] {
        teach(&mut sim, a, t);
    }
    teach(&mut sim, b, "core:technique/telegraphy");
    for (g, kg) in [("core:good/iron", 8.0), ("core:good/timber", 4.0)] {
        let g = good(&sim, g);
        set(&mut sim, a, g, kg);
    }
    let dig = sim
        .rules()
        .catalog
        .activities
        .iter()
        .position(|x| x.id == "core:activity/dig_ore")
        .expect("digging ore") as u16;
    // Person-hours out looking, by a look every ten minutes, each thirty days.
    let mut months = [0.0f64; 6];
    for hours in months.iter_mut() {
        for _ in 0..30 * 144 {
            sim.advance_minutes(10).expect("advances");
            let members = &sim.people().household(a).expect("household").members;
            let out = sim
                .people()
                .people
                .iter()
                .filter(|(_, p)| {
                    members.contains(&p.id)
                        && p.act.def == dig
                        && p.act.target == civ_agents::Target::None
                })
                .count();
            *hours += out as f64 / 6.0;
        }
    }
    let looked = sim.people().ground_looked.blocks(sa);
    assert!(
        months[0] > 0.0 && looked >= 50,
        "it looked: {months:.0?} person-hours a month over {looked} blocks"
    );
    let all: f64 = months.iter().sum();
    assert!(
        all <= 150.0,
        "it looked for {all:.0} person-hours in six months: {months:.0?}"
    );
    // The ground looked over is saved and loaded exactly.
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved = persist::save(
        &mut sim,
        &saves,
        commons_persist::SaveKind::Manual,
        "looked over",
    )
    .expect("saves");
    let loaded = persist::load(&saved.path, content()).expect("loads");
    assert_eq!(loaded.people().ground_looked, sim.people().ground_looked);
    let (x, y) = (
        persist::encode_sections(&sim),
        persist::encode_sections(&loaded),
    );
    for (p, q) in x.iter().zip(&y) {
        assert!(p.bytes == q.bytes, "section `{}` differs", p.tag);
    }
}

/// Coverage (backlog E; M11c): an office's operator sends one message every sixty over its
/// messages an hour minutes, after the last in its queue, within the hours it is kept (08:00 to
/// 20:00): two telegrams handed in at nine in the morning go ten and twenty minutes on; one
/// handed in at a minute to eight in the evening goes at ten past eight the next morning; and one
/// whose office is no more is not sent.
#[test]
fn an_operator_sends_one_message_a_slot_within_the_office_hours() {
    use civ_agents::reports::{Telegram, TelegramStage};
    let mut sim = world();
    let [(a, sa, _), (b, sb, _)] = pair(&sim);
    office(&mut sim, a);
    office(&mut sim, b);
    let rate = sim.rules().catalog.goods[good(&sim, "core:good/telegraph_instrument")]
        .telegraph
        .expect("an instrument")
        .messages_h;
    let gap = (60.0 / rate).ceil() as i64;
    assert_eq!(gap, 10);
    let senders: Vec<PermanentId> = sim
        .people()
        .households
        .iter()
        .map(|(_, h)| h)
        .filter(|h| h.settlement == Some(sa) && h.id != a && !h.members.is_empty())
        .map(|h| h.id)
        .take(3)
        .collect();
    assert_eq!(senders.len(), 3, "three households to send");
    let at = |sim: &mut Sim, minute: i64| {
        let rest = 1440 - sim.now().minutes().rem_euclid(1440) + minute;
        sim.advance_minutes(rest).expect("lives");
    };
    let hand = |sim: &mut Sim, h: PermanentId| {
        let now = sim.now().minutes();
        sim.people_mut_for_tests().reports.telegrams.insert(
            h,
            Telegram {
                near: a,
                far: b,
                market: sb,
                handed: now,
                due: now,
                stage: TelegramStage::Handed,
                answer: Vec::new(),
                claims: Vec::new(),
                teller: None,
            },
        );
    };
    let due = |sim: &Sim, h: PermanentId| sim.people().reports.telegrams[&h].due;
    // Two at nine in the morning: ten and twenty minutes on, one after the other.
    at(&mut sim, 9 * 60);
    let nine = sim.now().minutes();
    hand(&mut sim, senders[0]);
    hand(&mut sim, senders[1]);
    sim.with_ctx_for_tests(|pop, ctx| pop.telegrams_handed_for_tests(ctx));
    let mut dues = vec![due(&sim, senders[0]), due(&sim, senders[1])];
    dues.sort_unstable();
    assert_eq!(dues, vec![nine + gap, nine + 2 * gap]);
    for &h in &senders[..2] {
        assert_eq!(
            sim.people().reports.telegrams[&h].stage,
            TelegramStage::Asked
        );
    }
    sim.people_mut_for_tests().reports.telegrams.clear();
    // One at a minute to eight in the evening: the office is shut by its slot, so it goes at ten
    // past eight the next morning.
    at(&mut sim, 20 * 60 - 1);
    let evening = sim.now().minutes();
    hand(&mut sim, senders[2]);
    sim.with_ctx_for_tests(|pop, ctx| pop.telegrams_handed_for_tests(ctx));
    let next_morning = evening - evening.rem_euclid(1440) + 1440 + 8 * 60 + gap;
    assert_eq!(due(&sim, senders[2]), next_morning);
    sim.people_mut_for_tests().reports.telegrams.clear();
    // Its instrument gone, the office is no more: the telegram is not sent.
    let instrument = good(&sim, "core:good/telegraph_instrument");
    set(&mut sim, a, instrument, 0.0);
    hand(&mut sim, senders[0]);
    sim.with_ctx_for_tests(|pop, ctx| pop.telegrams_handed_for_tests(ctx));
    assert!(!sim.people().reports.telegrams.contains_key(&senders[0]));
}
