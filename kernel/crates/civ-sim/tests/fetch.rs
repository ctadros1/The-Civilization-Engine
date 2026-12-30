//! Buying from a neighbour by report (M5b slice AP, ADR-0019 §1–§4): a household knows another
//! settlement's offers only by price reports its members saw or were told, goes to a seller's
//! door by one, buys at the terms the seller posts there now, and the trade is tallied in the
//! seller's market with the buyer's settlement. And fetching to resell (M5b slice AQ, ADR-0019
//! §6): an errand planned at a household's review, run as making to sell is weighed, and the
//! goods offered at home.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::ledger::Trade;
use civ_agents::reports::{Missed, PriceReport, ReportHow};
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_schema::{flatbuffers, wire};
use civ_sim::{NewWorld, Sim, persist};

const DAY: i64 = 24 * 60;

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

/// Settlements of `band` people each, one per entry of `neighbours` beside the first, that know
/// where each other camped; with a fixed identity, so the world lives the same life every run.
fn world(seed: u64, band: u32, neighbours: &[u32]) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Neighbours".to_owned(),
            seed,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 768,
            band_size: band,
            neighbours: neighbours.to_vec(),
            neighbours_known: true,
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

/// Sets a household's stores of the goods given by content id.
fn set(sim: &mut Sim, household: PermanentId, kg: &[(&str, f64)]) {
    let goods: Vec<usize> = kg.iter().map(|&(id, _)| good(sim, id)).collect();
    let h = sim
        .people_mut_for_tests()
        .households
        .iter_mut()
        .map(|(_, h)| h)
        .find(|h| h.id == household)
        .expect("household");
    for (&g, &(_, v)) in goods.iter().zip(kg) {
        h.stores[g] = v;
    }
}

/// The households of settlement `s`, largest first.
fn households_of(sim: &Sim, s: PermanentId) -> Vec<PermanentId> {
    let mut found: Vec<_> = sim
        .people()
        .households
        .iter()
        .filter(|(_, x)| x.settlement == Some(s) && !x.members.is_empty())
        .map(|(_, x)| (std::cmp::Reverse(x.members.len()), x.id))
        .collect();
    found.sort();
    found.into_iter().map(|x| x.1).collect()
}

/// Where person `p` lives.
fn home_of(sim: &Sim, p: PermanentId) -> Option<PermanentId> {
    let pop = sim.people();
    pop.person(p)
        .and_then(|q| pop.household(q.household))
        .and_then(|h| h.settlement)
}

/// Two settlements; a household of the second offers sickles, which nobody of the first knows how
/// to make or holds, and the largest household of the first has grain and provisions to pay
/// with.
struct Scene {
    sim: Sim,
    a: PermanentId,
    b: PermanentId,
    seller: PermanentId,
    buyer: PermanentId,
    sickle: usize,
    /// The content's weight of an hour's walk.
    walk_hour: f64,
}

fn scene() -> Scene {
    // World 10: its two camps are on one bank of the trunk river, which nobody can wade, about an
    // hour's walk apart.
    scene_in(10)
}

/// [`scene`] in world `seed`.
fn scene_in(seed: u64) -> Scene {
    scene_among(seed, &[30])
}

/// [`scene`] in world `seed`, with a camp of each of `neighbours` beside the first.
fn scene_among(seed: u64, neighbours: &[u32]) -> Scene {
    let mut sim = world(seed, 30, neighbours);
    // Nobody borrows (M7d slice CA): a household fed by a loan would make and offer goods again.
    sim.rules_mut_for_tests()
        .expect("rules of its own")
        .people
        .credit
        .least_days = 1e9;
    sim.advance_minutes(DAY).expect("advances");
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let sickle = good(&sim, "core:good/sickle");
    let seller = households_of(&sim, b)[0];
    set(
        &mut sim,
        seller,
        &[("core:good/sickle", 14.0), ("core:good/grain", 0.0)],
    );
    // Its food only what it keeps to see it to its harvest, none to spare: it wants grain, but is
    // not short of food. (Until 2026-12-05 no household was ever short of food; once one could be,
    // a seller holding 40 kg traded its spare sickles away at home for food before it offered
    // them: §9, "A hungry buyer is short of the food it keeps".)
    let (_, food_keep) = sim.with_ctx_for_tests(|pop, ctx| pop.food_short_for_tests(ctx, seller));
    let provisions = &sim.rules().catalog.goods[good(&sim, "core:good/provisions")];
    let kg = food_keep / provisions.kcal_per_kg;
    set(&mut sim, seller, &[("core:good/provisions", kg)]);
    let offers = |sim: &Sim| {
        sim.people()
            .household(seller)
            .is_some_and(|h| h.offers.iter().any(|o| usize::from(o.good) == sickle))
    };
    for _ in 0..8 {
        if offers(&sim) {
            break;
        }
        sim.advance_minutes(DAY).expect("advances");
    }
    assert!(offers(&sim), "the seller offers its spare sickles");
    for h in households_of(&sim, a) {
        set(
            &mut sim,
            h,
            &[
                ("core:good/sickle", 0.0),
                ("core:good/toolstone", 0.0),
                ("core:good/timber", 0.0),
            ],
        );
    }
    let buyer = households_of(&sim, a)[0];
    // Fed, and with firewood for weeks: what it would buy at the seller's door for its own need is
    // only what the scene is about (fuel is bought elsewhere too since §8 19, eighth).
    set(
        &mut sim,
        buyer,
        &[
            ("core:good/grain", 3000.0),
            ("core:good/provisions", 60.0),
            ("core:good/firewood", 400.0),
        ],
    );
    let knapping = sim
        .rules()
        .catalog
        .technique_index("core:technique/knapping")
        .expect("knapping");
    let in_a: Vec<PermanentId> = sim
        .people()
        .households
        .iter()
        .filter(|(_, h)| h.settlement == Some(a))
        .flat_map(|(_, h)| h.members.clone())
        .collect();
    for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
        if in_a.contains(&p.id) {
            p.knows.retain(|k| usize::from(k.technique) != knapping);
        }
    }
    // The hearths are an hour and three quarters' walk apart. At the content's two points an
    // hour, a tool the household lacks (four points) is worth an hour's walk each way and no
    // more, so here the walk is weighed at one point an hour: the purchase is the matter.
    let rules = sim.rules_mut_for_tests().expect("rules of its own");
    let walk_hour = rules.people.decision.w_walk_hour;
    rules.people.decision.w_walk_hour = 1.0;
    Scene {
        sim,
        a,
        b,
        seller,
        buyer,
        sickle,
        walk_hour,
    }
}

/// Reports `household` holds of `seller`'s offers of good `g`, told today by one of its people.
fn plant_reports(sim: &mut Sim, household: PermanentId, seller: PermanentId, g: usize) {
    let day = sim.now().day_index();
    let pop = sim.people_mut_for_tests();
    let s = pop.household(seller).expect("seller").clone();
    let offers: Vec<_> = s
        .offers
        .iter()
        .filter(|o| usize::from(o.good) == g)
        .copied()
        .collect();
    assert!(!offers.is_empty(), "offered");
    for o in offers {
        pop.reports.note(
            household,
            PriceReport {
                market: s.settlement.expect("settled"),
                seller,
                firm: false,
                good: o.good,
                payment: o.payment,
                price: o.price,
                ask_h: o.ask_h,
                units: o.units,
                day,
                how: ReportHow::Told,
                from: Some(s.members[0]),
            },
        );
    }
}

/// One load of a payment goes to another settlement (plan §9, "A payment is carried, not
/// refused"): a sickle there for a load and a half of grain is not fetched, nor bought at the door
/// by one who has come, whatever they walked; for nine tenths of a load it is both.
#[test]
fn no_more_than_one_load_of_a_payment_goes_to_another_settlement() {
    for (part, fetched) in [(1.5, false), (0.9, true)] {
        let Scene {
            mut sim,
            seller,
            buyer,
            sickle,
            ..
        } = scene();
        let grain = good(&sim, "core:good/grain");
        let carry = sim.rules().people.household.carry_kg;
        for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
            if x.id == seller {
                x.offers.retain(|o| usize::from(o.good) == sickle);
                x.offers.truncate(1);
                x.offers[0].payment = u16::try_from(grain).expect("a good");
                x.offers[0].price = (part * carry) as f32;
                x.offers[0].units = 2.0;
            }
        }
        plant_reports(&mut sim, buyer, seller, sickle);
        let trip = sim.with_ctx_for_tests(|pop, ctx| pop.best_fetch_for_tests(ctx, buyer));
        let at = trip.map(|t| (t.0, t.1));
        assert_eq!(at, fetched.then_some((sickle, seller)), "{part} of a load");
        // At the door, with two walks there among their steps.
        let homes = [seller, buyer].map(|h| sim.people().household(h).expect("them").home);
        let [there, back] = homes.map(|to| civ_agents::person::Step::Walk { to });
        let who = sim.people().household(buyer).expect("them").members[0];
        for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
            if p.id == who {
                let work = civ_agents::person::Step::Work { minutes: 30 };
                p.act.steps = vec![there, back, there, work, back];
            }
        }
        sim.with_ctx_for_tests(|pop, ctx| pop.settle_for_tests(ctx, buyer, seller, who));
        let has = sim.people().household(buyer).expect("them").stores[sickle];
        assert_eq!(has > 0.0, fetched, "{has} sickles for {part} of a load");
    }
}

/// Trades settled in `market` by buyers of `from`.
fn bought_by(sim: &Sim, market: PermanentId, from: PermanentId) -> Vec<Trade> {
    sim.people()
        .market(market)
        .map(|m| {
            m.recent
                .iter()
                .filter(|t| t.from == Some(from))
                .copied()
                .collect()
        })
        .unwrap_or_default()
}

/// Purchases and trips that bought nothing, by why, of people of `from` at `to`, all years.
fn contact(sim: &Sim, from: PermanentId, to: PermanentId) -> (u32, [u32; Missed::COUNT]) {
    sim.people()
        .contacts
        .years
        .iter()
        .filter(|((_, f, t), _)| *f == from && *t == to)
        .fold((0, [0; Missed::COUNT]), |(b, mut m), (_, c)| {
            for (x, n) in m.iter_mut().zip(c.missed) {
                *x += n;
            }
            (b + c.bought, m)
        })
}

/// What `household` holds of `seller`'s offers of good `g`.
fn held_of(sim: &Sim, household: PermanentId, seller: PermanentId, g: usize) -> Vec<PriceReport> {
    sim.people()
        .reports
        .of(household)
        .iter()
        .filter(|r| r.seller == seller && usize::from(r.good) == g)
        .copied()
        .collect()
}

/// Advances to a minute past the next midnight, when households have reviewed their offers.
fn past_midnight(sim: &mut Sim) {
    let into = sim.now().minutes().rem_euclid(DAY);
    sim.advance_minutes(DAY - into + 1).expect("advances");
}

fn saves_and_goes_on_alike(sim: &mut Sim, minutes: i64) {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved =
        persist::save(sim, &saves, commons_persist::SaveKind::Manual, "fetch").expect("saves");
    let mut loaded = persist::load(&saved.path, content()).expect("loads");
    // Rules are never saved: a loaded world goes by the content's. What a scene set for its own
    // ends (the walk weighed lightly, say, or a cart's puller weakened) is set again on the world
    // loaded.
    let rules = loaded.rules_mut_for_tests().expect("rules of its own");
    rules.people = sim.rules().people.clone();
    rules.catalog = sim.rules().catalog.clone();
    let same = |a: &Sim, b: &Sim| {
        let (a, b) = (persist::encode_sections(a), persist::encode_sections(b));
        assert_eq!(a.len(), b.len());
        for (x, y) in a.iter().zip(&b) {
            assert!(x.bytes == y.bytes, "section `{}` differs", x.tag);
        }
    };
    same(sim, &loaded);
    sim.advance_minutes(minutes).expect("advances");
    loaded.advance_minutes(minutes).expect("advances");
    same(sim, &loaded);
    sim.advance_minutes(minutes).expect("advances");
    loaded.advance_minutes(minutes).expect("advances");
    same(sim, &loaded);
}

/// Fuel fetched from another settlement (§8 19, eighth; the 2026-11-19 fuel-at-market entry's "Not
/// yet"): a household with no firewood, whose grain waits on a fire and whose neighbours offer
/// none, told that a household of the other settlement offers firewood, weighs going for it as
/// any good fetched from elsewhere is weighed, the walk there and back with it, and finds it its
/// best purchase there; at the seller's door it buys a carried load. Before, fuel was bought only
/// from neighbours, and no purchase elsewhere was weighed. (Whether someone goes is the day's
/// choice: able to gather wood nearby, this household's people mostly do.)
#[test]
fn a_household_with_no_firewood_weighs_fetching_it_from_another_settlement_by_report() {
    let Scene {
        mut sim,
        a,
        seller,
        buyer,
        ..
    } = scene();
    let wood = good(&sim, "core:good/firewood");
    let foods: Vec<String> = sim
        .rules()
        .catalog
        .goods
        .iter()
        .filter(|g| g.purpose == civ_agents::params::GoodUse::Food && g.id != "core:good/grain")
        .map(|g| g.id.clone())
        .collect();
    // Nobody at home has firewood to offer; the buyer has none, and nothing to eat but grain.
    let cold = |sim: &mut Sim| {
        for h in households_of(sim, a) {
            set(sim, h, &[("core:good/firewood", 0.0)]);
            if let Some(x) = sim
                .people_mut_for_tests()
                .households
                .iter_mut()
                .map(|(_, x)| x)
                .find(|x| x.id == h)
            {
                x.offers.retain(|o| usize::from(o.good) != wood);
            }
        }
        let empty: Vec<(&str, f64)> = foods.iter().map(|f| (f.as_str(), 0.0)).collect();
        set(sim, buyer, &empty);
    };
    cold(&mut sim);
    // The seller has firewood to spare and offers it, holding the tools it keeps: its terms are
    // asked in what it wants, and a seller short of a tool asks that tool, which a buyer from
    // elsewhere seldom holds to spare. The scene is about the fetch, not the seller's tools (§8
    // 21, seventh: a world moved by fuel weighed with hunger left this seller 0.2 of a hoe short,
    // and it asked hoes for its wood instead of grain). It holds a quarter of a tool beyond what
    // it keeps, less than it would offer: stocked to the keep alone, the wear of the day before its
    // next review of its offers left it a hair short of a hoe (2026-12-01: once carrying counted
    // in the work a field still needs, it had gathered no firewood of its own to spare by its
    // review of the first week, so its wood was first offered at the next, which asked hoes).
    let stocked = |sim: &mut Sim| {
        set(sim, seller, &[("core:good/firewood", 600.0)]);
        let keep = sim.with_ctx_for_tests(|pop, ctx| pop.keep_for_tests(ctx, seller));
        let tools: Vec<usize> = sim
            .rules()
            .catalog
            .goods
            .iter()
            .enumerate()
            .filter(|(_, d)| d.tool.is_some())
            .map(|(g, _)| g)
            .collect();
        if let Some(x) = sim
            .people_mut_for_tests()
            .households
            .iter_mut()
            .map(|(_, x)| x)
            .find(|x| x.id == seller)
        {
            for g in tools {
                x.stores[g] = x.stores[g].max(keep.get(g).copied().unwrap_or(0.0) + 0.25);
            }
        }
    };
    stocked(&mut sim);
    for _ in 0..8 {
        if sim
            .people()
            .household(seller)
            .is_some_and(|h| h.offers.iter().any(|o| usize::from(o.good) == wood))
        {
            break;
        }
        sim.advance_minutes(DAY).expect("advances");
        cold(&mut sim);
        stocked(&mut sim);
    }
    // What the seller offers is its firewood alone: the scene is about fuel.
    let only_firewood = |sim: &mut Sim| {
        if let Some(x) = sim
            .people_mut_for_tests()
            .households
            .iter_mut()
            .map(|(_, x)| x)
            .find(|x| x.id == seller)
        {
            x.offers.retain(|o| usize::from(o.good) == wood);
        }
    };
    only_firewood(&mut sim);
    plant_reports(&mut sim, buyer, seller, wood);
    // Its best purchase elsewhere is the firewood, the walk there and back weighed with it.
    let fetch = sim.with_ctx_for_tests(|pop, ctx| pop.best_fetch_for_tests(ctx, buyer));
    let (g, from, walk_min) = fetch.expect("a purchase elsewhere worth the walk");
    assert_eq!((g, from), (wood, seller), "{fetch:?}");
    assert!(
        walk_min > 30.0,
        "the other settlement is a walk away: {walk_min}"
    );
    // At the seller's door it buys firewood, as much as one person carries.
    let at_door =
        sim.with_ctx_for_tests(|pop, ctx| pop.neighbours_deal_for_tests(ctx, buyer, Some(seller)));
    let carry = sim.rules().people.household.carry_kg;
    assert!(
        at_door.is_some_and(|(g, units, _)| g == wood && units >= 1.0 && units <= carry + 1e-9),
        "{at_door:?}"
    );
}

#[test]
fn a_household_buys_from_a_neighbour_by_report_and_the_trade_is_tallied_where_it_settles() {
    let Scene {
        mut sim,
        a,
        b,
        seller,
        buyer,
        sickle,
        walk_hour,
    } = scene();
    // Nobody of the first settlement has heard what the second's people offer: nobody goes.
    assert!(sim.people().reports.of(buyer).is_empty());
    sim.advance_minutes(2 * DAY).expect("advances");
    assert!(
        bought_by(&sim, b, a).is_empty(),
        "nobody buys from a seller they hold no report of"
    );
    assert_eq!(
        sim.people().household(buyer).expect("buyer").stores[sickle],
        0.0
    );

    // Told of the seller's terms, someone of the buyer's household walks to its door and buys.
    plant_reports(&mut sim, buyer, seller, sickle);
    // One of the household goes at a time: what another is on the way to buy is not home yet.
    let fetch = sim
        .rules()
        .catalog
        .activities
        .iter()
        .position(|x| x.id == "core:activity/fetch")
        .expect("fetch") as u16;
    let (mut trade, mut went) = (None, 0);
    for _ in 0..10 * 48 {
        sim.advance_minutes(30).expect("advances");
        let pop = sim.people();
        let going = pop
            .household(buyer)
            .expect("buyer")
            .members
            .iter()
            .filter(|&&m| pop.person(m).is_some_and(|p| p.act.def == fetch))
            .count();
        assert!(going <= 1, "{going} of the household on the way at once");
        went = went.max(going);
        trade = bought_by(&sim, b, a).into_iter().find(|t| t.buyer == buyer);
        if trade.is_some() {
            break;
        }
    }
    assert_eq!(went, 1, "someone was seen on the way");
    let trade = trade.expect("the buyer fetched a sickle from the seller's door");
    // The seller's market shows who is on the road to buy there today (wire 1.55): the buyer, on
    // the way home.
    let on_the_way = {
        let payload = civ_sim::frames::markets::markets_response(&sim);
        let response = flatbuffers::root::<wire::Response>(&payload).expect("a response");
        response
            .body_as_markets()
            .expect("markets")
            .markets()
            .expect("a list")
            .iter()
            .find(|m| m.settlement() == b.get())
            .expect("the seller's market")
            .on_the_way()
            .unwrap_or_default()
            .to_owned()
    };
    let from = sim
        .land()
        .settlements
        .iter()
        .find(|x| x.id == a)
        .expect("the buyer's settlement")
        .name
        .clone();
    assert_eq!(
        on_the_way,
        format!("On the road to buy here today: 1 person of {from}")
    );
    assert_eq!((trade.seller, usize::from(trade.good)), (seller, sickle));
    assert!(trade.units >= 1.0 - 1e-6 && trade.paid > 0.0);
    let pop = sim.people();
    assert!(pop.household(buyer).expect("buyer").stores[sickle] > 0.0);
    // Tallied in the seller's market, with the buyer's settlement; never in the buyer's own.
    assert!(
        pop.market(a)
            .is_none_or(|m| m.recent.iter().all(|t| t.seller != seller)),
        "the first settlement's market saw none of it"
    );
    let (purchases, missed) = contact(&sim, a, b);
    assert!(purchases >= 1, "the purchase is counted between the two");
    assert_eq!(missed, [0; Missed::COUNT]);
    let (here, there) = (
        civ_sim::frames::people::contacts_words(&sim, a),
        civ_sim::frames::people::contacts_words(&sim, b),
    );
    assert!(here.contains(" at "), "{here}");
    assert!(here.contains("purchase"), "{here}");
    assert!(there.contains("here by people of"), "{there}");
    // The observer: the household's reports in the inspector, and the purchase in the seller's
    // market, named with the buyer's settlement (wire 1.54).
    let name = |s: PermanentId| {
        sim.land()
            .settlements
            .iter()
            .find(|x| x.id == s)
            .expect("a settlement")
            .name
            .clone()
    };
    let member = sim.people().household(buyer).expect("buyer").members[0];
    let payload = civ_sim::frames::people::person_response(&sim, member.get(), 0).expect("alive");
    let response = flatbuffers::root::<wire::Response>(&payload).expect("a response");
    let info = response.body_as_person_info().expect("a person");
    let lines: Vec<&str> = info.reports().expect("reports").iter().collect();
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with(&format!("At {}, ", name(b))) && l.contains("; seen ")),
        "{lines:?}"
    );
    let payload = civ_sim::frames::markets::markets_response(&sim);
    let response = flatbuffers::root::<wire::Response>(&payload).expect("a response");
    let markets = response.body_as_markets().expect("markets");
    let there = markets
        .markets()
        .expect("a list")
        .iter()
        .find(|m| m.settlement() == b.get())
        .expect("the seller's market");
    let outsiders = there.outsiders().unwrap_or_default();
    assert!(
        outsiders.contains(&format!("by people of {}", name(a))),
        "{outsiders}"
    );
    let shown = there
        .recent()
        .expect("trades")
        .iter()
        .find(|t| t.buyer() == buyer.get())
        .expect("the purchase is listed");
    assert_eq!(shown.from(), a.get());
    let text = shown.text().unwrap_or_default();
    assert!(text.contains(&format!(" of {} for ", name(a))), "{text}");
    // What the buyer saw at the door is what it now holds of the seller's terms.
    let seen = trade.at.day_index();
    let held = held_of(&sim, buyer, seller, sickle);
    assert!(!held.is_empty());
    assert!(
        held.iter()
            .all(|r| r.how == ReportHow::Seen && r.day == seen && r.from.is_none()),
        "{held:?}"
    );
    assert!(pop.problems(u64::MAX, usize::MAX).is_empty());

    // With the walk weighed as the content has it, nobody walks so far for a sickle again. Word
    // goes round the first settlement's hearths as old as it is: a report only the buyer's
    // household holds, of the seller's grain as seen twenty days ago, reaches others with that
    // day (ADR-0019 §1).
    sim.rules_mut_for_tests()
        .expect("rules of its own")
        .people
        .decision
        .w_walk_hour = walk_hour;
    let grain = good(&sim, "core:good/grain") as u16;
    let long_ago = sim.now().day_index() - 20;
    let rumour = PriceReport {
        good: grain,
        payment: sickle as u16,
        units: 0.0,
        day: long_ago,
        how: ReportHow::Seen,
        from: None,
        ..held[0]
    };
    sim.people_mut_for_tests().reports.note(buyer, rumour);
    sim.advance_minutes(6 * DAY).expect("advances");
    let pop = sim.people();
    let others: Vec<(PermanentId, PriceReport)> = pop
        .reports
        .held
        .iter()
        .filter(|(h, _)| **h != buyer)
        .flat_map(|(&h, list)| list.iter().map(move |r| (h, *r)))
        .collect();
    let told_from_a = |r: &PriceReport| {
        r.how == ReportHow::Told && r.from.and_then(|p| home_of(&sim, p)) == Some(a)
    };
    assert!(
        others
            .iter()
            .any(|(_, r)| r.good == trade.good && told_from_a(r)),
        "word of the seller's sickles went round the first settlement: {others:?}"
    );
    let passed: Vec<_> = others
        .iter()
        .filter(|(_, r)| r.key() == rumour.key())
        .collect();
    assert!(!passed.is_empty(), "the old report was passed on");
    for (h, _) in &others {
        assert_eq!(pop.household(*h).and_then(|x| x.settlement), Some(a));
    }
    // Believed the less the older it is: half as much a half-life on.
    let (today, half_life) = (
        sim.now().day_index(),
        sim.rules().people.reports.half_life_days,
    );
    for (_, r) in passed {
        assert!(told_from_a(r));
        assert_eq!(r.day, long_ago, "passed on as old as it was");
        let w = 0.5f64.powf((today - long_ago) as f64 / half_life);
        assert!((r.weight(today, half_life) - w).abs() < 1e-12 && w < 0.6);
    }

    // A report older than the content keeps one is let go at midnight; a newer one stays.
    let max_age = sim.rules().people.reports.max_age_days;
    let old = PriceReport {
        good: grain,
        day: sim.now().day_index() - max_age - 1,
        ..held[0]
    };
    sim.people_mut_for_tests().reports.note(buyer, old);
    past_midnight(&mut sim);
    let pop = sim.people();
    assert!(pop.reports.of(buyer).iter().all(|r| r.key() != old.key()));
    assert!(
        pop.reports
            .of(buyer)
            .iter()
            .any(|r| r.key() == rumour.key())
    );
    assert!(!held_of(&sim, buyer, seller, sickle).is_empty());

    // The reports, the trade's settlement and the counts are saved and go on alike.
    saves_and_goes_on_alike(&mut sim, DAY / 2);
}

#[test]
fn a_trip_by_a_report_gone_stale_buys_nothing_and_is_counted_with_why() {
    let Scene {
        mut sim,
        a,
        b,
        seller,
        buyer,
        sickle,
        ..
    } = scene();
    past_midnight(&mut sim);
    plant_reports(&mut sim, buyer, seller, sickle);
    let as_they_were = held_of(&sim, buyer, seller, sickle);
    assert!(as_they_were.len() >= 2);
    // The seller now asks more for a sickle, and for whatever else it offers, than the buyer
    // holds of anything.
    let dear = |sim: &mut Sim| {
        let pop = sim.people_mut_for_tests();
        let (_, h) = pop
            .households
            .iter_mut()
            .find(|(_, h)| h.id == seller)
            .expect("seller");
        for o in h.offers.iter_mut() {
            o.price = 1e6;
        }
    };
    for _ in 0..10 {
        dear(&mut sim);
        sim.advance_minutes(DAY).expect("advances");
        if contact(&sim, a, b).1[Missed::Payment as usize] > 0 {
            break;
        }
    }
    let mine = |sim: &Sim| {
        bought_by(sim, b, a)
            .iter()
            .filter(|t| t.buyer == buyer)
            .count()
    };
    assert_eq!(mine(&sim), 0, "nothing was bought");
    assert_eq!(
        contact(&sim, a, b).1,
        [0, 0, 1, 0],
        "a trip that found the seller taking nothing they could spare"
    );
    // The buyer holds what it saw, and no longer the terms it went by.
    let held = held_of(&sim, buyer, seller, sickle);
    assert!(!held.is_empty());
    assert!(
        held.iter()
            .all(|r| r.how == ReportHow::Seen && r.price >= 1e6),
        "{held:?}"
    );

    // Told again of the terms it went by, each day until it goes (word that the seller has none
    // left may reach it first from others who went), it walks to a seller who has sold out.
    past_midnight(&mut sim);
    let sold_out = |sim: &mut Sim| {
        let pop = sim.people_mut_for_tests();
        let (_, h) = pop
            .households
            .iter_mut()
            .find(|(_, h)| h.id == seller)
            .expect("seller");
        h.offers.retain(|o| usize::from(o.good) != sickle);
        h.stores[sickle] = 0.0;
    };
    for _ in 0..10 {
        let day = sim.now().day_index();
        for r in &as_they_were {
            sim.people_mut_for_tests().reports.note(
                buyer,
                PriceReport {
                    day,
                    how: ReportHow::Told,
                    ..*r
                },
            );
        }
        sold_out(&mut sim);
        sim.advance_minutes(DAY).expect("advances");
        if contact(&sim, a, b).1[Missed::SoldOut as usize] > 0 {
            break;
        }
    }
    assert!(contact(&sim, a, b).1[Missed::SoldOut as usize] >= 1);
    assert_eq!(mine(&sim), 0, "nothing was bought");
    let words = civ_sim::frames::people::contacts_words(&sim, a);
    assert!(
        words.contains("that bought nothing") && words.contains("the seller had sold out"),
        "{words}"
    );
    let lines = civ_sim::frames::markets::reports_words(&sim, buyer);
    assert!(
        lines
            .iter()
            .any(|l| l.contains(": none left of the sickle it offered; ")),
        "{lines:?}"
    );
    let held = held_of(&sim, buyer, seller, sickle);
    assert!(
        !held.is_empty() && held.iter().all(|r| r.units == 0.0),
        "it knows the seller has none left, seen or told, whatever it hears of before: {held:?}"
    );
    assert_eq!(
        sim.people().household(buyer).expect("buyer").stores[sickle],
        0.0
    );
    assert!(sim.people().problems(u64::MAX, usize::MAX).is_empty());
}

#[test]
fn a_trip_to_a_seller_who_holds_less_than_its_terms_say_is_counted_and_not_made_again() {
    // ADR-0019 §2: the seller's terms still offer sickles, but it holds almost none (they wore,
    // or went, since its review). The buyer walks there, buys nothing, says why, and holds what
    // it saw: none to be had there.
    let Scene {
        mut sim,
        a,
        b,
        seller,
        buyer,
        sickle,
        ..
    } = scene();
    // Only the buyer's household has heard of the seller.
    sim.rules_mut_for_tests()
        .expect("rules of its own")
        .people
        .reports
        .share_told = 0.0;
    plant_reports(&mut sim, buyer, seller, sickle);
    set(&mut sim, seller, &[("core:good/sickle", 0.2)]);
    let mut missed = [0; Missed::COUNT];
    for _ in 0..10 * 48 {
        sim.advance_minutes(30).expect("advances");
        missed = contact(&sim, a, b).1;
        if missed.iter().any(|&n| n > 0) {
            break;
        }
        // The seller's review would post its terms afresh: it is kept from holding any again.
        set(&mut sim, seller, &[("core:good/sickle", 0.2)]);
    }
    assert_eq!(
        missed,
        [1, 0, 0, 0],
        "a trip for nothing, the seller had none to sell"
    );
    assert!(bought_by(&sim, b, a).is_empty());
    let held = held_of(&sim, buyer, seller, sickle);
    assert!(
        !held.is_empty()
            && held
                .iter()
                .all(|r| r.units == 0.0 && r.how == ReportHow::Seen),
        "{held:?}"
    );
    // Nobody of the household goes back for what is not there.
    sim.advance_minutes(3 * DAY).expect("advances");
    assert_eq!(contact(&sim, a, b).1, [1, 0, 0, 0]);
}

#[test]
fn a_visitor_hears_what_those_they_keep_company_with_offer() {
    // A woman of the first settlement is made the mother of an adult of the second, as if they
    // had married away: they visit, and at the hearth each hears what the other's household
    // offers (ADR-0019 §1).
    let mut sim = world(10, 30, &[30]);
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let adult = |sim: &Sim, s: PermanentId, female: bool| {
        let pop = sim.people();
        let mut found: Vec<_> = pop
            .people
            .iter()
            .filter(|(_, p)| {
                p.age_years(sim.now()) >= 16.0
                    && (p.sex == civ_agents::Sex::Female) == female
                    && home_of(sim, p.id) == Some(s)
            })
            .map(|(_, p)| p.id)
            .collect();
        found.sort();
        found[0]
    };
    let (mother, son) = (adult(&sim, a, true), adult(&sim, b, false));
    sim.people_mut_for_tests()
        .records
        .get_mut(&son)
        .expect("on record")
        .mother = Some(mother);
    let mut heard = Vec::new();
    for _ in 0..12 {
        sim.advance_minutes(5 * DAY).expect("advances");
        let pop = sim.people();
        heard = pop
            .reports
            .held
            .iter()
            .flat_map(|(&h, list)| list.iter().map(move |r| (h, *r)))
            .filter(|(_, r)| {
                r.how == ReportHow::Told && r.from.and_then(|p| home_of(&sim, p)) == Some(r.market)
            })
            .collect();
        if !heard.is_empty() {
            break;
        }
    }
    assert!(!heard.is_empty(), "a visitor heard offers at a hearth");
    let pop = sim.people();
    for (h, list) in &pop.reports.held {
        let home = pop.household(*h).and_then(|x| x.settlement);
        for r in list {
            assert_ne!(
                Some(r.market),
                home,
                "a household's own market is never a report"
            );
            assert!(r.market == a || r.market == b);
        }
    }
    assert!(pop.problems(u64::MAX, usize::MAX).is_empty());
}

#[test]
fn in_a_world_of_one_settlement_nobody_holds_a_report_or_buys_elsewhere() {
    let mut sim = world(3, 30, &[]);
    sim.advance_minutes(20 * DAY).expect("advances");
    let pop = sim.people();
    assert!(pop.reports.held.is_empty());
    assert!(
        pop.markets
            .iter()
            .flat_map(|m| m.recent.iter())
            .all(|t| t.from.is_none())
    );
    assert!(pop.contacts.years.is_empty());
}

#[test]
fn an_ask_anchors_on_what_replacing_the_good_from_elsewhere_would_cost() {
    // Two worlds alike in all but one belief (ADR-0019 §5): a household of the first settlement
    // in one of them holds a fresh report of a seller in the second that offers what the
    // household sells, for next to nothing. At its next review of what it offers, its ask falls
    // toward what replacing the good from there would cost it; in the other world it does not.
    let mut worlds = [world(10, 30, &[30]), world(10, 30, &[30])];
    for sim in &mut worlds {
        sim.advance_minutes(2 * DAY).expect("advances");
    }
    let (a, b) = (
        worlds[0].land().settlements[0].id,
        worlds[0].land().settlements[1].id,
    );
    let (seller, offer) = households_of(&worlds[0], a)
        .into_iter()
        .find_map(|h| {
            // A good it has plenty of, so it still offers it at its next review: not a fuel,
            // burned day by day (offered since §8 17, fifth).
            let goods = &worlds[0].rules().catalog.goods;
            let o = *worlds[0].people().household(h)?.offers.iter().find(|o| {
                o.units >= 5.0
                    && goods[usize::from(o.good)].purpose != civ_agents::params::GoodUse::Fuel
            })?;
            Some((h, o))
        })
        .expect("a household of the first settlement offers something");
    let elsewhere = households_of(&worlds[0], b)[0];
    let day = worlds[0].now().day_index();
    for (i, sim) in worlds.iter_mut().enumerate() {
        let pop = sim.people_mut_for_tests();
        if i == 0 {
            pop.reports.note(
                seller,
                PriceReport {
                    market: b,
                    seller: elsewhere,
                    firm: false,
                    good: offer.good,
                    payment: offer.payment,
                    price: offer.price * 0.01,
                    ask_h: offer.ask_h * 0.01,
                    units: 50.0,
                    day,
                    how: ReportHow::Seen,
                    from: None,
                },
            );
        }
    }
    let review = i64::from(worlds[0].rules().people.market.review_days);
    let ask = |sim: &Sim| {
        sim.people()
            .household(seller)
            .and_then(|h| h.offers.iter().find(|o| o.good == offer.good))
            .map(|o| o.ask_h)
    };
    for sim in &mut worlds {
        sim.advance_minutes((review + 1) * DAY).expect("advances");
    }
    let (believed, unaware) = (ask(&worlds[0]), ask(&worlds[1]));
    let (Some(believed), Some(unaware)) = (believed, unaware) else {
        panic!(
            "the good is still offered in both: {believed:?}, {unaware:?}; first offered {:?}, now {:?}",
            offer,
            worlds[1]
                .people()
                .household(seller)
                .map(|h| h.offers.clone())
        );
    };
    assert!(
        believed < unaware * 0.99,
        "asked {believed} h knowing it could be had elsewhere, {unaware} h not knowing"
    );
}

#[test]
fn a_month_of_trade_between_settlements_is_kept_on_record() {
    // ADR-0019 §7: at a month's end, the median asks of each good offered in both settlements and
    // what it fetched in each; through the month, the trips people made to the other's sellers,
    // their walking hours and what they carried home.
    let Scene {
        mut sim,
        a,
        b,
        seller,
        buyer,
        sickle,
        ..
    } = scene();
    plant_reports(&mut sim, buyer, seller, sickle);
    let mut trade = None;
    for _ in 0..10 {
        sim.advance_minutes(DAY).expect("advances");
        trade = bought_by(&sim, b, a).into_iter().find(|t| t.buyer == buyer);
        if trade.is_some() {
            break;
        }
    }
    let trade = trade.expect("a purchase");
    let month = civ_agents::market::month_of(trade.at);
    let carried = sim
        .people()
        .convergence
        .carried
        .get(&(month, a, b))
        .cloned()
        .expect("the month's trips from the first settlement to the second");
    assert!(carried.trips >= 1 && carried.walk_h > 1.0, "{carried:?}");
    assert!(
        carried
            .goods
            .iter()
            .any(|&(g, u)| usize::from(g) == sickle && u >= 1.0),
        "{carried:?}"
    );
    // On the next month's first day the month is closed. Nobody sets out again meanwhile (the
    // twin's switch), so the market's latest month on record is the one closed.
    sim.people_mut_for_tests().stop_trade_between = true;
    while civ_agents::market::month_of(sim.now()) == month {
        sim.advance_minutes(DAY).expect("advances");
    }
    sim.advance_minutes(DAY).expect("advances");
    sim.people_mut_for_tests().stop_trade_between = false;
    let pair = (month, a.min(b), a.max(b));
    let gaps = sim
        .people()
        .convergence
        .gaps
        .get(&pair)
        .cloned()
        .expect("goods offered in both are on record");
    assert!(!gaps.is_empty());
    for g in &gaps {
        assert!(g.ask_h.iter().all(|&x| x > 0.0), "{g:?}");
        assert!(g.paid_h.iter().all(|&x| x == -1.0 || x > 0.0), "{g:?}");
        // And the cheapest seller's ask in each, no more than the median.
        assert!(
            g.least_h
                .iter()
                .zip(g.ask_h)
                .all(|(&l, a)| l > 0.0 && l <= a),
            "{g:?}"
        );
    }
    assert!(sim.people().problems(u64::MAX, usize::MAX).is_empty());
    // The market panel says so (wire 1.55): in the first settlement's market, the asks there and
    // here of what both offered last month, and what people of here carried home from there.
    let name = |s: PermanentId| {
        sim.land()
            .settlements
            .iter()
            .find(|x| x.id == s)
            .expect("a settlement")
            .name
            .clone()
    };
    let payload = civ_sim::frames::markets::markets_response(&sim);
    let response = flatbuffers::root::<wire::Response>(&payload).expect("a response");
    let markets = response.body_as_markets().expect("markets");
    let here = markets
        .markets()
        .expect("a list")
        .iter()
        .find(|m| m.settlement() == a.get())
        .expect("the buyer's market");
    let lines: Vec<&str> = here.between().expect("lines").iter().collect();
    let line = lines
        .iter()
        .find(|l| l.starts_with(&format!("With {} last month: ", name(b))))
        .unwrap_or_else(|| panic!("{lines:?}"));
    assert!(line.contains(" points apart"), "{line}");
    assert!(
        line.contains("people of here carried home ") && line.contains(" from there in "),
        "{line}"
    );
    sim.rules_mut_for_tests()
        .expect("rules of its own")
        .people
        .decision
        .w_walk_hour = 2.0;
    saves_and_goes_on_alike(&mut sim, DAY / 2);
}

/// `neighbour` offers one sickle at home for `price` of good `payment`, asking `ask_h` hours, and
/// holds sickles to sell (set again each half hour of a scene: its neighbours may buy it, and its
/// review would post its own terms).
fn offer_sickle_at_home(
    sim: &mut Sim,
    neighbour: PermanentId,
    sickle: usize,
    payment: usize,
    price: f32,
    ask_h: f32,
) {
    set(sim, neighbour, &[("core:good/sickle", 3.0)]);
    let h = sim
        .people_mut_for_tests()
        .households
        .iter_mut()
        .map(|(_, h)| h)
        .find(|h| h.id == neighbour)
        .expect("neighbour");
    h.offers.retain(|o| usize::from(o.good) != sickle);
    h.offers.push(civ_agents::market::Offer {
        good: u16::try_from(sickle).expect("a good"),
        payment: u16::try_from(payment).expect("a good"),
        price,
        units: 1.0,
        ask_h,
    });
}

/// No household of settlement `s` but `neighbour` offers a sickle: the scene's one deal at home is
/// the neighbour's (§8 36, twenty-sixth: with rain on the open hearth the camp lives its weeks
/// otherwise and another household of it comes to offer a sickle for what the buyer holds).
fn only_neighbour_offers_sickle_at_home(
    sim: &mut Sim,
    s: PermanentId,
    neighbour: PermanentId,
    sickle: usize,
) {
    for (_, h) in sim.people_mut_for_tests().households.iter_mut() {
        if h.settlement == Some(s) && h.id != neighbour {
            h.offers.retain(|o| usize::from(o.good) != sickle);
        }
    }
}

/// The purchases people of `from` made at `to`'s doors, all months, each with the month's walk
/// hours and units carried.
fn purchases(
    sim: &Sim,
    from: PermanentId,
    to: PermanentId,
) -> Vec<(civ_agents::convergence::Bought, f32, f32)> {
    sim.people()
        .convergence
        .carried
        .iter()
        .filter(|((_, f, t), _)| (*f, *t) == (from, to))
        .flat_map(|(_, c)| {
            let units: f32 = c.goods.iter().map(|&(_, u)| u).sum();
            c.bought.iter().map(move |b| (*b, c.walk_h, units))
        })
        .collect()
}

/// The price convergence row measured at the purchase (the owner's decisions of 2026-12-10, item
/// 6; §9, "Grain bought dearer by the sellers' asks is bought cheaper by what the buyer pays
/// with"): a neighbour at home asks less for a sickle than the other settlement's seller, but
/// wants ash, which the buyer holds none of; the buyer walks to the other settlement and buys
/// there, paying with what that seller takes. By the cheapest asks it bought from the dearer
/// settlement; by the deal open to it at home it had none, so the purchase is kept with no deal
/// at home: neither way, as the grain of world 1, paid in ash only the other settlement's sellers
/// took, was.
#[test]
fn a_buyer_whose_neighbours_want_payment_it_lacks_buys_elsewhere_with_no_deal_open_at_home() {
    let Scene {
        mut sim,
        a,
        b,
        seller,
        buyer,
        sickle,
        ..
    } = scene();
    let ash = good(&sim, "core:good/ash");
    let neighbour = households_of(&sim, a)[1];
    set(&mut sim, buyer, &[("core:good/ash", 0.0)]);
    let home_ask = 0.5;
    offer_sickle_at_home(&mut sim, neighbour, sickle, ash, 1.0, home_ask);
    only_neighbour_offers_sickle_at_home(&mut sim, a, neighbour, sickle);
    let none_at_home =
        sim.with_ctx_for_tests(|pop, ctx| pop.home_deal_for_tests(ctx, buyer, sickle));
    assert_eq!(none_at_home, None, "no deal at home it can pay for");
    plant_reports(&mut sim, buyer, seller, sickle);
    let mut bought = Vec::new();
    for _ in 0..10 * 48 {
        offer_sickle_at_home(&mut sim, neighbour, sickle, ash, 1.0, home_ask);
        only_neighbour_offers_sickle_at_home(&mut sim, a, neighbour, sickle);
        sim.advance_minutes(30).expect("advances");
        bought = purchases(&sim, a, b);
        if !bought.is_empty() {
            break;
        }
    }
    let (b0, _, _) = *bought
        .first()
        .expect("the buyer fetched a sickle from the other settlement");
    assert_eq!(usize::from(b0.good), sickle);
    assert!(
        b0.ask_h > home_ask,
        "by the cheapest asks, bought from the dearer: {b0:?}"
    );
    assert_eq!(b0.home_h, None, "no deal was open to it at home: {b0:?}");
    assert_eq!(b0.dearer_than_home(), None, "neither way");
    assert!(sim.people().problems(u64::MAX, usize::MAX).is_empty());
}

/// And the other way: a buyer come to the other settlement's seller, whose neighbour at home has
/// meanwhile come to offer a sickle for grain it holds to spare, at a tenth of the ask it pays
/// there. The purchase is kept with the deal open to it at home, and it is dearer than that deal
/// beyond the band carrying a sickle there leaves: what the row grades red. Saved and loaded, the
/// purchase is kept as it was. (The neighbour offered its one sickle from the buyer's setting out,
/// until 2026-12-30, and whoever of the camp bought first was taken for the buyer: nobody at home
/// holds a sickle, so one of them could buy the neighbour's in the half hour the purchase was
/// made in, and leave no deal open; or, told of the seller, buy there first with no grain to
/// spare for the neighbour. So the neighbour offers it while the buyer's own stand at the
/// seller's door, a visit shorter than a walk to the neighbour and a trade there, and the
/// purchase judged is the buyer's.)
#[test]
fn a_buyer_who_could_have_bought_cheaper_at_home_is_kept_with_the_deal_it_had_open() {
    let Scene {
        mut sim,
        a,
        b,
        seller,
        buyer,
        sickle,
        ..
    } = scene();
    let grain = good(&sim, "core:good/grain");
    let neighbour = households_of(&sim, a)[1];
    let fetch = sim
        .rules()
        .catalog
        .activities
        .iter()
        .position(|x| x.id == "core:activity/fetch")
        .expect("fetch") as u16;
    plant_reports(&mut sim, buyer, seller, sickle);
    let asked = held_of(&sim, buyer, seller, sickle)
        .iter()
        .map(|r| r.ask_h)
        .fold(f32::INFINITY, f32::min);
    assert!(asked.is_finite() && asked > 0.0);
    let home_ask = asked / 10.0;
    // Someone of the buyer's household at the seller's door, looking the goods over.
    let at_the_door = |sim: &Sim| {
        let pop = sim.people();
        members_of(sim, buyer).iter().any(|&m| {
            pop.person(m).is_some_and(|p| {
                let step = p.act.steps.get(usize::from(p.act.step));
                p.act.def == fetch
                    && p.act.target == civ_agents::Target::Household(seller)
                    && matches!(step, Some(civ_agents::Step::Work { .. }))
            })
        })
    };
    let since = sim.now();
    let (mut set_off, mut trade) = (false, None);
    while trade.is_none() && sim.now().minutes() < since.minutes() + 10 * DAY {
        if at_the_door(&sim) {
            offer_sickle_at_home(&mut sim, neighbour, sickle, grain, 1.0, home_ask);
        }
        // By the minute from when they set out: the walk is over an hour and a half, the visit a
        // quarter of one.
        sim.advance_minutes(if set_off { 1 } else { 30 })
            .expect("advances");
        let pop = sim.people();
        set_off |= pop
            .household(buyer)
            .expect("buyer")
            .members
            .iter()
            .any(|&m| pop.person(m).is_some_and(|p| p.act.def == fetch));
        trade = bought_by(&sim, b, a)
            .into_iter()
            .find(|t| t.buyer == buyer && t.at > since);
    }
    assert!(set_off, "someone set out");
    let trade = trade.expect("the buyer fetched a sickle from the other settlement");
    // On the record it is the last, made within the minute.
    let (b0, walk_h, units) = *purchases(&sim, a, b).last().expect("kept on record");
    assert_eq!((b0.good, b0.units), (trade.good, trade.units));
    assert_eq!(usize::from(b0.good), sickle);
    let home = b0.home_h.unwrap_or_else(|| {
        let there = households_of(&sim, a).contains(&neighbour);
        panic!("a deal open at home: {b0:?}, {trade:?}, the neighbour still there: {there}")
    });
    assert!((home - home_ask).abs() < 1e-6, "{b0:?}");
    let dearer = b0.dearer_than_home().expect("judged");
    // The row's band (civ_host::trade), reckoned from this month's carrying alone: 100 × ln(1 +
    // hours walked a unit carried ÷ the price), the price between the two asks, plus 5.
    let price = f64::from(b0.ask_h + home) / 2.0;
    let band = 100.0 * (1.0 + f64::from(walk_h) / f64::from(units) / price).ln() + 5.0;
    assert!(dearer > band, "{dearer} points dearer, band {band}: {b0:?}");
    assert!(sim.people().problems(u64::MAX, usize::MAX).is_empty());
    saves_and_goes_on_alike(&mut sim, DAY / 2);
}

#[test]
fn the_twin_harness_stops_purchases_between_settlements() {
    // ADR-0019 §8: the demo's twin. Set in memory, never in content or a save: nobody buys from a
    // seller in another settlement, whatever they know of it.
    let Scene {
        mut sim,
        a,
        b,
        seller,
        buyer,
        sickle,
        ..
    } = scene();
    plant_reports(&mut sim, buyer, seller, sickle);
    sim.people_mut_for_tests().stop_trade_between = true;
    sim.advance_minutes(10 * DAY).expect("advances");
    assert!(bought_by(&sim, b, a).is_empty(), "nothing was bought");
    assert_eq!(contact(&sim, a, b).0, 0);
    // Nobody even set out: the trip is left out of the choice, not cut short at the door.
    assert!(sim.people().convergence.carried.is_empty(), "nobody went");
}

/// Advances to a minute past the next midnight on which `household` reviews its offers.
fn past_review(sim: &mut Sim, household: PermanentId) {
    let review_days = i64::from(sim.rules().people.market.review_days.max(1));
    for _ in 0..review_days {
        past_midnight(sim);
        if (household.get() as i64 + sim.now().day_index()).rem_euclid(review_days) == 0 {
            return;
        }
    }
    panic!("no review within {review_days} days");
}

/// Sets `household`'s sickles to `units` a minute before its next review (tools wear as they are
/// used), and advances to a minute past it.
fn review_holding(sim: &mut Sim, household: PermanentId, units: f64) {
    review_holding_with(sim, household, units, |_| {});
}

/// [`review_holding`], `before` done to the world in the same minute.
fn review_holding_with(
    sim: &mut Sim,
    household: PermanentId,
    units: f64,
    before: impl FnOnce(&mut Sim),
) {
    let review_days = i64::from(sim.rules().people.market.review_days.max(1));
    for _ in 0..=review_days {
        let into = sim.now().minutes().rem_euclid(DAY);
        let next = sim.now().day_index() + 1;
        if (household.get() as i64 + next).rem_euclid(review_days) == 0 {
            if into < DAY - 1 {
                sim.advance_minutes(DAY - 1 - into).expect("advances");
            }
            set(sim, household, &[("core:good/sickle", units)]);
            before(sim);
            sim.advance_minutes(2).expect("advances");
            return;
        }
        sim.advance_minutes(DAY - into + 1).expect("advances");
    }
    panic!("no review within {review_days} days");
}

/// `seller` offers `units` sickles again on the terms `household` holds reports of (its own
/// neighbours buy them too).
fn restock(sim: &mut Sim, seller: PermanentId, household: PermanentId, sickle: usize, units: f32) {
    let terms = held_of(sim, household, seller, sickle);
    set(sim, seller, &[("core:good/sickle", 2.0 * f64::from(units))]);
    let h = sim
        .people_mut_for_tests()
        .households
        .iter_mut()
        .map(|(_, h)| h)
        .find(|h| h.id == seller)
        .expect("seller");
    h.offers.retain(|o| usize::from(o.good) != sickle);
    for r in terms {
        h.offers.push(civ_agents::market::Offer {
            good: r.good,
            payment: r.payment,
            price: r.price,
            units,
            ask_h: r.ask_h,
        });
    }
}

/// Units of good `g` household `h` offers.
fn offered(sim: &Sim, h: PermanentId, g: usize) -> f32 {
    sim.people()
        .household(h)
        .expect("household")
        .offers
        .iter()
        .filter(|o| usize::from(o.good) == g)
        .map(|o| o.units)
        .fold(0.0, f32::max)
}

/// The scene's buyer as a household that would fetch sickles to sell at home (ADR-0019 §6): it
/// has heard of the seller's terms, and nobody it tells at the hearth passes them on; its
/// settlement's buyers are on record as wanting `wanted` sickles nobody offers, at `worth_h`
/// hours each. The walk is weighed at half a point an hour: the errand is the matter. What it
/// keeps of sickles, learnt from what it offers of plenty at a review (it cannot make one, so it
/// asks what replacing one from the seller would cost).
fn reseller(sc: &mut Scene, wanted: f64, worth_h: f64) -> f32 {
    let (a, buyer, seller, sickle) = (sc.a, sc.buyer, sc.seller, sc.sickle);
    let sim = &mut sc.sim;
    let rules = sim.rules_mut_for_tests().expect("rules of its own");
    rules.people.decision.w_walk_hour = 0.5;
    rules.people.reports.share_told = 0.0;
    plant_reports(sim, buyer, seller, sickle);
    let plenty = 20.0;
    review_holding(sim, buyer, plenty);
    let spare = offered(sim, buyer, sickle);
    assert!(spare > 1.0, "it offers what it holds beyond its keep");
    let keep = plenty as f32 - spare;
    // Hoes enough for every hand: a trip to the seller's door is for the errand, not for a tool of
    // its own (one trip, one deal, its own need first).
    set(sim, buyer, &[("core:good/hoe", 10.0)]);
    let day = sim.now().day_index();
    let pop = sim.people_mut_for_tests();
    if let Some(h) = pop
        .households
        .iter_mut()
        .map(|(_, h)| h)
        .find(|h| h.id == buyer)
    {
        h.offers.retain(|o| usize::from(o.good) != sickle);
    }
    let goods = pop
        .markets
        .first()
        .map_or(0, |m| m.sold.len())
        .max(sickle + 1);
    if !pop.markets.iter().any(|m| m.settlement == a) {
        pop.markets
            .push(civ_agents::market::Market::new(a, goods, day));
    }
    let m = pop
        .markets
        .iter_mut()
        .find(|m| m.settlement == a)
        .expect("the buyer's market");
    m.record_unmet(sickle, wanted, wanted * worth_h);
    keep
}

#[test]
fn a_household_fetches_to_sell_at_home_what_its_neighbours_want_and_nobody_offers() {
    let mut sc = scene();
    let keep = reseller(&mut sc, 4.0, 60.0);
    let Scene {
        mut sim,
        a,
        b,
        seller,
        buyer,
        sickle,
        ..
    } = sc;
    // At its review, holding what it keeps of sickles and a little (too little to offer), it
    // weighs the trip: a few sickles, as many as its neighbours want and the seller offers,
    // worth carrying home.
    review_holding(&mut sim, buyer, f64::from(keep) + 0.3);
    // (Before, lacking any, it fetched sickles for itself.)
    let since = sim.now();
    let errand = *sim
        .people()
        .reports
        .errands
        .get(&buyer)
        .expect("an errand is planned");
    assert_eq!((errand.seller, errand.market), (seller, b));
    assert_eq!(usize::from(errand.good), sickle);
    assert!(
        errand.units >= 1.0 && errand.units <= 4.0 + 1e-3,
        "{errand:?}"
    );
    assert!(errand.share > 0.0 && errand.share <= 1.0, "{errand:?}");
    assert!(sim.people().problems(u64::MAX, usize::MAX).is_empty());
    // The inspector says what the household means to do (wire 1.55).
    let member = sim.people().household(buyer).expect("buyer").members[0];
    let payload = civ_sim::frames::people::person_response(&sim, member.get(), 0).expect("alive");
    let response = flatbuffers::root::<wire::Response>(&payload).expect("a response");
    let words = response
        .body_as_person_info()
        .expect("a person")
        .errand()
        .unwrap_or_default()
        .to_owned();
    let there = sim
        .land()
        .settlements
        .iter()
        .find(|x| x.id == b)
        .expect("the seller's settlement")
        .name
        .clone();
    assert!(
        words.starts_with("Their household means to fetch ")
            && words.contains(&format!(" at {there} to sell at home; planned today")),
        "{words}"
    );
    restock(&mut sim, seller, buyer, sickle, 20.0);
    // Saved and loaded, it is the same errand, and the world goes on alike.
    saves_and_goes_on_alike(&mut sim, 60);

    // Someone goes, buys more than one sickle and carries them home: the trade is tallied in the
    // seller's market with the buyer's settlement, as any purchase between them is.
    let mut trade = None;
    for _ in 0..7 * 48 {
        sim.advance_minutes(30).expect("advances");
        trade = bought_by(&sim, b, a)
            .into_iter()
            .find(|t| t.buyer == buyer && t.at > since);
        if trade.is_some() {
            break;
        }
    }
    let trade = trade.expect("the errand was run");
    assert_eq!((trade.seller, usize::from(trade.good)), (seller, sickle));
    assert!(trade.units > 1.0, "{trade:?}");
    assert!(
        !sim.people().reports.errands.contains_key(&buyer),
        "an errand run is done"
    );
    let held = sim.people().household(buyer).expect("buyer").stores[sickle];
    assert!(
        held > f64::from(keep) + 1.0,
        "{held} against a keep of {keep}"
    );
    let (purchases, _) = contact(&sim, a, b);
    assert!(purchases >= 1);

    // At its next review it offers at its door what it fetched beyond its keep.
    past_review(&mut sim, buyer);
    assert!(
        offered(&sim, buyer, sickle) >= 1.0,
        "the sickles fetched are offered at home"
    );
    assert!(sim.people().problems(u64::MAX, usize::MAX).is_empty());
}

/// Whether a walk joins `from` and `to` on the ground as it lies (no trails worn), asked of a
/// seller's door before the scene weighs an errand there.
fn walk_joins(sim: &Sim, from: (f32, f32), to: (f32, f32)) -> bool {
    let cell = |p: (f32, f32)| civ_agents::population::cell_of(sim.map(), p);
    matches!(
        sim.nav().route(
            &sim.map().elevation,
            cell(from),
            cell(to),
            &|_| 0.0,
            20_000_000
        ),
        civ_world::nav::RouteResult::Found(_)
    )
}

/// The errands across the water `household` holds wanted, faded to today.
fn errands_wanted(sim: &Sim, household: PermanentId) -> Vec<civ_agents::wants::Want> {
    let half = sim.rules().people.places.use_half_life_days;
    sim.people()
        .wants()
        .held(household, sim.now().day_index(), half)
        .filter(|w| w.kind == civ_agents::wants::WantKind::Errand)
        .collect()
}

/// An errand to sell is planned only to a door a walk reaches (§9, "An errand to sell is planned
/// only to a door a walk reaches"). World 11's first camp has two neighbours: the second, about
/// an hour and a quarter's walk off, which a walk reaches, and the third, nearer in a straight
/// line, across the trunk river nobody can wade. The reseller hears that a household of the third
/// asks a tenth less for sickles than the scene's seller does: by the straight line that is its
/// best errand, but nobody can walk there. It plans the errand to the scene's seller, the best a
/// walk reaches; the door across the water is counted as left out and wanted across the river. (Before, it planned the
/// errand across the water, which the day's choice then dropped as no walk reached the door, so
/// it was held to an errand it could not make until its next review.)
#[test]
fn an_errand_to_sell_goes_to_the_best_door_a_walk_reaches_not_one_across_the_water() {
    let mut sc = scene_among(11, &[30, 30]);
    let far = sc.sim.land().settlements[2].id;
    let hearth = |sim: &Sim, s: PermanentId| {
        sim.land()
            .settlements
            .iter()
            .find(|x| x.id == s)
            .expect("a settlement")
            .hearth_m
    };
    let (here, near, there) = (
        hearth(&sc.sim, sc.a),
        hearth(&sc.sim, sc.b),
        hearth(&sc.sim, far),
    );
    assert!(
        walk_joins(&sc.sim, here, near),
        "a walk joins the first two"
    );
    assert!(
        !walk_joins(&sc.sim, here, there),
        "no walk reaches the third"
    );
    let line = |p: (f32, f32)| (p.0 - here.0).hypot(p.1 - here.1);
    assert!(
        line(there) < line(near),
        "the third is nearer in a straight line"
    );
    let keep = reseller(&mut sc, 4.0, 60.0);
    let Scene {
        mut sim,
        b,
        seller,
        buyer,
        sickle,
        ..
    } = sc;
    // Told the far household's terms: the scene's seller's, a tenth cheaper.
    let across = households_of(&sim, far)[0];
    let teller = sim.people().household(across).expect("across").members[0];
    let terms = held_of(&sim, buyer, seller, sickle);
    assert!(!terms.is_empty());
    for r in terms {
        sim.people_mut_for_tests().reports.note(
            buyer,
            PriceReport {
                market: far,
                seller: across,
                price: r.price * 0.9,
                from: Some(teller),
                ..r
            },
        );
    }
    let before = sim.people().errands_unwalked;
    assert!(errands_wanted(&sim, buyer).is_empty());
    review_holding(&mut sim, buyer, f64::from(keep) + 0.3);
    let errand = *sim
        .people()
        .reports
        .errands
        .get(&buyer)
        .expect("an errand is planned");
    assert_eq!(
        (errand.seller, errand.market),
        (seller, b),
        "the errand goes to the best door a walk reaches: {errand:?}"
    );
    assert_eq!(usize::from(errand.good), sickle);
    let after = sim.people().errands_unwalked;
    // And wanted across the water, at a bank on its side of the river.
    let errands = errands_wanted(&sim, buyer);
    assert_eq!(errands.len(), 1, "{errands:?}");
    assert!(
        errands[0].wants >= 1.0 && errands[0].hours > 0.0,
        "{errands:?}"
    );
    assert!(after.total() > before.total(), "{before:?} {after:?}");
    assert!(sim.people().problems(u64::MAX, usize::MAX).is_empty());
}

#[test]
fn an_errand_to_a_seller_who_sold_out_buys_nothing_and_is_counted_with_why() {
    let mut sc = scene();
    let keep = reseller(&mut sc, 4.0, 60.0);
    let Scene {
        mut sim,
        a,
        b,
        seller,
        buyer,
        sickle,
        ..
    } = sc;
    review_holding(&mut sim, buyer, f64::from(keep) + 0.3);
    assert!(sim.people().reports.errands.contains_key(&buyer));
    let since = sim.now();
    // The seller has none left, which the buyer's household has not heard.
    set(&mut sim, seller, &[("core:good/sickle", 0.0)]);
    if let Some(h) = sim
        .people_mut_for_tests()
        .households
        .iter_mut()
        .map(|(_, h)| h)
        .find(|h| h.id == seller)
    {
        h.offers.retain(|o| usize::from(o.good) != sickle);
    }
    let mut missed = [0; Missed::COUNT];
    for _ in 0..7 * 48 {
        sim.advance_minutes(30).expect("advances");
        missed = contact(&sim, a, b).1;
        if missed.iter().any(|&n| n > 0) {
            break;
        }
    }
    assert_eq!(missed, [1, 0, 0, 0], "a trip for nothing, sold out");
    assert!(bought_by(&sim, b, a).iter().all(|t| t.at < since));
    assert!(!sim.people().reports.errands.contains_key(&buyer));
    // What it saw at the door it now holds: none left.
    let held = held_of(&sim, buyer, seller, sickle);
    assert!(
        !held.is_empty()
            && held
                .iter()
                .all(|r| r.units == 0.0 && r.how == ReportHow::Seen),
        "{held:?}"
    );
    // And with nothing reported to be had, it plans no errand there again.
    past_review(&mut sim, buyer);
    assert!(!sim.people().reports.errands.contains_key(&buyer));
}

#[test]
fn nobody_fetches_to_sell_what_their_neighbours_do_not_want_or_the_twin_stops() {
    // World 10 throughout, whose seller a walk reaches. (Until 2026-12-17 the scene was in world
    // 3, whose two camps no walk joins: its errands were planned to a door nobody could walk to,
    // and since an errand to sell is planned only to a door a walk reaches (§9) none is planned
    // there at all, so a scene in world 3 would show nothing of the price.)
    // Wanted for less than it would cost to fetch: no errand.
    let mut sc = scene();
    let home = |sim: &Sim, h: PermanentId| sim.people().household(h).expect("household").home;
    assert!(
        walk_joins(&sc.sim, home(&sc.sim, sc.buyer), home(&sc.sim, sc.seller)),
        "a walk reaches the seller's door"
    );
    let keep = reseller(&mut sc, 4.0, 0.5);
    review_holding(&mut sc.sim, sc.buyer, f64::from(keep) + 0.3);
    assert!(!sc.sim.people().reports.errands.contains_key(&sc.buyer));

    // Wanted for more than the sickles and the trading cost, but not enough to pay for the walk
    // too (in world 10, a unit costs it about 1.15 hours without the walk and 1.93 with it, its
    // margin included, measured from the errand it plans at 60 hours): no errand.
    let mut sc = scene();
    let keep = reseller(&mut sc, 4.0, 1.5);
    review_holding(&mut sc.sim, sc.buyer, f64::from(keep) + 0.3);
    assert!(!sc.sim.people().reports.errands.contains_key(&sc.buyer));

    // Wanted, but a neighbour at home already offers as many as are wanted: no errand (research
    // 08-12 §1.6: depth, not price alone). The neighbour reviews on another day, so its offer
    // stands at the reseller's review.
    let mut sc = scene();
    let keep = reseller(&mut sc, 4.0, 60.0);
    let (buyer, sickle) = (sc.buyer, sc.sickle);
    let review_days = i64::from(sc.sim.rules().people.market.review_days.max(1));
    let neighbour = households_of(&sc.sim, sc.a)
        .into_iter()
        .find(|&h| h != buyer && (h.get() as i64 - buyer.get() as i64).rem_euclid(review_days) != 0)
        .expect("a neighbour who reviews on another day");
    review_holding_with(&mut sc.sim, buyer, f64::from(keep) + 0.3, |sim| {
        let h = sim
            .people_mut_for_tests()
            .households
            .iter_mut()
            .map(|(_, h)| h)
            .find(|h| h.id == neighbour)
            .expect("neighbour");
        h.offers.push(civ_agents::market::Offer {
            good: sickle as u16,
            payment: 0,
            price: 1.0,
            units: 6.0,
            ask_h: 4.0,
        });
    });
    assert!(!sc.sim.people().reports.errands.contains_key(&buyer));

    // Wanted, but under the demo's twin (ADR-0019 §8): planned, never run.
    let mut sc = scene();
    let keep = reseller(&mut sc, 4.0, 60.0);
    let Scene {
        mut sim,
        a,
        b,
        buyer,
        ..
    } = sc;
    sim.people_mut_for_tests().stop_trade_between = true;
    review_holding(&mut sim, buyer, f64::from(keep) + 0.3);
    assert!(sim.people().reports.errands.contains_key(&buyer));
    let since = sim.now();
    let went = |sim: &Sim| -> u32 {
        sim.people()
            .convergence
            .carried
            .iter()
            .filter(|((_, from, _), _)| *from == a)
            .map(|(_, c)| c.trips)
            .sum()
    };
    let trips = went(&sim);
    sim.advance_minutes(6 * DAY).expect("advances");
    assert!(
        bought_by(&sim, b, a).iter().all(|t| t.at < since),
        "nothing was bought"
    );
    assert_eq!(went(&sim), trips, "nobody went");
}

/// `seller` offers 600 kg of toolstone for grain, a kilogram for a kilogram.
fn offer_stone(sim: &mut Sim, seller: PermanentId, stone: usize, grain: usize) {
    let h = sim
        .people_mut_for_tests()
        .households
        .iter_mut()
        .map(|(_, h)| h)
        .find(|h| h.id == seller)
        .expect("seller");
    h.offers.retain(|o| usize::from(o.good) != stone);
    h.offers.push(civ_agents::market::Offer {
        good: stone as u16,
        payment: grain as u16,
        price: 1.0,
        units: 600.0,
        ask_h: 0.5,
    });
}

/// `seller` offers its toolstone and nothing else: a buyer at its door with a need of its own it
/// could meet there buys for that and not for its errand (M5b slice AQ).
fn only_stone(sim: &mut Sim, seller: PermanentId, stone: usize) {
    if let Some(h) = sim
        .people_mut_for_tests()
        .households
        .iter_mut()
        .map(|(_, h)| h)
        .find(|h| h.id == seller)
    {
        h.offers.retain(|o| usize::from(o.good) == stone);
    }
}

/// The bank nearest household `h`'s home where a dugout floats today, and the dugout's index.
fn bank_near_home(sim: &Sim, h: PermanentId) -> (u32, usize) {
    let home = sim.people().household(h).expect("household").home;
    let dugout = sim
        .rules()
        .catalog
        .vehicle_index("core:vehicle/dugout")
        .expect("a dugout");
    let land = sim.land();
    let hull = sim.rules().catalog.vehicles[dugout].hull();
    let (hyd, q) = (&land.floodplain.reaches, &land.reach_discharges);
    let bank = land
        .rivers
        .nearest_bank(home, 5_000.0, |c| {
            land.rivers.floats(sim.map(), c, hyd, q, hull)
        })
        .expect("a bank near home where a dugout floats");
    (bank, dugout)
}

/// The scene's seller with toolstone on offer for grain, a kilogram for a kilogram; the buyer's
/// neighbours want more toolstone than a person carries, and nobody offers it (M8b slice CO,
/// ADR-0029 §3). World 4: one camp beside water a dugout floats on, the other a mile and a half
/// from it.
fn stone_scene() -> (Scene, usize) {
    stone_scene_in(4)
}

/// [`stone_scene`] in world `seed`.
fn stone_scene_in(seed: u64) -> (Scene, usize) {
    let mut sc = scene_in(seed);
    let (a, seller, buyer) = (sc.a, sc.seller, sc.buyer);
    let sim = &mut sc.sim;
    let stone = good(sim, "core:good/toolstone");
    let grain = good(sim, "core:good/grain");
    set(sim, seller, &[("core:good/toolstone", 900.0)]);
    offer_stone(sim, seller, stone, grain);
    let rules = sim.rules_mut_for_tests().expect("rules of its own");
    rules.people.decision.w_walk_hour = 0.5;
    rules.people.reports.share_told = 0.0;
    plant_reports(sim, buyer, seller, stone);
    let day = sim.now().day_index();
    let pop = sim.people_mut_for_tests();
    let goods = pop
        .markets
        .first()
        .map_or(0, |m| m.sold.len())
        .max(stone + 1);
    if !pop.markets.iter().any(|m| m.settlement == a) {
        pop.markets
            .push(civ_agents::market::Market::new(a, goods, day));
    }
    pop.markets
        .iter_mut()
        .find(|m| m.settlement == a)
        .expect("the buyer's market")
        .record_unmet(stone, 300.0, 300.0 * 2.0);
    (sc, stone)
}

/// The stone scene with the buyer's dugout drawn up at the bank nearest its home.
fn boat_scene() -> (Scene, usize, PermanentId) {
    let (mut sc, stone) = stone_scene();
    let buyer = sc.buyer;
    let sim = &mut sc.sim;
    let (bank, dugout) = bank_near_home(sim, buyer);
    let boat = sim.allocate_id_for_tests();
    let made = sim.now().day_index();
    let land = sim.land_mut_for_tests();
    land.boats.list.push(civ_land::boats::Boat {
        id: boat,
        vehicle: dugout as u16,
        owner: buyer,
        at: bank,
        made,
        wear: 0.0,
        labour_h: 0.0,
        work_h: 0.0,
        saves_h_year: 0.0,
        crew: (0, 0),
    });
    land.boats.changed();
    (sc, stone, boat)
}

#[test]
fn a_household_with_a_boat_fetches_a_boat_load_by_water_carried_home_in_transit() {
    let (sc, stone, boat) = boat_scene();
    let Scene {
        mut sim,
        a,
        b,
        seller,
        buyer,
        ..
    } = sc;
    let carry = sim.rules().people.household.carry_kg;
    let bank = sim.land().boats.list[0].at;
    // At its review it weighs the trip both ways, and the boat brings far more for the hours.
    past_review(&mut sim, buyer);
    let errand = *sim
        .people()
        .reports
        .errands
        .get(&buyer)
        .expect("an errand is planned");
    let way = errand.by_boat.expect("by boat");
    assert_eq!((errand.seller, errand.market, way.boat), (seller, b, boat));
    assert_eq!((way.from, usize::from(errand.good)), (bank, stone));
    assert!(
        f64::from(errand.units) > carry * 2.0,
        "a boat's load: {errand:?}"
    );
    // Saved and loaded, it is the same errand, and the world goes on alike.
    saves_and_goes_on_alike(&mut sim, 60);
    let since = sim.now();
    let held_before = sim.people().household(buyer).expect("buyer").stores[stone];
    // Someone paddles there, buys a boat's load, and it is in transit until it is unloaded at
    // home; the boat is drawn up where it was again.
    let mut afloat_load = 0.0f64;
    let mut paddled = false;
    let mut trade = None;
    let grain = good(&sim, "core:good/grain");
    for _ in 0..7 * 24 * 6 {
        // The seller keeps offering toolstone, and only that, until it is bought.
        if trade.is_none() {
            offer_stone(&mut sim, seller, stone, grain);
            only_stone(&mut sim, seller, stone);
        }
        sim.advance_minutes(10).expect("advances");
        paddled |= sim
            .people()
            .people
            .iter()
            .any(|(_, p)| p.trip.as_ref().is_some_and(|t| t.afloat));
        for c in &sim.people().consignments {
            assert_eq!((c.owner, c.boat, c.from, c.to), (buyer, boat, b, a));
            afloat_load = afloat_load.max(c.stores[stone]);
        }
        // The errand's own trade: what else the household buys meanwhile is its own business.
        trade = trade.or_else(|| {
            bought_by(&sim, b, a)
                .into_iter()
                .find(|t| t.buyer == buyer && t.at > since && usize::from(t.good) == stone)
        });
        if trade.is_some() && sim.people().consignments.is_empty() && afloat_load > 0.0 {
            break;
        }
    }
    assert!(paddled, "someone went by water");
    let trade = trade.expect("the errand was run");
    assert_eq!((trade.seller, usize::from(trade.good)), (seller, stone));
    assert!(f64::from(trade.units) > carry * 2.0, "{trade:?}");
    assert!(
        afloat_load > carry * 2.0,
        "carried in transit: {afloat_load}"
    );
    assert!(sim.people().consignments.is_empty(), "unloaded at home");
    let held = sim.people().household(buyer).expect("buyer").stores[stone];
    assert!(
        held - held_before > carry * 2.0,
        "the load is in the store: {held_before} then {held}"
    );
    // The boat is home, someone of the household is not afloat.
    assert_eq!(sim.land().boats.list[0].at, bank);
    assert!(sim.people().problems(u64::MAX, usize::MAX).is_empty());
    saves_and_goes_on_alike(&mut sim, 60);
}

#[test]
fn a_household_that_finds_a_boat_would_save_it_more_than_it_takes_makes_one_and_fetches_by_it() {
    // World 88, whose seller a walk reaches and a dugout would reach by water. (Until 2026-12-17
    // the scene was in world 4, whose two camps no walk joins: the errand on foot it planned
    // there went to a door nobody could walk to, and since an errand to sell is planned only to a
    // door a walk reaches (§9) none goes on foot there.)
    let (sc, stone) = stone_scene_in(88);
    let Scene {
        mut sim,
        seller,
        buyer,
        ..
    } = sc;
    let home = |sim: &Sim, h: PermanentId| sim.people().household(h).expect("household").home;
    assert!(
        walk_joins(&sim, home(&sim, buyer), home(&sim, seller)),
        "a walk reaches the seller's door"
    );
    let (bank, dugout) = bank_near_home(&sim, buyer);
    // A smaller labour than the content's, so the test runs in days, not weeks.
    let rules = sim.rules_mut_for_tests().expect("rules of its own");
    rules.catalog.vehicles[dugout].labour_h = 24.0;
    set(&mut sim, buyer, &[("core:good/axe", 2.0)]);
    let grain = good(&sim, "core:good/grain");
    // At its review it plans the errand on foot, and finds a boat would bring far more.
    assert!(sim.land().boats.list.is_empty());
    past_review(&mut sim, buyer);
    let errand = *sim
        .people()
        .reports
        .errands
        .get(&buyer)
        .expect("an errand is planned");
    assert!(errand.by_boat.is_none(), "no boat yet: {errand:?}");
    let begun = sim.land().boats.list.clone();
    assert_eq!(begun.len(), 1, "a boat begun");
    let b = &begun[0];
    assert_eq!(
        (b.owner, b.at, usize::from(b.vehicle)),
        (buyer, bank, dugout)
    );
    assert!(!b.made() && b.work_h == 0.0 && (b.labour_h - 24.0).abs() < 1e-3);
    assert!(
        f64::from(b.saves_h_year) * sim.rules().catalog.vehicles[dugout].life_years > 24.0,
        "worth more than it takes: {b:?}"
    );
    let boat = b.id;
    // Saved and loaded while it is being made, the world goes on alike.
    saves_and_goes_on_alike(&mut sim, 60);
    // Its people work on it until it is made; then the chronicle says so.
    let mut worked = false;
    for _ in 0..40 * 24 * 6 {
        offer_stone(&mut sim, seller, stone, grain);
        sim.advance_minutes(10).expect("advances");
        worked |= sim.people().people.iter().any(|(_, p)| {
            p.household == buyer && p.act.target == civ_agents::person::Target::Boat(boat)
        });
        if sim
            .land()
            .boats
            .list
            .iter()
            .any(|b| b.id == boat && b.made())
        {
            break;
        }
    }
    assert!(worked, "someone of the household worked on it");
    let made = sim
        .land()
        .boats
        .list
        .iter()
        .find(|b| b.id == boat)
        .expect("the boat");
    assert!(made.made(), "made: {made:?}");
    assert!(
        sim.people()
            .chronicle
            .iter()
            .any(|e| e.kind == civ_agents::ChronicleKind::BoatMade),
        "the chronicle tells it"
    );
    // No second one is begun.
    assert_eq!(sim.land().boats.of(buyer).count(), 1);
    // An errand it plans once the water carries the boat both ways goes by the boat it made,
    // its neighbours wanting toolstone as they did (what it fetched on foot meanwhile is sold or
    // put by).
    let a = sim
        .people()
        .household(buyer)
        .and_then(|x| x.settlement)
        .expect("home");
    let mut by_boat = None;
    for _ in 0..12 {
        set(&mut sim, buyer, &[("core:good/toolstone", 0.0)]);
        if let Some((_, x)) = sim
            .people_mut_for_tests()
            .households
            .iter_mut()
            .find(|(_, x)| x.id == buyer)
        {
            x.offers.retain(|o| usize::from(o.good) != stone);
        }
        sim.people_mut_for_tests()
            .markets
            .iter_mut()
            .find(|m| m.settlement == a)
            .expect("the buyer's market")
            .record_unmet(stone, 300.0, 300.0 * 2.0);
        past_review(&mut sim, buyer);
        by_boat = sim
            .people()
            .reports
            .errands
            .get(&buyer)
            .and_then(|e| e.by_boat);
        if by_boat.is_some() {
            break;
        }
    }
    assert_eq!(
        by_boat.map(|w| w.boat),
        Some(boat),
        "an errand by the boat it made"
    );
    assert!(sim.people().problems(u64::MAX, usize::MAX).is_empty());
    saves_and_goes_on_alike(&mut sim, 60);
}

/// The stone scene with a way that serves carts laid along the buyer's walk to the seller's door,
/// and the buyer's handcart standing at its door (M8b slice CP, ADR-0029 §3, §7).
fn cart_scene() -> (Scene, usize, PermanentId) {
    let (mut sc, stone) = wheels_scene();
    let buyer = sc.buyer;
    let sim = &mut sc.sim;
    let map = sim.map();
    let from =
        civ_agents::population::cell_of(map, sim.people().household(buyer).expect("buyer").home)
            as u32;
    let handcart = sim
        .rules()
        .catalog
        .vehicle_index("core:vehicle/handcart")
        .expect("a handcart");
    let cart = sim.allocate_id_for_tests();
    let today = sim.now().day_index();
    let land = sim.land_mut_for_tests();
    land.carts.list.push(civ_land::boats::Boat {
        id: cart,
        vehicle: handcart as u16,
        owner: buyer,
        at: from,
        made: today,
        wear: 0.0,
        labour_h: 0.0,
        work_h: 0.0,
        saves_h_year: 0.0,
        crew: (0, 0),
    });
    land.carts.changed();
    (sc, stone, cart)
}

/// The stone scene with a way that serves carts laid along the buyer's walk to the seller's door
/// (M8b slice CP, ADR-0029 §3, §7), and nobody's cart yet.
fn wheels_scene() -> (Scene, usize) {
    use civ_land::ways::{CART, Keeper, Rank, Segment, Surface, WALK, Way};
    let (mut sc, stone) = stone_scene();
    let (buyer, seller) = (sc.buyer, sc.seller);
    let sim = &mut sc.sim;
    let map = sim.map();
    let cell = |at: (f32, f32)| civ_agents::population::cell_of(map, at) as u32;
    let home = sim.people().household(buyer).expect("buyer").home;
    let door = sim.people().household(seller).expect("seller").home;
    let (from, to) = (cell(home), cell(door));
    let handcart = sim
        .rules()
        .catalog
        .vehicle_index("core:vehicle/handcart")
        .expect("a handcart");
    // The way a loaded handcart could take both ways over open ground, a deck over each stream it
    // crosses: no grade steeper than its puller can climb with a load, up or down.
    let v = sim.rules().catalog.vehicles[handcart].clone();
    let walk = sim.rules().people.nav.tobler_ms(0.0);
    let loaded = civ_land::carting::Wheels {
        brake_grade: 0.08,
        ..v.wheels(v.payload_kg, walk)
    };
    let mut decks: Vec<(u32, f32)> = (0..map.width * map.height)
        .filter(|&c| map.water[c as usize] == civ_world::WATER_RIVER)
        .map(|c| (c, civ_land::carting::deck_height(map, c)))
        .collect();
    decks.sort_unstable_by_key(|&(c, _)| c);
    let terrain = civ_land::carting::Terrain {
        elevation: &map.elevation,
        water: &map.water,
        decks: &decks,
        eased: &[],
        width: map.width,
        height: map.height,
        cell_m: f64::from(map.cell_size_m),
    };
    let open = |c: u32| match map.water.get(c as usize) {
        Some(&civ_world::WATER_LAND) | Some(&civ_world::WATER_RIVER) => Some(loaded.trail_c),
        _ => None,
    };
    let cells = terrain
        .route(&loaded, &open, &[from], &[to])
        .expect("a way a loaded handcart could take between the camps")
        .cells;
    // Decks over the stream cells it crosses, and over those beside a corner it cuts, so no
    // diagonal step squeezes past open water.
    let river = |c: u32| map.water[c as usize] == civ_world::WATER_RIVER;
    let w = map.width;
    let mut wades: Vec<(u32, [u32; 2])> = Vec::new();
    for (i, &c) in cells.iter().enumerate() {
        if river(c) {
            wades.push((c, [cells[i - 1], cells[i + 1]]));
        }
        if let Some(&n) = cells.get(i + 1)
            && n % w != c % w
            && n / w != c / w
        {
            for side in [(n / w) * w + c % w, (c / w) * w + n % w] {
                if river(side) {
                    wades.push((side, [c, n]));
                }
            }
        }
    }
    wades.sort_unstable_by_key(|&(c, _)| c);
    wades.dedup_by_key(|&mut (c, _)| c);
    let system = sim
        .rules()
        .catalog
        .bridge_index("core:bridge/log_beam")
        .expect("a bridge system") as u16;
    let now = sim.now();
    for &(c, banks) in &wades {
        let id = sim.allocate_id_for_tests();
        let land = sim.land_mut_for_tests();
        land.crossings.list.push(civ_land::crossings::Crossing {
            id,
            system,
            banks,
            cells: vec![c],
            span_m: 8.0,
            members: 6,
            diameter_cm: 25.0,
            quality: 1.0,
            loss: 0.0,
            owner: civ_land::crossings::CrossingOwner::Household(buyer),
            labour_h: 0.0,
            skill_h: 0.0,
            begun: now,
            state: civ_land::crossings::CrossingState::Open {
                since: now.day_index(),
            },
            shares: Vec::new(),
            crew: (0, 0),
        });
        land.crossings.changed();
    }
    sim.lay_decks_for_tests();
    let way = sim.allocate_id_for_tests();
    let today = sim.now().day_index();
    let land = sim.land_mut_for_tests();
    land.ways.add(Way {
        id: way,
        begun: today,
        segments: vec![Segment {
            cells,
            corridor_m: 4.0,
            built_m: 2.5,
            usable_m: 2.5,
            surface: Surface::Cleared,
            keeper: Keeper::Household(buyer),
            kept: today,
        }],
        modes: WALK | CART,
        trips: 0.0,
        trips_day: today,
        rank: Rank::Lane,
        track: None,
    });
    (sc, stone)
}

#[test]
fn a_household_with_a_handcart_fetches_a_cart_load_on_a_way_carried_home_in_transit() {
    let (sc, stone, cart) = cart_scene();
    let Scene {
        mut sim,
        a,
        b,
        seller,
        buyer,
        ..
    } = sc;
    let carry = sim.rules().people.household.carry_kg;
    let door = sim.land().carts.list[0].at;
    // At its review it weighs the trip on foot and by cart, and the cart brings more for the
    // hours.
    past_review(&mut sim, buyer);
    let errand = *sim
        .people()
        .reports
        .errands
        .get(&buyer)
        .expect("an errand is planned");
    let way = errand.by_cart.expect("by cart");
    assert_eq!((errand.seller, errand.market, way.cart), (seller, b, cart));
    assert!(errand.by_boat.is_none());
    assert!(
        f64::from(errand.units) > carry * 2.0 && errand.units <= 150.0,
        "a cart's load: {errand:?}"
    );
    saves_and_goes_on_alike(&mut sim, 60);
    let since = sim.now();
    let held_before = sim.people().household(buyer).expect("buyer").stores[stone];
    // Someone pulls the cart there, buys a cart's load, and it is in transit until it is
    // unloaded at home; the cart stands at the door again.
    let mut loaded = 0.0f64;
    let mut hauled = false;
    let mut trade = None;
    let grain = good(&sim, "core:good/grain");
    for _ in 0..7 * 24 * 6 {
        // The seller keeps offering toolstone, and only that, until it is bought: what the buyer
        // would buy there for itself comes first (M5b slice AQ), and is not this test's.
        if trade.is_none() {
            if let Some((_, h)) = sim
                .people_mut_for_tests()
                .households
                .iter_mut()
                .find(|(_, h)| h.id == seller)
            {
                h.offers.clear();
            }
            offer_stone(&mut sim, seller, stone, grain);
        }
        sim.advance_minutes(10).expect("advances");
        hauled |= sim.people().people.iter().any(|(_, p)| {
            p.household == buyer
                && p.trip.is_some()
                && matches!(
                    p.act.steps.get(usize::from(p.act.step)),
                    Some(civ_agents::Step::Haul { .. })
                )
        });
        for c in &sim.people().consignments {
            assert_eq!((c.owner, c.boat, c.from, c.to), (buyer, cart, b, a));
            loaded = loaded.max(c.stores[stone]);
        }
        trade = trade.or_else(|| {
            bought_by(&sim, b, a)
                .into_iter()
                .find(|t| t.buyer == buyer && t.at > since && usize::from(t.good) == stone)
        });
        if trade.is_some() && sim.people().consignments.is_empty() && loaded > 0.0 {
            break;
        }
    }
    assert!(hauled, "someone pulled the cart");
    let trade = trade.expect("the errand was run");
    assert_eq!((trade.seller, usize::from(trade.good)), (seller, stone));
    assert!(f64::from(trade.units) > carry * 2.0, "{trade:?}");
    assert!(loaded > carry * 2.0, "carried in transit: {loaded}");
    assert!(sim.people().consignments.is_empty(), "unloaded at home");
    let held = sim.people().household(buyer).expect("buyer").stores[stone];
    assert!(
        held - held_before > carry * 2.0,
        "the load is in the store: {held_before} then {held}"
    );
    assert_eq!(sim.land().carts.list[0].at, door, "the cart is home");
    assert!(sim.people().problems(u64::MAX, usize::MAX).is_empty());
    saves_and_goes_on_alike(&mut sim, 60);
}

#[test]
fn a_household_that_finds_a_cart_would_save_it_more_than_it_takes_makes_one_and_fetches_by_it() {
    let (sc, stone) = wheels_scene();
    let Scene {
        mut sim,
        seller,
        buyer,
        ..
    } = sc;
    let handcart = sim
        .rules()
        .catalog
        .vehicle_index("core:vehicle/handcart")
        .expect("a handcart");
    // A smaller labour than the content's, so the test runs in a day or two.
    let rules = sim.rules_mut_for_tests().expect("rules of its own");
    rules.catalog.vehicles[handcart].labour_h = 8.0;
    let material = rules.catalog.vehicles[handcart].material_kg;
    // Someone of the household knows wheels on an axle (the observer's introduction), and it
    // holds an axe and timber enough for it beside what its building takes.
    let who = sim
        .people()
        .households
        .iter()
        .find(|(_, x)| x.id == buyer)
        .and_then(|(_, x)| x.members.first().copied())
        .expect("a member");
    sim.introduce_technique(who, "core:technique/jointed_frame", false)
        .expect("introduced");
    sim.introduce_technique(who, "core:technique/wheel_and_axle", false)
        .expect("introduced");
    set(
        &mut sim,
        buyer,
        &[
            ("core:good/axe", 2.0),
            ("core:good/timber", material + 1000.0),
        ],
    );
    let timber = good(&sim, "core:good/timber");
    let grain = good(&sim, "core:good/grain");
    // At its review it plans the errand on foot, and finds a cart would bring far more.
    assert!(sim.land().carts.list.is_empty());
    past_review(&mut sim, buyer);
    let errand = *sim
        .people()
        .reports
        .errands
        .get(&buyer)
        .expect("an errand is planned");
    assert!(errand.by_cart.is_none(), "no cart yet: {errand:?}");
    let begun = sim.land().carts.list.clone();
    assert_eq!(begun.len(), 1, "a cart begun");
    let c = &begun[0];
    let door = civ_agents::population::cell_of(
        sim.map(),
        sim.people().household(buyer).expect("buyer").home,
    ) as u32;
    assert_eq!(
        (c.owner, c.at, usize::from(c.vehicle)),
        (buyer, door, handcart)
    );
    assert!(!c.made() && c.work_h == 0.0 && (c.labour_h - 8.0).abs() < 1e-3);
    assert!(
        f64::from(c.saves_h_year) * sim.rules().catalog.vehicles[handcart].life_years > 8.0,
        "worth more than it takes: {c:?}"
    );
    // Its timber came out of the store.
    let used = sim
        .people()
        .household(buyer)
        .expect("buyer")
        .flows
        .get(civ_agents::person::Flow::Used, timber);
    assert!(used >= material - 1e-6, "the timber is used: {used}");
    let cart = c.id;
    // Saved and loaded while it is being made, the world goes on alike.
    saves_and_goes_on_alike(&mut sim, 60);
    // Its people work on it at the door until it is made; then the chronicle says so.
    let mut worked = false;
    for _ in 0..20 * 24 * 6 {
        offer_stone(&mut sim, seller, stone, grain);
        sim.advance_minutes(10).expect("advances");
        worked |= sim.people().people.iter().any(|(_, p)| {
            p.household == buyer && p.act.target == civ_agents::person::Target::Boat(cart)
        });
        if sim
            .land()
            .carts
            .list
            .iter()
            .any(|c| c.id == cart && c.made())
        {
            break;
        }
    }
    assert!(worked, "someone of the household worked on it");
    let made = sim
        .land()
        .carts
        .list
        .iter()
        .find(|c| c.id == cart)
        .expect("the cart");
    assert!(made.made() && made.at == door, "made at the door: {made:?}");
    assert!(
        sim.people()
            .chronicle
            .iter()
            .any(|e| e.kind == civ_agents::ChronicleKind::CartMade),
        "the chronicle tells it"
    );
    assert_eq!(sim.land().carts.of(buyer).count(), 1, "no second one");
    // An errand it plans now goes by the cart it made, its neighbours wanting toolstone as they
    // did.
    let a = sim
        .people()
        .household(buyer)
        .and_then(|x| x.settlement)
        .expect("home");
    let mut by_cart = None;
    for _ in 0..12 {
        // The seller has toolstone again, and the buyer has word of it, as at the start: what
        // was fetched on foot meanwhile may have emptied its door, and been seen so.
        offer_stone(&mut sim, seller, stone, grain);
        plant_reports(&mut sim, buyer, seller, stone);
        set(&mut sim, buyer, &[("core:good/toolstone", 0.0)]);
        if let Some((_, x)) = sim
            .people_mut_for_tests()
            .households
            .iter_mut()
            .find(|(_, x)| x.id == buyer)
        {
            x.offers.retain(|o| usize::from(o.good) != stone);
        }
        sim.people_mut_for_tests()
            .markets
            .iter_mut()
            .find(|m| m.settlement == a)
            .expect("the buyer's market")
            .record_unmet(stone, 300.0, 300.0 * 2.0);
        past_review(&mut sim, buyer);
        by_cart = sim
            .people()
            .reports
            .errands
            .get(&buyer)
            .and_then(|e| e.by_cart);
        if by_cart.is_some() {
            break;
        }
    }
    assert_eq!(
        by_cart.map(|w| w.cart),
        Some(cart),
        "an errand by the cart it made"
    );
    assert!(sim.people().problems(u64::MAX, usize::MAX).is_empty());
    saves_and_goes_on_alike(&mut sim, 60);
}

#[test]
fn carts_meet_by_clearance_where_a_way_is_too_narrow_for_two() {
    use civ_agents::traffic::Facility;
    let (sc, _stone) = wheels_scene();
    let Scene {
        mut sim,
        seller,
        buyer,
        ..
    } = sc;
    // The way from the buyer's door to the seller's is narrowed below two carts' width.
    {
        let land = sim.land_mut_for_tests();
        for w in &mut land.ways.list {
            for s in &mut w.segments {
                s.usable_m = 1.5;
            }
        }
        land.ways.changed();
    }
    let handcart = sim
        .rules()
        .catalog
        .vehicle_index("core:vehicle/handcart")
        .expect("a handcart") as u16;
    let home = |sim: &Sim, h: PermanentId| sim.people().household(h).expect("household").home;
    let (buyer_door, seller_door) = (home(&sim, buyer), home(&sim, seller));
    let members = |sim: &Sim, h: PermanentId| {
        sim.people()
            .household(h)
            .expect("household")
            .members
            .clone()
    };
    let (sellers, buyers) = (members(&sim, seller), members(&sim, buyer));
    assert!(sellers.len() >= 2 && buyers.len() >= 2, "two of each");
    // Four carts: one of each household at each door, each with one of its people beside it.
    let today = sim.now().day_index();
    let put = |sim: &mut Sim, owner: PermanentId, who: PermanentId, at: (f32, f32)| {
        let cell = civ_agents::population::cell_of(sim.map(), at) as u32;
        let id = sim.allocate_id_for_tests();
        let land = sim.land_mut_for_tests();
        land.carts.list.push(civ_land::boats::Boat {
            id,
            vehicle: handcart,
            owner,
            at: cell,
            made: today,
            wear: 0.0,
            labour_h: 0.0,
            work_h: 0.0,
            saves_h_year: 0.0,
            crew: (0, 0),
        });
        land.carts.changed();
        let pop = sim.people_mut_for_tests();
        if let Some((_, p)) = pop.people.iter_mut().find(|(_, p)| p.id == who) {
            p.pos = at;
        }
    };
    put(&mut sim, seller, sellers[0], seller_door);
    put(&mut sim, buyer, buyers[0], seller_door);
    put(&mut sim, buyer, buyers[1], buyer_door);
    put(&mut sim, seller, sellers[1], buyer_door);
    let held = |sim: &Sim, h: PermanentId| -> f32 {
        sim.people()
            .traffic
            .waits
            .get(&h)
            .map(|l| {
                l.iter()
                    .filter(|w| matches!(w.facility, Facility::Narrows(_)))
                    .map(|w| w.minutes)
                    .sum()
            })
            .unwrap_or(0.0)
    };
    let haul = |sim: &mut Sim, who: PermanentId, to: (f32, f32)| {
        sim.with_ctx_for_tests(|pop, ctx| pop.haul_for_tests(ctx, who, to))
    };
    let ends = |sim: &Sim, who: PermanentId| {
        let p = sim
            .people()
            .people
            .iter()
            .find(|(_, p)| p.id == who)
            .map(|(_, p)| p)
            .expect("person");
        let t = p.trip.as_ref().expect("a trip");
        f64::from(t.duration_minutes())
    };
    // The seller's cart sets off for the buyer's door with nobody on the way: no wait.
    assert!(haul(&mut sim, sellers[0], buyer_door));
    assert_eq!(held(&sim, seller), 0.0);
    // The buyer's cart at the seller's door follows it the same way: no wait either.
    assert!(haul(&mut sim, buyers[0], buyer_door));
    assert_eq!(held(&sim, buyer), 0.0);
    let follower = ends(&sim, buyers[0]);
    // The buyer's cart at its own door would meet both coming the other way and wait longer than
    // a quarter-hour: its puller turns back, and the household remembers the wait it would have had.
    assert!(!haul(&mut sim, buyers[1], seller_door));
    let would = held(&sim, buyer);
    assert!(
        f64::from(would) > civ_agents::traffic::TURN_BACK_MIN,
        "turned back: {would}"
    );
    // The seller's cart at the buyer's door, away from its own, waits at the stretch until both
    // have left it, and goes on after: it gets home after the follower got to the buyer's door.
    assert!(haul(&mut sim, sellers[1], seller_door));
    let waited = held(&sim, seller);
    assert!(
        f64::from(waited) > civ_agents::traffic::TURN_BACK_MIN,
        "{waited}"
    );
    assert!(ends(&sim, sellers[1]) > follower + f64::from(waited) * 0.5);
    // Each household holds those waits as the way's losses there too (M8b slice CQ), in hours.
    let lost = |sim: &Sim, h: PermanentId| -> f32 {
        let day = sim.now().day_index();
        sim.people()
            .traffic
            .losses_held(h, day, sim.rules().people.places.use_half_life_days)
            .filter(|l| l.cause == civ_agents::traffic::Cause::Width)
            .map(|l| l.hours)
            .sum()
    };
    assert!((lost(&sim, buyer) - would / 60.0).abs() < 1e-3);
    assert!((lost(&sim, seller) - waited / 60.0).abs() < 1e-3);
    assert!(sim.people().problems(u64::MAX, usize::MAX).is_empty());
    // Saved and loaded with the waits held, the world goes on alike.
    saves_and_goes_on_alike(&mut sim, 60);
}

#[test]
fn a_household_remembers_what_the_climbs_on_its_carts_way_cost_where_each_begins() {
    use civ_agents::traffic::{Cause, LEAST_LOSS_S};
    let (sc, _stone) = wheels_scene();
    let Scene {
        mut sim,
        seller,
        buyer,
        ..
    } = sc;
    let handcart = sim
        .rules()
        .catalog
        .vehicle_index("core:vehicle/handcart")
        .expect("a handcart");
    let home = |sim: &Sim, h: PermanentId| sim.people().household(h).expect("household").home;
    let (from, to) = (home(&sim, buyer), home(&sim, seller));
    let who = sim
        .people()
        .household(buyer)
        .expect("buyer")
        .members
        .first()
        .copied()
        .expect("a member");
    let door = civ_agents::population::cell_of(sim.map(), from) as u32;
    let today = sim.now().day_index();
    let id = sim.allocate_id_for_tests();
    {
        let land = sim.land_mut_for_tests();
        land.carts.list.push(civ_land::boats::Boat {
            id,
            vehicle: handcart as u16,
            owner: buyer,
            at: door,
            made: today,
            wear: 0.0,
            labour_h: 0.0,
            work_h: 0.0,
            saves_h_year: 0.0,
            crew: (0, 0),
        });
        land.carts.changed();
    }
    if let Some((_, p)) = sim
        .people_mut_for_tests()
        .people
        .iter_mut()
        .find(|(_, p)| p.id == who)
    {
        p.pos = from;
    }
    // A weak puller, so the village's small rises cost the cart what a steep hill would cost a
    // strong one.
    let rules = sim.rules_mut_for_tests().expect("rules of its own");
    rules.catalog.vehicles[handcart].power_w /= 20.0;
    // The climbs on the way the empty cart will take, as the haul will find them.
    let walk = sim.rules().people.nav.tobler_ms(0.0);
    let wheels = sim.rules().catalog.vehicles[handcart].wheels(0.0, walk);
    let (route, _) = sim
        .land()
        .cart_way(sim.map(), &wheels, from, to)
        .expect("a way for wheels");
    // Held in cell order.
    let mut climbs: Vec<(u32, f64)> = sim
        .land()
        .cart_climbs(sim.map(), &wheels, &route.cells)
        .into_iter()
        .filter(|&(_, s)| s >= LEAST_LOSS_S)
        .collect();
    climbs.sort_by_key(|&(c, _)| c);
    assert!(!climbs.is_empty(), "the way climbs somewhere");
    assert!(sim.with_ctx_for_tests(|pop, ctx| pop.haul_for_tests(ctx, who, to)));
    let day = sim.now().day_index();
    let half = sim.rules().people.places.use_half_life_days;
    let held: Vec<(u32, f32)> = sim
        .people()
        .traffic
        .losses_held(buyer, day, half)
        .filter(|l| l.cause == Cause::Grade)
        .map(|l| (l.cell, l.hours))
        .collect();
    assert_eq!(held.len(), climbs.len(), "{held:?} against {climbs:?}");
    for ((c, h), (cc, s)) in held.iter().zip(&climbs) {
        assert_eq!(c, cc);
        assert!((f64::from(*h) - s / 3600.0).abs() < 1e-6);
    }
    assert!(sim.people().problems(u64::MAX, usize::MAX).is_empty());
    saves_and_goes_on_alike(&mut sim, 60);
}

#[test]
fn a_household_lays_a_way_where_its_carts_drag_on_worn_trail_and_its_carts_then_roll_easier() {
    use civ_agents::traffic::Cause;
    let (sc, _stone) = wheels_scene();
    let Scene {
        mut sim,
        seller,
        buyer,
        ..
    } = sc;
    // The way between the two doors is a worn trail: nobody has laid a way there.
    let today = sim.now().day_index();
    {
        let paths = sim.rules().land.paths;
        let land = sim.land_mut_for_tests();
        let cells: Vec<(u32, f32)> = land
            .ways
            .list
            .iter()
            .flat_map(|w| w.segments.iter().flat_map(|s| s.cells.iter().copied()))
            .map(|c| (c, 1.0))
            .collect();
        land.ways = Default::default();
        land.wear.hold(&cells, today, &paths);
        land.wear.survey(today, &paths);
    }
    let handcart = sim
        .rules()
        .catalog
        .vehicle_index("core:vehicle/handcart")
        .expect("a handcart");
    let home = |sim: &Sim, h: PermanentId| sim.people().household(h).expect("household").home;
    let (from, to) = (home(&sim, buyer), home(&sim, seller));
    let who = sim.people().household(buyer).expect("buyer").members[0];
    let door = civ_agents::population::cell_of(sim.map(), from) as u32;
    let id = sim.allocate_id_for_tests();
    {
        let land = sim.land_mut_for_tests();
        land.carts.list.push(civ_land::boats::Boat {
            id,
            vehicle: handcart as u16,
            owner: buyer,
            at: door,
            made: today,
            wear: 0.0,
            labour_h: 0.0,
            work_h: 0.0,
            saves_h_year: 0.0,
            crew: (0, 0),
        });
        land.carts.changed();
    }
    if let Some((_, p)) = sim
        .people_mut_for_tests()
        .people
        .iter_mut()
        .find(|(_, p)| p.id == who)
    {
        p.pos = from;
    }
    // A weak puller, so the trail's roughness costs the cart what a load would cost a strong one.
    sim.rules_mut_for_tests()
        .expect("rules of its own")
        .catalog
        .vehicles[handcart]
        .power_w /= 20.0;
    let walk = sim.rules().people.nav.tobler_ms(0.0);
    let wheels = sim.rules().catalog.vehicles[handcart].wheels(0.0, walk);
    let (route, _) = sim
        .land()
        .cart_way(sim.map(), &wheels, from, to)
        .expect("a way for wheels");
    let roughs = sim.land().cart_roughs(sim.map(), &wheels, &route.cells);
    assert!(roughs.len() > 3, "{roughs:?}");
    // Each haul over it is remembered cell by cell, at what each cell cost beyond a way. A
    // season's hauls: a few would not repay the clearing as well as the household's other work.
    let hauls = 150;
    for _ in 0..hauls {
        assert!(sim.with_ctx_for_tests(|pop, ctx| pop.haul_for_tests(ctx, who, to)));
    }
    let half = sim.rules().people.places.use_half_life_days;
    let held: Vec<(u32, f32)> = sim
        .people()
        .traffic
        .losses_held(buyer, today, half)
        .filter(|l| l.cause == Cause::Rough)
        .map(|l| (l.cell, l.hours))
        .collect();
    assert_eq!(held.len(), roughs.len(), "{held:?} against {roughs:?}");
    for ((c, h), (cc, s)) in held.iter().zip(&roughs) {
        assert_eq!(c, cc);
        let want = f64::from(hauls) * s / 3600.0;
        assert!(
            (f64::from(*h) - want).abs() < 1e-3 * want,
            "{h} against {want}"
        );
    }
    // At its review the household lays a way over the near part of that trail, marked out for
    // now: a tread wide once cleared.
    sim.with_ctx_for_tests(|pop, ctx| pop.review_way_work_for_tests(ctx, buyer));
    let way = sim
        .land()
        .ways
        .list
        .iter()
        .find(|w| {
            w.segments
                .iter()
                .any(|s| s.keeper == civ_land::ways::Keeper::Household(buyer))
        })
        .cloned()
        .expect("a way laid");
    let s = &way.segments[0];
    assert!(!s.cells.is_empty());
    assert!(
        s.cells.iter().all(|c| roughs.iter().any(|r| r.0 == *c)),
        "{s:?}"
    );
    assert!(
        (s.corridor_m - 1.2).abs() < 1e-6 && s.built_m < 0.1,
        "{s:?}"
    );
    // Saved and loaded while it is being laid, the world goes on alike.
    saves_and_goes_on_alike(&mut sim, 60);
    // Its people clear it until it is a tread wide, within the year, as the field work and the
    // rest of the household's life leave them time.
    let mut worked = false;
    for _ in 0..365 * 24 * 6 {
        sim.advance_minutes(10).expect("advances");
        worked |= sim.people().people.iter().any(|(_, p)| {
            p.household == buyer && p.act.target == civ_agents::person::Target::Way(way.id)
        });
        let done = sim
            .land()
            .ways
            .list
            .iter()
            .find(|w| w.id == way.id)
            .is_some_and(|w| w.segments[0].built_m + 1e-3 >= w.segments[0].corridor_m);
        if done {
            break;
        }
    }
    assert!(worked, "someone of the household worked on it");
    let laid = sim
        .land()
        .ways
        .list
        .iter()
        .find(|w| w.id == way.id)
        .cloned()
        .expect("the way");
    assert!((laid.segments[0].usable_m - 1.2).abs() < 1e-3, "{laid:?}");
    // The cart rolls there now as on a way, and its trail costs nothing there beyond one.
    for &c in &laid.segments[0].cells {
        let (res, _) = sim
            .land()
            .cart_going(sim.map(), c, &wheels)
            .expect("wheels go there");
        assert!((res - wheels.way_c).abs() < 1e-9, "{c}: {res}");
    }
    let after = sim.land().cart_roughs(sim.map(), &wheels, &route.cells);
    assert!(
        after.iter().all(|r| !laid.segments[0].cells.contains(&r.0)),
        "{after:?}"
    );
    assert!(sim.people().problems(u64::MAX, usize::MAX).is_empty());
}

/// [`wheels_scene`] with the way between the two doors a worn trail no way is laid on, each
/// household a handcart at its door, and the buyer's cart turned back `turns` times at the
/// trail's single-cart stretch by the seller's on it: the scene, the handcart's index, and the
/// stretch's middle cell, where the buyer's household holds the waits.
fn carts_wait_scene(turns: usize) -> (Sim, PermanentId, PermanentId, usize, u32) {
    use civ_agents::traffic::Cause;
    let (sc, _stone) = wheels_scene();
    let Scene {
        mut sim,
        seller,
        buyer,
        ..
    } = sc;
    // The way between the two doors is a worn trail, a cart's width and a half wide: nobody has
    // laid a way there.
    let today = sim.now().day_index();
    {
        let paths = sim.rules().land.paths;
        let land = sim.land_mut_for_tests();
        let cells: Vec<(u32, f32)> = land
            .ways
            .list
            .iter()
            .flat_map(|w| w.segments.iter().flat_map(|s| s.cells.iter().copied()))
            .map(|c| (c, 1.0))
            .collect();
        land.ways = Default::default();
        land.wear.hold(&cells, today, &paths);
        land.wear.survey(today, &paths);
    }
    let handcart = sim
        .rules()
        .catalog
        .vehicle_index("core:vehicle/handcart")
        .expect("a handcart");
    let home = |sim: &Sim, h: PermanentId| sim.people().household(h).expect("household").home;
    let (buyer_door, seller_door) = (home(&sim, buyer), home(&sim, seller));
    let first =
        |sim: &Sim, h: PermanentId| sim.people().household(h).expect("household").members[0];
    let (s0, b0) = (first(&sim, seller), first(&sim, buyer));
    let put = |sim: &mut Sim, owner: PermanentId, who: PermanentId, at: (f32, f32)| {
        let cell = civ_agents::population::cell_of(sim.map(), at) as u32;
        let id = sim.allocate_id_for_tests();
        let land = sim.land_mut_for_tests();
        land.carts.list.push(civ_land::boats::Boat {
            id,
            vehicle: handcart as u16,
            owner,
            at: cell,
            made: today,
            wear: 0.0,
            labour_h: 0.0,
            work_h: 0.0,
            saves_h_year: 0.0,
            crew: (0, 0),
        });
        land.carts.changed();
        if let Some((_, p)) = sim
            .people_mut_for_tests()
            .people
            .iter_mut()
            .find(|(_, p)| p.id == who)
        {
            p.pos = at;
        }
    };
    put(&mut sim, seller, s0, seller_door);
    put(&mut sim, buyer, b0, buyer_door);
    let haul = |sim: &mut Sim, who: PermanentId, to: (f32, f32)| {
        sim.with_ctx_for_tests(|pop, ctx| pop.haul_for_tests(ctx, who, to))
    };
    // The seller's cart sets off on the trail; the buyer's, meeting it there, turns back at its
    // door, and its household holds the wait at the stretch's middle. It happens again and
    // again: one turning back is not worth a day's clearing, a season of them is.
    assert!(haul(&mut sim, s0, buyer_door));
    for _ in 0..turns {
        assert!(!haul(&mut sim, b0, seller_door), "turned back");
    }
    let half = sim.rules().people.places.use_half_life_days;
    let held: Vec<(u32, f32)> = sim
        .people()
        .traffic
        .losses_held(buyer, today, half)
        .filter(|l| l.cause == Cause::Width)
        .map(|l| (l.cell, l.hours))
        .collect();
    assert_eq!(held.len(), 1, "{held:?}");
    let middle = held[0].0;
    (sim, buyer, seller, handcart, middle)
}

#[test]
fn a_household_makes_a_passing_place_where_its_carts_wait_and_two_carts_then_pass_there() {
    let (mut sim, buyer, _seller, handcart, middle) = carts_wait_scene(20);
    // At its review the household begins a passing place there, a trail's tread wide for now.
    sim.with_ctx_for_tests(|pop, ctx| pop.review_way_work_for_tests(ctx, buyer));
    let way = sim
        .land()
        .ways
        .list
        .iter()
        .find(|w| {
            w.segments
                .iter()
                .any(|s| s.keeper == civ_land::ways::Keeper::Household(buyer))
        })
        .cloned()
        .expect("a passing place begun");
    let s = &way.segments[0];
    assert_eq!(s.cells, vec![middle]);
    assert!(
        (s.built_m - 1.2).abs() < 1e-6 && (s.corridor_m - 2.0).abs() < 1e-6,
        "{s:?}"
    );
    // No second one while it is being made.
    sim.with_ctx_for_tests(|pop, ctx| pop.review_way_work_for_tests(ctx, buyer));
    assert_eq!(sim.land().ways.list.len(), 1);
    // Saved and loaded while it is being made, the world goes on alike.
    saves_and_goes_on_alike(&mut sim, 60);
    // Its people clear it until it is two carts wide.
    let mut worked = false;
    for _ in 0..20 * 24 * 6 {
        sim.advance_minutes(10).expect("advances");
        worked |= sim.people().people.iter().any(|(_, p)| {
            p.household == buyer && p.act.target == civ_agents::person::Target::Way(way.id)
        });
        let done = sim
            .land()
            .ways
            .list
            .iter()
            .find(|w| w.id == way.id)
            .is_some_and(|w| w.segments[0].built_m + 1e-3 >= w.segments[0].corridor_m);
        if done {
            break;
        }
    }
    assert!(worked, "someone of the household worked on it");
    let made = sim
        .land()
        .ways
        .list
        .iter()
        .find(|w| w.id == way.id)
        .cloned()
        .expect("the passing place");
    assert!((made.segments[0].usable_m - 2.0).abs() < 1e-3, "{made:?}");
    // Two carts pass there now: the stretch is no longer one for a single cart at its middle.
    let walk = sim.rules().people.nav.tobler_ms(0.0);
    let wheels = sim.rules().catalog.vehicles[handcart].wheels(0.0, walk);
    let (_, room) = sim
        .land()
        .cart_going(sim.map(), middle, &wheels)
        .expect("wheels go there");
    assert!(!wheels.single_file(room), "{room}");
    // A household's own passing place is not the chronicle's: only one a gathering asked for.
    assert!(way_entries(&sim).is_empty());
    assert!(sim.people().problems(u64::MAX, usize::MAX).is_empty());
}

#[test]
fn a_passing_place_the_gathering_asks_for_is_cleared_by_the_households_shares_of_its_work() {
    use civ_agents::polity::{IssueKind, LawStatus, Outcome, PolicyKind};
    let (mut sim, buyer, _seller, handcart, middle) = carts_wait_scene(20);
    let settlement = sim
        .people()
        .household(buyer)
        .and_then(|x| x.settlement)
        .expect("the buyer's settlement");
    let pi = sim
        .people()
        .polities
        .iter()
        .position(|p| p.holds(Some(settlement)))
        .expect("its polity");
    // The settlement's people could clear a passing place together where the buyer's cart
    // waited: the strip that widens the trail to two carts, sparing the buyer's household half
    // its waits there.
    let (cell, labour_h, saves) = sim
        .with_ctx_for_tests(|pop, ctx| pop.public_way_for_tests(ctx, settlement))
        .expect("a passing place to clear together");
    assert_eq!(cell, middle);
    assert!((1.0..100.0).contains(&labour_h), "{labour_h}");
    assert_eq!(saves.len(), 1, "{saves:?}");
    assert_eq!(saves[0].0, buyer);
    // A law to clear it would bring the buyer's household more than any other of the
    // settlement's, which would only give its share of the work.
    let gains = sim.with_ctx_for_tests(|pop, ctx| {
        pop.site_gains_for_tests(ctx, settlement, PolicyKind::BuildWay, middle)
    });
    let gain = |h: PermanentId| gains.iter().find(|g| g.0 == h).expect("weighed").1;
    assert!(gains.len() >= 2, "{gains:?}");
    assert!(
        gains.iter().all(|g| g.0 == buyer || g.1 < gain(buyer)),
        "{gains:?}"
    );
    // Someone proposes that the polity clear it, for its carts waited there: the law names its
    // cell and keeps what each household reckoned it would spare it.
    sim.people_mut_for_tests().every_adult_deliberates = true;
    let mut proposed = None;
    for _ in 0..12 {
        {
            let pop = sim.people_mut_for_tests();
            pop.polities[pi].gathering = None;
            for l in &mut pop.polities[pi].laws {
                if l.status == LawStatus::Proposed {
                    l.status = LawStatus::Rejected;
                }
            }
        }
        sim.with_ctx_for_tests(|pop, ctx| pop.review_for_tests(ctx, settlement));
        match sim.people().polities[pi].agenda().cloned() {
            Some(l) if l.kind == PolicyKind::BuildWay => {
                proposed = Some(l);
                break;
            }
            Some(_) => continue,
            None => break,
        }
    }
    let law = proposed.expect("a passing place proposed");
    assert_eq!(law.issue, IssueKind::CartsWait);
    let id = law.id;
    let site = sim.people().polities[pi]
        .way_site_of(id)
        .expect("its site recorded");
    assert_eq!((site.cell, site.work), (middle, None));
    assert!(sim.people().polities[pi].way_saves_of(id, buyer) > 0.0);
    // The gathering passed it: a law in force, known to every adult of the settlement; the
    // polity lays it out.
    let adults: Vec<PermanentId> = sim
        .people()
        .people
        .iter()
        .filter(|(_, p)| {
            p.age_years(sim.now()) >= 16.0
                && sim
                    .people()
                    .household(p.household)
                    .is_some_and(|x| x.settlement == Some(settlement))
        })
        .map(|(_, p)| p.id)
        .collect();
    {
        let today = sim.now().day_index();
        let pop = sim.people_mut_for_tests();
        pop.every_adult_deliberates = false;
        let p = &mut pop.polities[pi];
        p.gathering = None;
        let l = p.laws.iter_mut().find(|l| l.id == id).expect("the law");
        l.status = LawStatus::InForce;
        l.outcome = Some(Outcome::Passed);
        l.known = adults.iter().map(|&a| (a, today)).collect();
    }
    let words = sim.people().polities[pi].words_of(
        &sim.people().polities[pi]
            .laws
            .last()
            .expect("the law")
            .clone(),
        &sim.rules().catalog.policies,
        &|_| String::new(),
    );
    assert!(words.contains("passing place"), "{words}");
    sim.with_ctx_for_tests(|pop, ctx| pop.begin_public_way_for_tests(ctx, pi, id));
    let polity = sim.people().polities[pi].id;
    let way = sim
        .land()
        .ways
        .list
        .iter()
        .find(|w| {
            w.segments
                .iter()
                .any(|s| s.keeper == civ_land::ways::Keeper::Polity(polity))
        })
        .cloned()
        .expect("the polity's passing place laid out");
    assert_eq!(way.segments[0].cells, vec![middle]);
    assert_eq!(
        sim.people().polities[pi]
            .way_site_of(id)
            .and_then(|s| s.work),
        Some(way.id)
    );
    // No second one while it is being cleared, by the polity or the household.
    assert!(
        sim.with_ctx_for_tests(|pop, ctx| pop.public_way_for_tests(ctx, settlement))
            .is_none()
    );
    sim.with_ctx_for_tests(|pop, ctx| pop.review_way_work_for_tests(ctx, buyer));
    assert_eq!(sim.land().ways.list.len(), 1);
    // Saved and loaded while it is being cleared, the world goes on alike.
    saves_and_goes_on_alike(&mut sim, 60);
    // Its people give their households' shares as they choose, until it is two carts wide.
    for _ in 0..30 * 24 * 6 {
        sim.advance_minutes(10).expect("advances");
        let done = sim
            .land()
            .ways
            .list
            .iter()
            .find(|w| w.id == way.id)
            .is_some_and(|w| w.segments[0].built_m + 1e-3 >= w.segments[0].corridor_m);
        if done {
            break;
        }
    }
    let made = sim
        .land()
        .ways
        .list
        .iter()
        .find(|w| w.id == way.id)
        .cloned()
        .expect("the passing place");
    let given = sim.people().polities[pi].way_given.clone();
    assert!(
        (made.segments[0].usable_m - 2.0).abs() < 1e-3,
        "{made:?}, {given:?}"
    );
    let total: f32 = given.iter().filter(|g| g.0 == id).map(|g| g.2).sum();
    assert!(
        (f64::from(total) - labour_h).abs() < 0.05 * labour_h,
        "{total} of {labour_h}: {given:?}"
    );
    // Two carts pass there now.
    let walk = sim.rules().people.nav.tobler_ms(0.0);
    let wheels = sim.rules().catalog.vehicles[handcart].wheels(0.0, walk);
    let (_, room) = sim
        .land()
        .cart_going(sim.map(), middle, &wheels)
        .expect("wheels go there");
    assert!(!wheels.single_file(room), "{room}");
    assert!(sim.people().problems(u64::MAX, usize::MAX).is_empty());
}

/// The chronicle's entries about ways, oldest first.
fn way_entries(sim: &Sim) -> Vec<civ_agents::ChronicleEvent> {
    sim.people()
        .chronicle
        .iter()
        .filter(|e| e.kind == civ_agents::ChronicleKind::Way)
        .cloned()
        .collect()
}

#[test]
fn a_passing_place_the_gathering_asked_for_is_told_in_the_chronicle_once_it_is_cleared() {
    use civ_agents::polity::{LawStatus, Outcome, PolicyKind};
    let (mut sim, buyer, _seller, _handcart, middle) = carts_wait_scene(20);
    let settlement = sim
        .people()
        .household(buyer)
        .and_then(|x| x.settlement)
        .expect("the buyer's settlement");
    let pi = sim
        .people()
        .polities
        .iter()
        .position(|p| p.holds(Some(settlement)))
        .expect("its polity");
    let (_, labour_h, _) = sim
        .with_ctx_for_tests(|pop, ctx| pop.public_way_for_tests(ctx, settlement))
        .expect("a passing place to clear together");
    // Its people propose the passing place, as the gathering's test above has it, and it passes.
    sim.people_mut_for_tests().every_adult_deliberates = true;
    let mut proposed = None;
    for _ in 0..12 {
        {
            let pop = sim.people_mut_for_tests();
            pop.polities[pi].gathering = None;
            for l in &mut pop.polities[pi].laws {
                if l.status == LawStatus::Proposed {
                    l.status = LawStatus::Rejected;
                }
            }
        }
        sim.with_ctx_for_tests(|pop, ctx| pop.review_for_tests(ctx, settlement));
        match sim.people().polities[pi].agenda().cloned() {
            Some(l) if l.kind == PolicyKind::BuildWay => {
                proposed = Some(l.id);
                break;
            }
            Some(_) => continue,
            None => break,
        }
    }
    let id = proposed.expect("a passing place proposed");
    {
        let pop = sim.people_mut_for_tests();
        pop.every_adult_deliberates = false;
        let p = &mut pop.polities[pi];
        p.gathering = None;
        let l = p.laws.iter_mut().find(|l| l.id == id).expect("the law");
        l.status = LawStatus::InForce;
        l.outcome = Some(Outcome::Passed);
    }
    sim.with_ctx_for_tests(|pop, ctx| pop.begin_public_way_for_tests(ctx, pi, id));
    let way = sim.people().polities[pi]
        .way_site_of(id)
        .and_then(|s| s.work)
        .expect("the polity's passing place laid out");
    // Laid out, and a share of it cleared by the buyer's household: nothing is told yet.
    assert!(way_entries(&sim).is_empty());
    sim.with_ctx_for_tests(|pop, ctx| pop.way_work_for_tests(ctx, buyer, way, 0.4 * labour_h));
    let width = |sim: &Sim| {
        let w = sim
            .land()
            .ways
            .list
            .iter()
            .find(|w| w.id == way)
            .expect("the passing place")
            .segments[0]
            .clone();
        (w.built_m, w.corridor_m)
    };
    let (built, corridor) = width(&sim);
    assert!(built + 1e-3 < corridor, "{built} of {corridor}");
    assert!(way_entries(&sim).is_empty());
    // Another household of the settlement gives the rest: cleared to two carts' width, it is
    // told once, naming the elder of the household that finished it, at the place and the
    // polity's seat, with how far it lies from the hearth.
    let other = sim
        .people()
        .households
        .iter()
        .map(|(_, x)| x)
        .find(|x| x.id != buyer && x.settlement == Some(settlement) && !x.members.is_empty())
        .map(|x| x.id)
        .expect("another household there");
    sim.with_ctx_for_tests(|pop, ctx| pop.way_work_for_tests(ctx, other, way, labour_h));
    let (built, corridor) = width(&sim);
    assert!(built + 1e-3 >= corridor, "{built} of {corridor}");
    let told = way_entries(&sim);
    assert_eq!(told.len(), 1, "{told:?}");
    let e = &told[0];
    let seat = sim.people().polities[pi].settlement;
    assert_eq!(e.settlement, Some(seat));
    assert_eq!(
        e.number,
        f64::from(civ_agents::WayStep::PassingPlaceCleared as u8)
    );
    let at = civ_agents::population::cell_centre(sim.map(), middle as usize);
    assert_eq!(e.place, Some(at));
    assert_eq!(e.people.len(), 1, "{e:?}");
    let elder = e.people[0];
    assert!(
        sim.people()
            .household(other)
            .is_some_and(|x| x.members.contains(&elder)),
        "{e:?}"
    );
    let hearth = sim
        .land()
        .settlements
        .iter()
        .find(|s| s.id == seat)
        .expect("the seat");
    let from = f64::from(at.0 - hearth.hearth_m.0).hypot(f64::from(at.1 - hearth.hearth_m.1));
    assert_eq!(
        e.name,
        format!(
            "{}'s people cleared the passing place their gathering agreed to, {from:.0} m from \
             the hearth, {}'s household finishing it: it is {corridor:.1} m wide, and two carts \
             can pass there.",
            hearth.name,
            sim.people().name_of(elder)
        )
    );
    // Work offered on it now clears nothing and tells nothing more.
    sim.with_ctx_for_tests(|pop, ctx| pop.way_work_for_tests(ctx, buyer, way, labour_h));
    assert_eq!(way_entries(&sim).len(), 1);
    // It saves and loads exactly, the entry with it.
    saves_and_goes_on_alike(&mut sim, 60);
    assert_eq!(way_entries(&sim).len(), 1);
    assert!(sim.people().problems(u64::MAX, usize::MAX).is_empty());
}

/// A passing place the gathering asked for in [`carts_wait_scene`], laid out and cleared to its
/// full width, the buyer's household giving 40 % of its work and another of the settlement the
/// rest (backlog D, sixth item's scene): the world, the buyer, the other household, the polity's
/// index, the law, the way, its cell and the hours clearing it took.
#[allow(clippy::type_complexity)]
fn cleared_public_passing_place() -> (
    Sim,
    PermanentId,
    PermanentId,
    usize,
    PermanentId,
    PermanentId,
    u32,
    f64,
) {
    use civ_agents::polity::{LawStatus, Outcome, PolicyKind};
    let (mut sim, buyer, _seller, _handcart, middle) = carts_wait_scene(20);
    let settlement = sim
        .people()
        .household(buyer)
        .and_then(|x| x.settlement)
        .expect("the buyer's settlement");
    let pi = sim
        .people()
        .polities
        .iter()
        .position(|p| p.holds(Some(settlement)))
        .expect("its polity");
    let (_, labour_h, _) = sim
        .with_ctx_for_tests(|pop, ctx| pop.public_way_for_tests(ctx, settlement))
        .expect("a passing place to clear together");
    sim.people_mut_for_tests().every_adult_deliberates = true;
    let mut proposed = None;
    for _ in 0..12 {
        {
            let pop = sim.people_mut_for_tests();
            pop.polities[pi].gathering = None;
            for l in &mut pop.polities[pi].laws {
                if l.status == LawStatus::Proposed {
                    l.status = LawStatus::Rejected;
                }
            }
        }
        sim.with_ctx_for_tests(|pop, ctx| pop.review_for_tests(ctx, settlement));
        match sim.people().polities[pi].agenda().cloned() {
            Some(l) if l.kind == PolicyKind::BuildWay => {
                proposed = Some(l.id);
                break;
            }
            Some(_) => continue,
            None => break,
        }
    }
    let law = proposed.expect("a passing place proposed");
    {
        let pop = sim.people_mut_for_tests();
        pop.every_adult_deliberates = false;
        let p = &mut pop.polities[pi];
        p.gathering = None;
        let l = p.laws.iter_mut().find(|l| l.id == law).expect("the law");
        l.status = LawStatus::InForce;
        l.outcome = Some(Outcome::Passed);
    }
    sim.with_ctx_for_tests(|pop, ctx| pop.begin_public_way_for_tests(ctx, pi, law));
    let way = sim.people().polities[pi]
        .way_site_of(law)
        .and_then(|s| s.work)
        .expect("the polity's passing place laid out");
    let other = sim
        .people()
        .households
        .iter()
        .map(|(_, x)| x)
        .find(|x| x.id != buyer && x.settlement == Some(settlement) && !x.members.is_empty())
        .map(|x| x.id)
        .expect("another household there");
    sim.with_ctx_for_tests(|pop, ctx| pop.way_work_for_tests(ctx, buyer, way, 0.4 * labour_h));
    sim.with_ctx_for_tests(|pop, ctx| pop.way_work_for_tests(ctx, other, way, labour_h));
    (sim, buyer, other, pi, law, way, middle, labour_h)
}

/// Way `way`'s first segment.
fn first_segment(sim: &Sim, way: PermanentId) -> civ_land::ways::Segment {
    sim.land()
        .ways
        .list
        .iter()
        .find(|w| w.id == way)
        .expect("the way")
        .segments[0]
        .clone()
}

/// The world's ways at the turn of the year in which every way kept today has lain unkept the
/// wild cover's whole years (backlog D, fourteenth item), as the land turns them.
fn grow_over(sim: &mut Sim) {
    let years = sim.rules().land.soil.regrown_years;
    let kept_year = sim
        .land()
        .ways
        .list
        .iter()
        .flat_map(|w| &w.segments)
        .map(|s| civ_land::calendar_year(s.kept))
        .max()
        .expect("a way");
    let year = kept_year + years as i32 + 1;
    let tread = civ_land::carting::TRAIL_TREAD_M as f32;
    sim.land_mut_for_tests().ways.regrow(years, year, tread);
}

#[test]
fn a_passing_place_the_gathering_asked_for_grows_over_unkept_and_its_clearing_again_is_asked() {
    use civ_agents::polity::LawStatus;
    let (mut sim, buyer, other, pi, law, way, middle, labour_h) = cleared_public_passing_place();
    assert_eq!(way_entries(&sim).len(), 1, "cleared, and told so");
    let asked = |sim: &Sim| {
        sim.people().polities[pi]
            .way_site_of(law)
            .expect("the site")
            .labour_h
    };
    let given = |sim: &Sim| sim.people().polities[pi].way_given_all(law);
    assert!((given(&sim) - labour_h).abs() < 1e-3, "{}", given(&sim));
    // Looked over while it stands cleared, nothing is asked.
    sim.with_ctx_for_tests(|pop, ctx| pop.way_keeping_reviews_for_tests(ctx, pi));
    assert_eq!(asked(&sim), labour_h);
    assert_eq!(way_entries(&sim).len(), 1);
    // Unkept the wild cover's years, its margin grows over: a trail's tread again, its built
    // width standing, and two carts no longer pass there.
    grow_over(&mut sim);
    let s = first_segment(&sim, way);
    assert!(s.grown_over(), "{s:?}");
    assert_eq!((s.usable_m, s.built_m), (1.2, 2.0));
    let handcart = sim
        .rules()
        .catalog
        .vehicle_index("core:vehicle/handcart")
        .expect("a handcart");
    let walk = sim.rules().people.nav.tobler_ms(0.0);
    let wheels = sim.rules().catalog.vehicles[handcart].wheels(0.0, walk);
    let room = |sim: &Sim| {
        sim.land()
            .cart_going(sim.map(), middle, &wheels)
            .expect("wheels go there")
            .1
    };
    assert!(wheels.single_file(room(&sim)), "{}", room(&sim));
    // Looked over, its clearing again is asked: the law's work grows by it, each household's
    // share with it, and it is told, at the place and the seat, naming nobody.
    sim.with_ctx_for_tests(|pop, ctx| pop.way_keeping_reviews_for_tests(ctx, pi));
    let again_h = f64::from(s.built_m - s.usable_m)
        * f64::from(sim.map().cell_size_m)
        * sim.rules().land.way_works.clear_h_m2;
    assert!((again_h - labour_h).abs() < 1e-3, "{again_h} {labour_h}");
    assert!(
        (asked(&sim) - (given(&sim) + again_h)).abs() < 1e-6,
        "{} {}",
        asked(&sim),
        given(&sim)
    );
    let told = way_entries(&sim);
    assert_eq!(told.len(), 2, "{told:?}");
    let e = &told[1];
    let seat = sim.people().polities[pi].settlement;
    let at = civ_agents::population::cell_centre(sim.map(), middle as usize);
    assert_eq!(
        e.number,
        f64::from(civ_agents::WayStep::PassingPlaceOvergrown as u8)
    );
    assert_eq!((e.settlement, e.place), (Some(seat), Some(at)));
    assert!(e.people.is_empty(), "{e:?}");
    let hearth = sim
        .land()
        .settlements
        .iter()
        .find(|t| t.id == seat)
        .expect("the seat")
        .clone();
    let from = f64::from(at.0 - hearth.hearth_m.0).hypot(f64::from(at.1 - hearth.hearth_m.1));
    assert_eq!(
        e.name,
        format!(
            "{}'s people found the passing place their gathering agreed to grown over, {from:.0} \
             m from the hearth: clearing it again wants {again_h:.0} hours of work, each \
             household asked its share.",
            hearth.name
        )
    );
    // Looked over again, nothing more is asked or told: it is asked once until done.
    let before = asked(&sim);
    sim.with_ctx_for_tests(|pop, ctx| pop.way_keeping_reviews_for_tests(ctx, pi));
    assert_eq!(asked(&sim), before);
    assert_eq!(way_entries(&sim).len(), 2);
    // Saved and loaded while it is asked, the world goes on alike.
    saves_and_goes_on_alike(&mut sim, 60);
    // Half of it cleared again by the buyer's household tells nothing; it is kept that day.
    sim.with_ctx_for_tests(|pop, ctx| pop.way_work_for_tests(ctx, buyer, way, 0.5 * again_h));
    let s = first_segment(&sim, way);
    assert!((s.usable_m - 1.6).abs() < 1e-3 && s.built_m == 2.0, "{s:?}");
    assert_eq!(s.kept, sim.now().day_index());
    assert_eq!(way_entries(&sim).len(), 2);
    // The other household clears the rest: two carts pass there again, all that was asked has
    // been given, and it is told once, naming the elder of the household that finished it.
    sim.with_ctx_for_tests(|pop, ctx| pop.way_work_for_tests(ctx, other, way, again_h));
    let s = first_segment(&sim, way);
    assert!((s.usable_m - 2.0).abs() < 1e-3 && s.built_m == 2.0, "{s:?}");
    assert!(!wheels.single_file(room(&sim)), "{}", room(&sim));
    assert!(
        (given(&sim) - asked(&sim)).abs() < 1e-3,
        "{} {}",
        given(&sim),
        asked(&sim)
    );
    let told = way_entries(&sim);
    assert_eq!(told.len(), 3, "{told:?}");
    let e = &told[2];
    assert_eq!(
        e.number,
        f64::from(civ_agents::WayStep::PassingPlaceClearedAgain as u8)
    );
    assert_eq!((e.settlement, e.place), (Some(seat), Some(at)));
    assert_eq!(e.people.len(), 1, "{e:?}");
    let elder = e.people[0];
    assert!(
        sim.people()
            .household(other)
            .is_some_and(|x| x.members.contains(&elder)),
        "{e:?}"
    );
    assert_eq!(
        e.name,
        format!(
            "{}'s people cleared the passing place their gathering agreed to again, {from:.0} m \
             from the hearth, {}'s household finishing it: it had grown over, and two carts can \
             pass there again.",
            hearth.name,
            sim.people().name_of(elder)
        )
    );
    // More work clears and tells nothing, and the look over asks nothing.
    let before = (given(&sim), asked(&sim));
    sim.with_ctx_for_tests(|pop, ctx| pop.way_work_for_tests(ctx, buyer, way, again_h));
    sim.with_ctx_for_tests(|pop, ctx| pop.way_keeping_reviews_for_tests(ctx, pi));
    assert_eq!((given(&sim), asked(&sim)), before);
    assert_eq!(way_entries(&sim).len(), 3);
    saves_and_goes_on_alike(&mut sim, 60);
    // With the law that cleared it no longer in force, a passing place grown over again is not
    // looked over: nobody asks its clearing.
    grow_over(&mut sim);
    assert!(first_segment(&sim, way).grown_over());
    {
        let pop = sim.people_mut_for_tests();
        let l = pop.polities[pi]
            .laws
            .iter_mut()
            .find(|l| l.id == law)
            .expect("the law");
        l.status = LawStatus::Superseded;
    }
    let before = asked(&sim);
    sim.with_ctx_for_tests(|pop, ctx| pop.way_keeping_reviews_for_tests(ctx, pi));
    assert_eq!(asked(&sim), before);
    assert_eq!(way_entries(&sim).len(), 3);
    assert!(sim.people().problems(u64::MAX, usize::MAX).is_empty());
}

#[test]
fn a_passing_place_grown_over_after_its_law_ended_is_cleared_again_under_a_new_one() {
    // Backlog D, the fourteenth item's "Not yet": a passing place whose law has ended grows over
    // and nobody keeps it, but its carts still wait there. A new law's site may name it: the
    // clearing again it wants, not a new passing place, and its work clears the way that stands.
    use civ_agents::polity::{LawStatus, Outcome, PolicyKind};
    let (mut sim, buyer, other, pi, law, way, middle, _) = cleared_public_passing_place();
    let settlement = sim.people().polities[pi].settlement;
    grow_over(&mut sim);
    {
        let pop = sim.people_mut_for_tests();
        let l = pop.polities[pi]
            .laws
            .iter_mut()
            .find(|l| l.id == law)
            .expect("the law");
        l.status = LawStatus::Superseded;
    }
    let s = first_segment(&sim, way);
    assert!(s.grown_over(), "{s:?}");
    let again_h = f64::from(s.built_m - s.usable_m)
        * f64::from(sim.map().cell_size_m)
        * sim.rules().land.way_works.clear_h_m2;
    // Where they could clear one together: the grown-over place, at what clearing it again takes.
    let (cell, labour_h, saves) = sim
        .with_ctx_for_tests(|pop, ctx| pop.public_way_for_tests(ctx, settlement))
        .expect("the grown-over passing place to clear together again");
    assert_eq!(cell, middle);
    assert!((labour_h - again_h).abs() < 1e-6, "{labour_h} {again_h}");
    assert!(saves.iter().any(|s| s.0 == buyer), "{saves:?}");
    // A new law proposed for it and passed lays out nothing new: its work is the way that stands.
    let ways_before = sim.land().ways.list.len();
    sim.people_mut_for_tests().every_adult_deliberates = true;
    let mut proposed = None;
    for _ in 0..12 {
        {
            let pop = sim.people_mut_for_tests();
            pop.polities[pi].gathering = None;
            for l in &mut pop.polities[pi].laws {
                if l.status == LawStatus::Proposed {
                    l.status = LawStatus::Rejected;
                }
            }
        }
        sim.with_ctx_for_tests(|pop, ctx| pop.review_for_tests(ctx, settlement));
        match sim.people().polities[pi].agenda().cloned() {
            Some(l) if l.kind == PolicyKind::BuildWay => {
                proposed = Some(l.id);
                break;
            }
            Some(_) => continue,
            None => break,
        }
    }
    let new_law = proposed.expect("a new law for the passing place proposed");
    assert_ne!(new_law, law);
    let site = sim.people().polities[pi]
        .way_site_of(new_law)
        .expect("its site");
    assert_eq!(site.cell, middle);
    assert!((site.labour_h - again_h).abs() < 1e-6, "{site:?}");
    {
        let pop = sim.people_mut_for_tests();
        pop.every_adult_deliberates = false;
        let p = &mut pop.polities[pi];
        p.gathering = None;
        let l = p
            .laws
            .iter_mut()
            .find(|l| l.id == new_law)
            .expect("the law");
        l.status = LawStatus::InForce;
        l.outcome = Some(Outcome::Passed);
    }
    sim.with_ctx_for_tests(|pop, ctx| pop.begin_public_way_for_tests(ctx, pi, new_law));
    assert_eq!(
        sim.people().polities[pi]
            .way_site_of(new_law)
            .and_then(|s| s.work),
        Some(way)
    );
    assert_eq!(
        sim.land().ways.list.len(),
        ways_before,
        "nothing new laid out"
    );
    // Its households clear it again under the new law, told as cleared again.
    let told = way_entries(&sim).len();
    sim.with_ctx_for_tests(|pop, ctx| pop.way_work_for_tests(ctx, buyer, way, 0.5 * again_h));
    sim.with_ctx_for_tests(|pop, ctx| pop.way_work_for_tests(ctx, other, way, again_h));
    let s = first_segment(&sim, way);
    assert!(
        !s.grown_over() && (s.usable_m - s.built_m).abs() < 1e-3,
        "{s:?}"
    );
    assert!(
        (sim.people().polities[pi].way_given_all(new_law) - again_h).abs() < 1e-3,
        "the hours given to the new law"
    );
    let entries = way_entries(&sim);
    assert_eq!(entries.len(), told + 1, "{entries:?}");
    assert_eq!(
        entries.last().map(|e| e.number),
        Some(f64::from(
            civ_agents::WayStep::PassingPlaceClearedAgain as u8
        ))
    );
    // Under the new law in force, nothing more is offered there.
    assert!(
        sim.with_ctx_for_tests(|pop, ctx| pop.public_way_for_tests(ctx, settlement))
            .is_none_or(|(c, _, _)| c != middle)
    );
    saves_and_goes_on_alike(&mut sim, 60);
}

/// The fourteenth coverage pass (§8 21; the passing place cleared again under a new law,
/// b5d7f80): a lapsed passing place where another keeper's way also runs is not the polity's to
/// clear again; and a second law naming the cell while one in force keeps it lays out nothing and
/// takes no work.
#[test]
fn a_lapsed_passing_place_beside_another_keepers_way_or_one_a_law_keeps_is_not_cleared_again() {
    use civ_agents::polity::{LawStatus, WaySite};
    use civ_land::ways::{CART, Keeper, Rank, Segment, Surface, WALK, Way};
    let lapse = |sim: &mut Sim, pi: usize, law: PermanentId| {
        grow_over(sim);
        let l = sim.people_mut_for_tests().polities[pi]
            .laws
            .iter_mut()
            .find(|l| l.id == law)
            .expect("the law");
        l.status = LawStatus::Superseded;
    };
    // Beside a household's way at the same cell: nothing offered there.
    let (mut sim, buyer, _, pi, law, way, middle, _) = cleared_public_passing_place();
    let settlement = sim.people().polities[pi].settlement;
    lapse(&mut sim, pi, law);
    assert!(first_segment(&sim, way).grown_over());
    let today = sim.now().day_index();
    let theirs = sim.allocate_id_for_tests();
    {
        let land = sim.land_mut_for_tests();
        land.ways.add(Way {
            id: theirs,
            begun: today,
            segments: vec![Segment {
                cells: vec![middle],
                corridor_m: 1.2,
                built_m: 1.2,
                usable_m: 1.2,
                surface: Surface::Cleared,
                keeper: Keeper::Household(buyer),
                kept: today,
            }],
            modes: WALK | CART,
            trips: 0.0,
            trips_day: today,
            rank: Rank::Lane,
            track: None,
        });
        land.ways.changed();
    }
    assert!(
        sim.with_ctx_for_tests(|pop, ctx| pop.public_way_for_tests(ctx, settlement))
            .is_none_or(|(c, _, _)| c != middle),
        "another keeper's way runs there"
    );
    // A second law for the cell while one in force keeps it: nothing laid out, no work its own.
    let (mut sim, _, _, pi, law, way, middle, labour_h) = cleared_public_passing_place();
    lapse(&mut sim, pi, law);
    let first = sim.allocate_id_for_tests();
    let second = sim.allocate_id_for_tests();
    for (id, site) in [
        (
            first,
            WaySite {
                cell: middle,
                labour_h,
                work: Some(way),
            },
        ),
        (
            second,
            WaySite {
                cell: middle,
                labour_h,
                work: None,
            },
        ),
    ] {
        let p = &mut sim.people_mut_for_tests().polities[pi];
        let mut l = p
            .laws
            .iter()
            .find(|l| l.id == law)
            .cloned()
            .expect("the law");
        l.id = id;
        l.status = LawStatus::InForce;
        p.laws.push(l);
        p.ways.push((id, site));
    }
    let ways = sim.land().ways.list.len();
    sim.with_ctx_for_tests(|pop, ctx| pop.begin_public_way_for_tests(ctx, pi, second));
    assert_eq!(
        sim.people().polities[pi]
            .way_site_of(second)
            .and_then(|s| s.work),
        None
    );
    assert_eq!(sim.land().ways.list.len(), ways, "nothing laid out");
    let settlement = sim.people().polities[pi].settlement;
    assert!(
        sim.with_ctx_for_tests(|pop, ctx| pop.public_way_for_tests(ctx, settlement))
            .is_none_or(|(c, _, _)| c != middle),
        "kept by the law in force"
    );
}

#[test]
fn a_households_own_passing_place_grown_over_is_cleared_again_by_its_people_where_its_carts_wait() {
    let (mut sim, buyer, _seller, handcart, middle) = carts_wait_scene(20);
    sim.with_ctx_for_tests(|pop, ctx| pop.review_way_work_for_tests(ctx, buyer));
    let way = sim
        .land()
        .ways
        .list
        .iter()
        .find(|w| {
            w.segments
                .iter()
                .any(|s| s.keeper == civ_land::ways::Keeper::Household(buyer))
        })
        .map(|w| w.id)
        .expect("a passing place begun");
    sim.with_ctx_for_tests(|pop, ctx| pop.way_work_for_tests(ctx, buyer, way, 100.0));
    assert!((first_segment(&sim, way).usable_m - 2.0).abs() < 1e-3);
    // Unkept, it grows over; its household holds the waits that made it worth making.
    grow_over(&mut sim);
    assert!(first_segment(&sim, way).grown_over());
    let walk = sim.rules().people.nav.tobler_ms(0.0);
    let wheels = sim.rules().catalog.vehicles[handcart].wheels(0.0, walk);
    let room = |sim: &Sim| {
        sim.land()
            .cart_going(sim.map(), middle, &wheels)
            .expect("wheels go there")
            .1
    };
    assert!(wheels.single_file(room(&sim)), "{}", room(&sim));
    // It holds no new work back, and none is begun where it runs.
    sim.with_ctx_for_tests(|pop, ctx| pop.review_way_work_for_tests(ctx, buyer));
    assert_eq!(sim.land().ways.list.len(), 1);
    // Saved and loaded while it is grown over, the world goes on alike.
    saves_and_goes_on_alike(&mut sim, 60);
    // Its people clear it again until it is two carts wide.
    let mut worked = false;
    for _ in 0..20 * 24 * 6 {
        sim.advance_minutes(10).expect("advances");
        worked |= sim.people().people.iter().any(|(_, p)| {
            p.household == buyer && p.act.target == civ_agents::person::Target::Way(way)
        });
        if !first_segment(&sim, way).grown_over() {
            break;
        }
    }
    assert!(worked, "someone of the household worked on it");
    let s = first_segment(&sim, way);
    assert!((s.usable_m - 2.0).abs() < 1e-3 && s.built_m == 2.0, "{s:?}");
    assert!(!wheels.single_file(room(&sim)), "{}", room(&sim));
    // A household's own passing place is still not the chronicle's.
    assert!(way_entries(&sim).is_empty());
    assert!(sim.people().problems(u64::MAX, usize::MAX).is_empty());
    // Saved and loaded in the very minute it is seen cleared, the world goes on alike.
    saves_and_goes_on_alike(&mut sim, 60);
}

/// Lives `sim` on minute by minute to the end of `minutes` and `after` minutes more, saving it at
/// each minute of `minutes`, and checks that each world loaded from those saves is, `after`
/// minutes on, the same in every section as the world it was saved from.
fn saved_each_minute_goes_on_alike(
    sim: &mut Sim,
    minutes: std::ops::RangeInclusive<i64>,
    after: i64,
) {
    use std::hash::{Hash, Hasher};
    let digest = |sim: &Sim| -> Vec<(String, u64)> {
        persist::encode_sections(sim)
            .iter()
            .map(|x| {
                let mut h = std::collections::hash_map::DefaultHasher::new();
                x.bytes.hash(&mut h);
                (format!("{}#{}", x.tag, x.index), h.finish())
            })
            .collect()
    };
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let (first, last) = (*minutes.start(), *minutes.end());
    assert!(
        sim.now().minutes() <= first,
        "{} {first}",
        sim.now().minutes()
    );
    sim.advance_minutes(first - sim.now().minutes())
        .expect("advances");
    let mut saved = Vec::new();
    let mut lived = std::collections::BTreeMap::new();
    while sim.now().minutes() <= last + after {
        let m = sim.now().minutes();
        if minutes.contains(&m) {
            let save = persist::save(sim, &saves, commons_persist::SaveKind::Manual, "fetch")
                .expect("saves");
            saved.push((m, save.path));
        }
        if minutes.contains(&(m - after)) {
            lived.insert(m, digest(sim));
        }
        sim.advance_minutes(1).expect("advances");
    }
    for (m, path) in saved {
        let mut loaded = persist::load(&path, content()).expect("loads");
        let rules = loaded.rules_mut_for_tests().expect("rules of its own");
        rules.people = sim.rules().people.clone();
        rules.catalog = sim.rules().catalog.clone();
        for _ in 0..after {
            loaded.advance_minutes(1).expect("advances");
        }
        let differ: Vec<String> = digest(&loaded)
            .into_iter()
            .zip(&lived[&(m + after)])
            .filter(|(a, b)| a.1 != b.1)
            .map(|(a, _)| a.0)
            .collect();
        assert!(
            differ.is_empty(),
            "saved at minute {m}, {after} minutes on: {differ:?} differ"
        );
    }
}

/// Backlog D's fourteenth item found a world saved in the minute a household's people finish
/// clearing its passing place loading with the scheduler three events behind. The cause was a
/// walker between two bottlenecks when it was saved: a world loaded knew no bottleneck until
/// someone set off on a new walk, so the next one the walker would reach was never scheduled.
/// And a household's walk to the water, read as its water was brought home, was read from a
/// walking field a world loaded had not yet laid out. Saved in any minute as its people finish,
/// the world goes on alike.
#[test]
fn a_world_saved_in_any_minute_as_a_households_people_finish_their_passing_place_goes_on_alike() {
    let (mut sim, buyer, _seller, _handcart, _middle) = carts_wait_scene(20);
    sim.with_ctx_for_tests(|pop, ctx| pop.review_way_work_for_tests(ctx, buyer));
    let way = sim
        .land()
        .ways
        .list
        .iter()
        .find(|w| {
            w.segments
                .iter()
                .any(|s| s.keeper == civ_land::ways::Keeper::Household(buyer))
        })
        .map(|w| w.id)
        .expect("a passing place begun");
    // Its people finish it a little over three hours on: the minutes saved are those about it.
    let start = sim.now().minutes();
    let (first, last) = (start + 188, start + 202);
    let cleared = |sim: &Sim| {
        let s = first_segment(sim, way);
        s.built_m + 1e-3 >= s.corridor_m
    };
    sim.advance_minutes(first - start).expect("advances");
    assert!(!cleared(&sim), "{:?}", first_segment(&sim, way));
    saved_each_minute_goes_on_alike(&mut sim, first..=last, 30);
    assert!(cleared(&sim), "{:?}", first_segment(&sim, way));
    assert!(sim.people().problems(u64::MAX, usize::MAX).is_empty());
}

#[test]
fn a_households_long_way_for_its_carts_is_told_once_cleared_and_a_short_one_is_not() {
    use civ_land::ways::{CART, Keeper, Rank, Segment, Surface, WALK, Way};
    let (sc, _stone) = wheels_scene();
    let Scene { mut sim, buyer, .. } = sc;
    let today = sim.now().day_index();
    let home = sim.people().household(buyer).expect("household").home;
    let start = civ_agents::population::cell_of(sim.map(), home) as u32;
    let cell_m = f64::from(sim.map().cell_size_m);
    let rate = sim.rules().land.way_works.clear_h_m2;
    let tread = civ_land::carting::TRAIL_TREAD_M as f32;
    let from = civ_agents::population::LAID_FROM_M;
    let lay = |sim: &mut Sim, cells: Vec<u32>| {
        let id = sim.allocate_id_for_tests();
        sim.land_mut_for_tests().ways.add(Way {
            id,
            begun: today,
            segments: vec![Segment {
                cells,
                corridor_m: tread,
                built_m: from,
                usable_m: from,
                surface: Surface::Cleared,
                keeper: Keeper::Household(buyer),
                kept: today,
            }],
            modes: WALK | CART,
            trips: 0.0,
            trips_day: today,
            rank: Rank::Lane,
            track: None,
        });
        id
    };
    let work_h = |n: usize| f64::from(tread - from) * cell_m * n as f64 * rate;
    let entries_before = way_entries(&sim).len();
    // Short of a village's walk from hearth to edge: cleared, it tells nothing.
    let short_n = (f64::from(civ_land::ways::BY_SETTLEMENT_M) / cell_m) as usize - 1;
    let short = lay(&mut sim, (start..start + short_n as u32).collect());
    sim.with_ctx_for_tests(|pop, ctx| pop.way_work_for_tests(ctx, buyer, short, work_h(short_n)));
    assert!((first_segment(&sim, short).usable_m - tread).abs() < 1e-3);
    assert_eq!(way_entries(&sim).len(), entries_before);
    // As long as that: half cleared, nothing; cleared, it is told once, naming the household's
    // elder, at its first cell and its settlement.
    let long_n = (f64::from(civ_land::ways::BY_SETTLEMENT_M) / cell_m).ceil() as usize + 1;
    let first = start + short_n as u32;
    let long = lay(&mut sim, (first..first + long_n as u32).collect());
    sim.with_ctx_for_tests(|pop, ctx| {
        pop.way_work_for_tests(ctx, buyer, long, 0.5 * work_h(long_n))
    });
    assert_eq!(way_entries(&sim).len(), entries_before);
    sim.with_ctx_for_tests(|pop, ctx| pop.way_work_for_tests(ctx, buyer, long, work_h(long_n)));
    assert!((first_segment(&sim, long).built_m - tread).abs() < 1e-3);
    let told = way_entries(&sim);
    assert_eq!(told.len(), entries_before + 1, "{told:?}");
    let e = told.last().expect("an entry");
    assert_eq!(
        e.number,
        f64::from(civ_agents::WayStep::ApproachCleared as u8)
    );
    let settlement = sim.people().household(buyer).and_then(|x| x.settlement);
    assert_eq!(e.settlement, settlement);
    assert_eq!(
        e.place,
        Some(civ_agents::population::cell_centre(
            sim.map(),
            first as usize
        ))
    );
    assert_eq!(e.people.len(), 1, "{e:?}");
    let elder = e.people[0];
    assert!(
        sim.people()
            .household(buyer)
            .is_some_and(|x| x.members.contains(&elder)),
        "{e:?}"
    );
    let metres = cell_m * long_n as f64;
    assert_eq!(
        e.name,
        format!(
            "{}'s household finished clearing the way it laid for its carts near home: \
             {metres:.0} m of ground cleared to a trail's tread, where its loaded carts dragged \
             before.",
            sim.people().name_of(elder)
        )
    );
    // More work tells nothing more.
    sim.with_ctx_for_tests(|pop, ctx| pop.way_work_for_tests(ctx, buyer, long, work_h(long_n)));
    assert_eq!(way_entries(&sim).len(), entries_before + 1);
    saves_and_goes_on_alike(&mut sim, 60);
}

/// Fuel fetched to sell again (§8 20, second; §7, "Fuel fetched from other settlements", "Not
/// yet": no scene showed it): since §8 19, eighth, fuel is fetched to sell at home as any good is.
/// The buyer, holding what it keeps of firewood and a little more, has heard of the seller's
/// firewood in the other settlement; its neighbours are on record as wanting firewood nobody at
/// home offers. At its review it plans the errand. With fuel kept to where it was gathered, as
/// before, it plans none.
#[test]
fn a_household_fetches_firewood_to_sell_at_home_where_its_neighbours_want_it() {
    let Scene {
        mut sim,
        a,
        b,
        seller,
        buyer,
        ..
    } = scene();
    let wood = good(&sim, "core:good/firewood");
    let rules = sim.rules_mut_for_tests().expect("rules of its own");
    rules.people.decision.w_walk_hour = 0.5;
    rules.people.reports.share_told = 0.0;
    // The seller has firewood to spare and offers it, and only it.
    set(&mut sim, seller, &[("core:good/firewood", 600.0)]);
    let offers_wood = |sim: &Sim| {
        sim.people()
            .household(seller)
            .is_some_and(|h| h.offers.iter().any(|o| usize::from(o.good) == wood))
    };
    for _ in 0..8 {
        if offers_wood(&sim) {
            break;
        }
        sim.advance_minutes(DAY).expect("advances");
        set(&mut sim, seller, &[("core:good/firewood", 600.0)]);
    }
    assert!(offers_wood(&sim), "the seller offers its firewood");
    if let Some(x) = sim
        .people_mut_for_tests()
        .households
        .iter_mut()
        .map(|(_, x)| x)
        .find(|x| x.id == seller)
    {
        x.offers.retain(|o| usize::from(o.good) == wood);
    }
    plant_reports(&mut sim, buyer, seller, wood);
    // Nobody at home offers firewood, and the buyer's hands have their tools: a trip is for the
    // errand alone. What it keeps of firewood is learnt from what it offers of plenty.
    let none_at_home = |sim: &mut Sim| {
        for h in households_of(sim, a) {
            if let Some(x) = sim
                .people_mut_for_tests()
                .households
                .iter_mut()
                .map(|(_, x)| x)
                .find(|x| x.id == h)
            {
                x.offers.retain(|o| usize::from(o.good) != wood);
            }
        }
    };
    set(&mut sim, buyer, &[("core:good/hoe", 10.0)]);
    review_holding_with(&mut sim, buyer, 20.0, |sim| {
        set(sim, buyer, &[("core:good/firewood", 400.0)]);
    });
    let spare = offered(&sim, buyer, wood);
    assert!(
        spare > 1.0,
        "it offers the firewood it holds beyond its keep"
    );
    let keep = 400.0 - f64::from(spare);
    none_at_home(&mut sim);
    let day = sim.now().day_index();
    let pop = sim.people_mut_for_tests();
    let goods = pop
        .markets
        .first()
        .map_or(0, |m| m.sold.len())
        .max(wood + 1);
    if !pop.markets.iter().any(|m| m.settlement == a) {
        pop.markets
            .push(civ_agents::market::Market::new(a, goods, day));
    }
    pop.markets
        .iter_mut()
        .find(|m| m.settlement == a)
        .expect("the buyer's market")
        .record_unmet(wood, 40.0, 40.0 * 2.0);
    // At its next review, holding what it keeps and a little (the hearth burns some of it before
    // the review settles its stores), it plans to fetch firewood to sell.
    review_holding_with(&mut sim, buyer, 20.0, |sim| {
        set(sim, buyer, &[("core:good/firewood", keep + 2.0)]);
        none_at_home(sim);
    });
    let errand = sim.people().reports.errands.get(&buyer).copied();
    let errand = errand.expect("an errand to fetch firewood is planned");
    assert_eq!((errand.seller, errand.market), (seller, b), "{errand:?}");
    assert_eq!(usize::from(errand.good), wood, "{errand:?}");
    assert!(errand.units >= 1.0, "{errand:?}");
}

/// The members of household `h`, by id.
fn members_of(sim: &Sim, h: PermanentId) -> Vec<PermanentId> {
    let mut m = sim
        .people()
        .household(h)
        .expect("household")
        .members
        .clone();
    m.sort_unstable();
    m
}

/// Whether person `p` has a paddle in the household's boat under way or still to come.
fn paddles(sim: &Sim, p: PermanentId) -> bool {
    sim.people().person(p).is_some_and(|q| {
        q.act
            .steps
            .iter()
            .skip(usize::from(q.act.step))
            .any(|s| matches!(s, civ_agents::Step::Paddle { .. }))
    })
}

/// Two members of a household with an errand by its boat never paddle the one boat at once (the
/// ferry brief §7, found item 1; its scene K3). While one is out on the errand, afloat with the
/// errand still on record, or ashore across with the boat drawn up on the far bank, every other
/// member who decides again, or could fetch a boat home, takes up no step in the boat: one of
/// a household goes on an errand at a time, and nobody fetches a boat someone has out. The boat
/// comes home with the one who took it.
#[test]
fn while_one_member_is_out_in_the_household_boat_no_other_sets_off_in_it() {
    let (sc, stone, boat) = boat_scene();
    let Scene {
        mut sim,
        seller,
        buyer,
        ..
    } = sc;
    let bank = sim.land().boats.list[0].at;
    let grain = good(&sim, "core:good/grain");
    past_review(&mut sim, buyer);
    let errand = sim.people().reports.errands.get(&buyer).copied();
    assert_eq!(
        errand.and_then(|e| e.by_boat).map(|b| b.boat),
        Some(boat),
        "an errand by boat: {errand:?}"
    );
    let members = members_of(&sim, buyer);
    assert!(members.len() >= 2, "a household of several: {members:?}");
    let boat_at = |sim: &Sim| {
        sim.land()
            .boats
            .list
            .iter()
            .find(|b| b.id == boat)
            .expect("the boat")
            .at
    };
    // Asked while the one out is afloat, and while they are ashore across with the boat there.
    let (mut afloat_asked, mut across_asked, mut back) = (false, false, false);
    for _ in 0..7 * 24 * 6 {
        offer_stone(&mut sim, seller, stone, grain);
        only_stone(&mut sim, seller, stone);
        sim.advance_minutes(10).expect("advances");
        let out: Vec<PermanentId> = members
            .iter()
            .copied()
            .filter(|&m| paddles(&sim, m))
            .collect();
        assert!(out.len() <= 1, "more than one in the boat: {out:?}");
        let Some(&goer) = out.first() else {
            if afloat_asked && across_asked {
                back = true;
                break;
            }
            continue;
        };
        let afloat = sim
            .people()
            .person(goer)
            .and_then(|p| p.trip.as_ref())
            .is_some_and(|t| t.afloat);
        let across = !afloat && boat_at(&sim) != bank;
        if !(afloat && !afloat_asked || across && !across_asked) {
            continue;
        }
        if afloat {
            // Afloat on the way: the boat still reads as drawn up where it set off, and the
            // errand by it is still on record: only that another goes keeps the others off it.
            assert_eq!(boat_at(&sim), bank);
            let errand = sim.people().reports.errands.get(&buyer).copied();
            assert_eq!(errand.and_then(|e| e.by_boat).map(|b| b.boat), Some(boat));
        }
        for &m in members.iter().filter(|&&m| m != goer) {
            let fetch = sim.with_ctx_for_tests(|pop, ctx| pop.vehicle_fetch_for_tests(ctx, m));
            assert_eq!(fetch, None, "{m:?} may fetch the boat {goer:?} has out");
            sim.with_ctx_for_tests(|pop, ctx| pop.decide_now_for_tests(ctx, m));
            assert!(
                !paddles(&sim, m),
                "{m:?} set off in the boat {goer:?} has out"
            );
        }
        afloat_asked |= afloat;
        across_asked |= across;
    }
    assert!(afloat_asked, "asked while the boat was afloat");
    assert!(across_asked, "asked while the boat was drawn up across");
    assert!(back, "the errand ended");
    assert_eq!(boat_at(&sim), bank, "the boat is home");
    assert!(sim.people().problems(u64::MAX, usize::MAX).is_empty());
}

/// With two boats of a household drawn up at one bank, an errand goes in the boat it was planned
/// by (the ferry brief §7, found item 2): the other stays where it lies, and the load in transit
/// is aboard the boat that carries it. The other is the elder, listed first (boats are kept in
/// the order they were begun): one begun by a household that is no more, passed on half made and
/// finished after the errand was planned by the household's made one. (Nobody takes a boat across
/// the river here. Since the ferry's second stage a member may cross in a boat of the household's
/// to gather on the far bank, and with the errand's boat out that is the elder: in the run of
/// 2026-12-30 it lay three rows and three columns from its bank, a diagonal over the water, and
/// nowhere near the seller's, a mile and a half off.)
#[test]
fn an_errand_goes_in_the_boat_it_names_where_two_are_drawn_up_at_one_bank() {
    let (sc, stone, other) = boat_scene();
    let Scene {
        mut sim,
        a,
        b,
        seller,
        buyer,
        ..
    } = sc;
    let bank = sim.land().boats.list[0].at;
    // Nobody is of an age to take a boat across; an errand by boat asks only the errand's own age.
    let rules = sim.rules_mut_for_tests().expect("rules of its own");
    for x in rules.catalog.activities.iter_mut() {
        if x.behavior == civ_agents::Behavior::Boat {
            x.min_age_years = 200.0;
        }
    }
    // The elder is half made when the errand is planned; the younger, made, beside it.
    let boat = sim.allocate_id_for_tests();
    let elder = sim.land().boats.list[0].clone();
    let land = sim.land_mut_for_tests();
    land.boats
        .list
        .push(civ_land::boats::Boat { id: boat, ..elder });
    land.boats.list[0].labour_h = 100.0;
    land.boats.changed();
    past_review(&mut sim, buyer);
    let errand = sim.people().reports.errands.get(&buyer).copied();
    assert_eq!(
        errand.and_then(|e| e.by_boat).map(|b| b.boat),
        Some(boat),
        "an errand by the made boat: {errand:?}"
    );
    // Finished: two made boats at the bank, the elder first.
    let land = sim.land_mut_for_tests();
    land.boats.list[0].work_h = 100.0;
    land.boats.changed();
    let ids: Vec<PermanentId> = sim.land().boats.made_of(buyer).map(|x| x.id).collect();
    assert_eq!(ids, vec![other, boat]);
    let at = |sim: &Sim, id: PermanentId| {
        sim.land()
            .boats
            .list
            .iter()
            .find(|x| x.id == id)
            .expect("a boat")
            .at
    };
    let grain = good(&sim, "core:good/grain");
    let since = sim.now();
    let (mut went, mut afloat_load, mut trade) = (false, 0.0f64, None);
    for _ in 0..7 * 24 * 6 {
        if trade.is_none() {
            offer_stone(&mut sim, seller, stone, grain);
            only_stone(&mut sim, seller, stone);
        }
        sim.advance_minutes(10).expect("advances");
        assert_eq!(
            at(&sim, other),
            bank,
            "the boat the errand does not name stays"
        );
        went |= at(&sim, boat) != bank;
        for c in &sim.people().consignments {
            assert_eq!((c.owner, c.boat), (buyer, boat));
            afloat_load = afloat_load.max(c.stores[stone]);
        }
        trade = trade.or_else(|| {
            bought_by(&sim, b, a)
                .into_iter()
                .find(|t| t.buyer == buyer && t.at > since && usize::from(t.good) == stone)
        });
        if trade.is_some() && sim.people().consignments.is_empty() && afloat_load > 0.0 {
            break;
        }
    }
    assert!(went, "the boat it names went");
    assert!(trade.is_some(), "the errand was run");
    assert!(afloat_load > 0.0, "a load carried in transit");
    assert_eq!((at(&sim, boat), at(&sim, other)), (bank, bank), "both home");
    assert!(sim.people().problems(u64::MAX, usize::MAX).is_empty());
    saves_and_goes_on_alike(&mut sim, 60);
}

/// The boat errand's hold (the ferry brief §7.5; scene L1 as an errand lives it): the member who
/// chooses the errand holds the household's boat from that choice, `back` the bank it set off
/// from, while they walk to it, are afloat, and work across with it drawn up on the far bank;
/// nobody else may fetch it meanwhile; and it is free once drawn up home. Every hold taken and
/// released bumps the boats' revision. Saved and loaded with it held, the world goes on alike.
#[test]
fn an_errand_by_boat_holds_its_boat_from_the_choice_until_it_is_drawn_up_home() {
    let (sc, stone, boat) = boat_scene();
    let Scene {
        mut sim,
        seller,
        buyer,
        ..
    } = sc;
    let bank = sim.land().boats.list[0].at;
    let grain = good(&sim, "core:good/grain");
    past_review(&mut sim, buyer);
    let members = members_of(&sim, buyer);
    assert!(members.len() >= 2, "a household of several: {members:?}");
    let boat_at = |sim: &Sim| sim.land().boats.list[0].at;
    let afloat = |sim: &Sim, m: PermanentId| {
        sim.people()
            .person(m)
            .and_then(|p| p.trip.as_ref())
            .is_some_and(|t| t.afloat)
    };
    let (mut holder, mut walking, mut afloat_held, mut across_held, mut freed) =
        (None, false, false, false, false);
    let mut saved_held = false;
    let mut revision = sim.land().boats.revision();
    let mut was_held = false;
    for _ in 0..7 * 24 * 6 {
        offer_stone(&mut sim, seller, stone, grain);
        only_stone(&mut sim, seller, stone);
        sim.advance_minutes(10).expect("advances");
        let hold = sim.land().boats.hold(boat).copied();
        let planners: Vec<PermanentId> = members
            .iter()
            .copied()
            .filter(|&m| paddles(&sim, m) || afloat(&sim, m))
            .collect();
        if hold.is_some() != was_held {
            assert_ne!(
                sim.land().boats.revision(),
                revision,
                "a hold taken or released bumps the revision"
            );
        }
        was_held = hold.is_some();
        revision = sim.land().boats.revision();
        let Some(h) = hold else {
            assert!(
                planners.is_empty(),
                "{planners:?} plan by a boat nobody holds"
            );
            if holder.is_some() {
                freed = true;
                break;
            }
            continue;
        };
        assert_eq!(
            planners,
            vec![h.holder],
            "the one whose plan uses it holds it"
        );
        assert_eq!(h.back, bank, "to be drawn up where it set off from");
        let p = sim.people().person(h.holder).expect("the holder");
        assert_eq!(
            h.held_at,
            p.act.started.minutes(),
            "held from the choice, not the arrival"
        );
        holder.get_or_insert(h.holder);
        let out = afloat(&sim, h.holder);
        // Walking to it, or afloat on a trip begun after the hold was taken.
        let set_off = p.trip.as_ref().map(|t| t.depart.minutes());
        walking |= !out && boat_at(&sim) == bank || out && set_off.is_some_and(|d| d > h.held_at);
        afloat_held |= out;
        across_held |= !out && boat_at(&sim) != bank;
        for &m in members.iter().filter(|&&m| m != h.holder) {
            let fetch = sim.with_ctx_for_tests(|pop, ctx| pop.vehicle_fetch_for_tests(ctx, m));
            assert_eq!(fetch, None, "{m:?} may fetch the boat {:?} holds", h.holder);
        }
        if out && !saved_held {
            saved_held = true;
            saves_and_goes_on_alike(&mut sim, 10);
        }
    }
    assert!(holder.is_some(), "the errand was chosen");
    assert!(walking, "held while walking to it, before setting off");
    assert!(afloat_held, "held afloat");
    assert!(across_held, "held while drawn up across");
    assert!(freed, "free once drawn up home");
    assert_eq!(boat_at(&sim), bank, "the boat is home");
    assert!(sim.land().boats.problems().is_empty());
}

/// Saves of schema 228 to 230 kept no holds (the ferry brief §7.8, question 9; scene S4): one
/// made with an errand by boat under way, its member walking to the boat or afloat in it, loads
/// with the hold the migration gives (the boat its plan paddles, `back` the bank of its last
/// paddle, taken as its activity began), which is the hold the world saved at 231 kept, and the
/// two live on alike.
#[test]
fn a_schema_228_save_with_an_errand_by_boat_under_way_gains_its_hold() {
    use commons_persist::{DEFAULT_ZSTD_LEVEL, Limits, SaveKind, SnapshotReader};
    let (sc, stone, boat) = boat_scene();
    let Scene {
        mut sim,
        seller,
        buyer,
        ..
    } = sc;
    let grain = good(&sim, "core:good/grain");
    past_review(&mut sim, buyer);
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("save dir");
    let (mut walking, mut afloat) = (false, false);
    // Minute by minute: the walk to the bank is short.
    for minute in 0..7 * 24 * 60 {
        if walking && afloat {
            break;
        }
        if minute % 10 == 0 {
            offer_stone(&mut sim, seller, stone, grain);
            only_stone(&mut sim, seller, stone);
        }
        sim.advance_minutes(1).expect("advances");
        let Some(h) = sim.land().boats.hold(boat).copied() else {
            continue;
        };
        let out = sim
            .people()
            .person(h.holder)
            .and_then(|p| p.trip.as_ref())
            .is_some_and(|t| t.afloat);
        if (out && afloat) || (!out && (walking || sim.land().boats.list[0].at != h.back)) {
            continue;
        }
        walking |= !out;
        afloat |= out;
        let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "held").expect("saves");
        let mut info = SnapshotReader::open_file(&saved.path, Limits::default())
            .expect("opens")
            .info()
            .clone();
        let old = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
        let mut republish = |version: u32| {
            info.schema_version = version;
            commons_persist::publish_file(
                old.path(),
                &format!("g000000000{}-manual.tcesave", version - 227),
                &info,
                &persist::encode_sections(&sim),
                DEFAULT_ZSTD_LEVEL,
            )
            .expect("publishes")
            .path
        };
        let path = republish(persist::SCHEMA_V228);
        // 230 (the crowding calculation's), the newest schema before the holds, kept none either.
        let path_230 = republish(persist::SCHEMA_V230);
        let mut new = persist::load(&saved.path, content()).expect("the 231 save loads");
        let mut migrated = persist::load(&path, content()).expect("the 228 save loads");
        let holds = |s: &Sim| {
            s.land()
                .boats
                .holds()
                .map(|(b, h)| (b, *h))
                .collect::<Vec<_>>()
        };
        assert_eq!(holds(&new), vec![(boat, h)], "kept at 231");
        assert_eq!(holds(&migrated), holds(&new), "given at 228 as kept at 231");
        let from_230 = persist::load(&path_230, content()).expect("the 230 save loads");
        assert_eq!(holds(&from_230), holds(&new), "given at 230 as kept at 231");
        for s in [&mut new, &mut migrated] {
            let rules = s.rules_mut_for_tests().expect("rules of its own");
            rules.people = sim.rules().people.clone();
            rules.catalog = sim.rules().catalog.clone();
        }
        for _ in 0..6 {
            let (a, b) = (
                persist::encode_sections(&new),
                persist::encode_sections(&migrated),
            );
            for (x, y) in a
                .iter()
                .zip(&b)
                .filter(|(x, _)| x.tag.to_string() != "meta")
            {
                assert!(x.bytes == y.bytes, "section `{}` differs", x.tag);
            }
            for s in [&mut new, &mut migrated] {
                offer_stone(s, seller, stone, grain);
                only_stone(s, seller, stone);
                s.advance_minutes(30).expect("advances");
            }
        }
    }
    assert!(walking, "saved with its member walking to the boat");
    assert!(afloat, "saved with its member afloat");
}

/// A hold a save cannot have is refused (the ferry brief §7.8, scene S5): held by someone who is
/// not a living member of the boat's household, taken after the save was made, to be drawn up
/// where there is no bank, or on a boat not yet made; and one person holding two boats.
#[test]
fn a_save_with_a_hold_it_cannot_have_is_refused() {
    let (sc, _, boat) = boat_scene();
    let Scene {
        mut sim, buyer, a, ..
    } = sc;
    let bank = sim.land().boats.list[0].at;
    let member = members_of(&sim, buyer)[0];
    let stranger = households_of(&sim, a)
        .into_iter()
        .find(|&h| h != buyer)
        .and_then(|h| members_of(&sim, h).first().copied())
        .expect("someone of another household");
    let now = sim.now().minutes();
    let not_bank = (0..sim.map().width * sim.map().height)
        .find(|&c| sim.land().rivers.banks().binary_search(&c).is_err())
        .expect("a cell that is no bank");
    let hold = |holder, held_at, back| civ_land::boats::Hold {
        holder,
        held_at,
        back,
    };
    let spare = sim.allocate_id_for_tests();
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("save dir");
    let base = persist::save(&mut sim, &saves, commons_persist::SaveKind::Manual, "base")
        .expect("saves")
        .path;
    let try_load = |f: &dyn Fn(&mut civ_land::boats::Boats)| {
        let mut copy = persist::load(&base, content()).expect("the base loads");
        f(&mut copy.land_mut_for_tests().boats);
        let saved = persist::save(&mut copy, &saves, commons_persist::SaveKind::Manual, "bad")
            .expect("saves");
        persist::load(&saved.path, content())
    };
    // A good one loads.
    try_load(&|b| b.take_hold(boat, hold(member, now, bank))).expect("a good hold loads");
    for (what, f) in [
        (
            "not a member",
            &(|b: &mut civ_land::boats::Boats| b.take_hold(boat, hold(stranger, now, bank)))
                as &dyn Fn(&mut civ_land::boats::Boats),
        ),
        ("after the save", &|b| {
            b.take_hold(boat, hold(member, now + 1, bank))
        }),
        ("no bank", &|b| {
            b.take_hold(boat, hold(member, now, not_bank))
        }),
        ("unmade", &|b| {
            b.list[0].labour_h = 100.0;
            b.take_hold(boat, hold(member, now, bank));
        }),
        ("two boats", &|b| {
            let mut other = b.list[0].clone();
            other.id = spare;
            b.list.push(other.clone());
            b.take_hold(boat, hold(member, now, bank));
            b.take_hold(other.id, hold(member, now, bank));
        }),
    ] {
        assert!(try_load(f).is_err(), "a hold {what} is refused");
    }
}
