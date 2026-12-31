//! Acceptance of a money (M10d slice EF; ADR-0035 §8, §12): what a money is worth to a household
//! from its use as money is kept in a table built at midnight, not scanned in each decision, and
//! its onward worth falls with the sellers of what it wants who do not take it.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::market::{Market, Offer};
use civ_content::ContentRegistry;
use civ_core::PermanentId;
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

fn world(seed: u64) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Money".to_owned(),
            seed,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 512,
            band_size: 30,
            neighbours: Vec::new(),
            neighbours_known: false,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content(),
        [8; 16],
    )
    .expect("generates")
}

fn good(sim: &Sim, id: &str) -> usize {
    sim.rules()
        .catalog
        .goods
        .iter()
        .position(|g| g.id == id)
        .expect(id)
}

/// A household with a settlement, another household, and the settlement.
fn pair(sim: &Sim) -> (PermanentId, PermanentId, PermanentId) {
    let (hh, settlement) = sim
        .people()
        .households
        .iter()
        .map(|(_, x)| x)
        .find_map(|x| x.settlement.map(|s| (x.id, s)))
        .expect("a household");
    let other = sim
        .people()
        .households
        .iter()
        .map(|(_, x)| x)
        .find(|x| x.id != hh && x.settlement == Some(settlement))
        .map(|x| x.id)
        .expect("a neighbour");
    (hh, other, settlement)
}

/// `hh` remembers paying 2 kg of copper for 100 kg of grain from `seller` now.
fn bought_with_copper(
    sim: &mut Sim,
    hh: PermanentId,
    seller: PermanentId,
    settlement: PermanentId,
) {
    let [copper, grain] = ["copper", "grain"].map(|g| good(sim, &format!("core:good/{g}")));
    let n = sim.rules().catalog.goods.len();
    let now = sim.now();
    let pop = sim.people_mut_for_tests();
    if !pop.markets.iter().any(|m| m.settlement == settlement) {
        pop.markets
            .push(Market::new(settlement, n, now.day_index()));
    }
    let market = pop
        .markets
        .iter_mut()
        .find(|m| m.settlement == settlement)
        .expect("market");
    market.recent.push_back(civ_agents::ledger::Trade {
        at: now,
        seller,
        buyer: hh,
        good: grain as u16,
        units: 100.0,
        payment: copper as u16,
        paid: 2.0,
        channel: civ_agents::ledger::Channel::Sale,
        from: None,
    });
}

fn worth(sim: &mut Sim, hh: PermanentId, p: usize, held: f64) -> Option<f64> {
    sim.with_ctx_for_tests(|pop, ctx| pop.pay_worth_for_tests(ctx, hh, p, held))
}

#[test]
fn what_a_money_bought_counts_from_the_next_midnight() {
    let mut sim = world(3);
    let copper = good(&sim, "core:good/copper");
    let grain = good(&sim, "core:good/grain");
    let (hh, seller, settlement) = pair(&sim);
    bought_with_copper(&mut sim, hh, seller, settlement);
    // Bought with today, it is not yet in the table: worth nothing to one who cannot use it.
    assert_eq!(worth(&mut sim, hh, copper, 0.0), None);
    assert!(sim.people().money.is_empty());
    // At the next midnight the table holds the purchase, a day faded.
    let m = sim.now().minutes();
    sim.advance_minutes(DAY - m.rem_euclid(DAY))
        .expect("advances");
    let b = sim
        .people()
        .money
        .iter()
        .find(|b| b.household == hh && usize::from(b.good) == copper)
        .copied()
        .expect("a belief of copper");
    let memory = sim.rules().people.market.memory_days;
    assert!(
        (b.paid - 2.0 * 0.5f64.powf(1.0 / memory)).abs() < 1e-9,
        "{} paid",
        b.paid
    );
    assert_eq!((b.taken, b.refused), (0.0, 0.0));
    let grain_h = worth(&mut sim, hh, grain, 0.0).expect("grain has a cost");
    // A kilogram bought 50 kg of grain, less the tenth of an hour of weighing it.
    let w = worth(&mut sim, hh, copper, 0.0).expect("worth what it bought");
    assert!(
        (w - (grain_h * 50.0 - 0.1)).abs() < 1e-6 * grain_h.max(1.0) * 50.0,
        "{w} against {grain_h}"
    );
}

#[test]
fn sellers_who_do_not_take_a_money_lower_its_worth_and_beliefs_save_exactly() {
    let mut sim = world(3);
    let [copper, axe, copper_axe, firewood] =
        ["copper", "axe", "copper_axe", "firewood"].map(|g| good(&sim, &format!("core:good/{g}")));
    let (hh, seller, settlement) = pair(&sim);
    let other = sim
        .people()
        .households
        .iter()
        .map(|(_, x)| x)
        .find(|x| x.id != hh && x.id != seller && x.settlement == Some(settlement))
        .map(|x| x.id)
        .expect("a third household");
    bought_with_copper(&mut sim, hh, seller, settlement);
    sim.with_ctx_for_tests(|pop, ctx| pop.money_day_for_tests(ctx));
    let before = worth(&mut sim, hh, copper, 0.0).expect("worth what it bought");
    // It holds copper it has no use for and has lost its axes; of the two neighbours selling an
    // axe, one takes copper and one does not.
    let row = |payment: usize| Offer {
        good: axe as u16,
        payment: payment as u16,
        price: 1.0,
        units: 100.0,
        ask_h: 1.0,
    };
    let pop = sim.people_mut_for_tests();
    for f in &mut pop.firms {
        f.offers.clear();
    }
    for (_, x) in pop.households.iter_mut() {
        let id = x.id;
        x.offers = if id == seller {
            vec![row(copper)]
        } else if id == other {
            vec![row(firewood)]
        } else {
            Vec::new()
        };
        if id == hh {
            x.stores[axe] = 0.0;
            x.stores[copper_axe] = 0.0;
            x.stores[copper] = 5.0;
        }
    }
    sim.with_ctx_for_tests(|pop, ctx| pop.money_review_for_tests(ctx, hh));
    let b = sim
        .people()
        .money
        .iter()
        .find(|b| b.household == hh && usize::from(b.good) == copper)
        .copied()
        .expect("a belief of copper");
    assert_eq!((b.taken, b.refused), (1.0, 1.0), "one took it, one did not");
    assert!((b.acceptance() - 0.5).abs() < 1e-12);
    let after = worth(&mut sim, hh, copper, 0.0).expect("still worth something");
    assert!(
        (after - ((before + 0.1) * 0.5 - 0.1)).abs() < 1e-9,
        "{after} against {before}"
    );
    // A household that holds none counts nothing.
    sim.with_ctx_for_tests(|pop, ctx| pop.money_review_for_tests(ctx, other));
    assert!(sim.people().money.iter().all(|b| b.household != other));
    // Saved and loaded, the beliefs are the same, and so is the world after.
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved =
        persist::save(&mut sim, &saves, commons_persist::SaveKind::Manual, "money").expect("saves");
    let mut loaded = persist::load(&saved.path, content()).expect("loads");
    assert_eq!(loaded.people().money, sim.people().money);
    let same = |x: &Sim, y: &Sim| {
        let (x, y) = (persist::encode_sections(x), persist::encode_sections(y));
        assert_eq!(x.len(), y.len());
        for (p, q) in x.iter().zip(&y) {
            assert!(p.bytes == q.bytes, "section `{}` differs", p.tag);
        }
    };
    same(&sim, &loaded);
    sim.advance_minutes(2 * DAY).expect("lives");
    loaded.advance_minutes(2 * DAY).expect("lives");
    same(&sim, &loaded);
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

/// Grams a piece of the scene's coin weighs, as the mint law strikes it.
const PIECE_G: f32 = 8.0;
/// Pieces the scene's sickle costs, or about: more than a person carries kilograms.
const PIECES: f64 = 60.0;

/// A coin is weighed by what its mint struck, not counted as a kilogram (plan §9, "A payment is
/// carried, not refused"): in a village whose money it is, a sickle of some sixty pieces, half a
/// kilogram of them, is offered for coin and bought with it, in either kind of day.
#[test]
fn a_tool_is_sold_for_more_pieces_of_coin_than_a_person_carries_kilograms() {
    for resolved in [false, true] {
        let mut sim = world(3);
        sim.advance_minutes(DAY).expect("advances");
        let (buyer, seller, settlement) = pair(&sim);
        let [coin, grain, sickle] =
            ["coin", "grain", "sickle"].map(|g| good(&sim, &format!("core:good/{g}")));
        let n = sim.rules().catalog.goods.len();
        // Nobody else has a sickle to sell, and the buyer can make none.
        let homes: Vec<PermanentId> = sim.people().households.iter().map(|(_, x)| x.id).collect();
        for h in homes {
            let some = if h == seller { 14.0 } else { 0.0 };
            set(&mut sim, h, &[(sickle, some)]);
        }
        let toolstone = good(&sim, "core:good/toolstone");
        let timber = good(&sim, "core:good/timber");
        set(&mut sim, buyer, &[(toolstone, 0.0), (timber, 0.0)]);
        let knapping = sim
            .rules()
            .catalog
            .technique_index("core:technique/knapping")
            .expect("knapping");
        for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
            if p.household == buyer {
                p.knows.retain(|k| usize::from(k.technique) != knapping);
            }
        }
        // Both have lately bought grain with coin, at so many pieces that a sickle comes to about
        // PIECES, and coin is what the village mostly pays in.
        let costs = sim.with_ctx_for_tests(|pop, ctx| pop.own_costs_for_tests(ctx, seller));
        let margin = 1.0 + sim.rules().people.market.margin;
        let a_sickle = costs[sickle].expect("they can make one") * margin;
        let a_kilogram = costs[grain].expect("they grow it");
        let paid = (100.0 * a_kilogram * PIECES / a_sickle) as f32;
        let now = sim.now();
        let keep = sim.rules().people.market.recent_trades;
        let pop = sim.people_mut_for_tests();
        if !pop.markets.iter().any(|m| m.settlement == settlement) {
            pop.markets
                .push(Market::new(settlement, n, now.day_index()));
        }
        let market = pop
            .markets
            .iter_mut()
            .find(|m| m.settlement == settlement)
            .expect("market");
        for _ in 0..12 {
            for (hh, other) in [(buyer, seller), (seller, buyer)] {
                let trade = civ_agents::ledger::Trade {
                    at: now,
                    seller: other,
                    buyer: hh,
                    good: grain as u16,
                    units: 100.0,
                    payment: coin as u16,
                    paid,
                    channel: civ_agents::ledger::Channel::Sale,
                    from: None,
                };
                market.record_trade(trade, 100.0, keep);
            }
        }
        // The buyer has coin beyond any balance it keeps of it.
        let issuer = PermanentId::from_raw(999_999).expect("an issuer");
        let day = now.day_index();
        let pieces = 100.0 * f64::from(paid);
        assert!(pop.strike_for_tests(coin, issuer, buyer, day, pieces, PIECE_G, 1.0));
        sim.with_ctx_for_tests(|pop, ctx| pop.money_day_for_tests(ctx));

        // The terms: more pieces than the twenty that were let by, and far under a load.
        let rows =
            sim.with_ctx_for_tests(|pop, ctx| pop.terms_for_tests(ctx, seller, &[(sickle, 4.0)]));
        let row: Offer = *rows
            .iter()
            .find(|o| usize::from(o.payment) == coin)
            .expect("a row for coin");
        let weighs = f64::from(row.price) * f64::from(PIECE_G) / 1000.0;
        assert!(row.price > 20.0 && weighs < 20.0, "{} pieces", row.price);

        // And they are paid. Only that row stands at first, so that coin is what decides it.
        for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
            x.offers.retain(|o| usize::from(o.good) != sickle);
            if x.id == seller {
                x.offers.push(row);
            }
        }
        if resolved {
            sim.set_household_resolved([settlement]);
        }
        let key = (sickle as u16, coin as u16);
        let sold = (0..30).find_map(|_| {
            sim.advance_to_midnight().expect("advances");
            sim.people().terms_weighed.sold.get(&key).copied()
        });
        let sold = sold.unwrap_or_else(|| panic!("no sickle for coin, by household: {resolved}"));
        assert!(sold.paid > 20.0 * sold.units, "{sold:?}");
        let kg = sold.paid * f64::from(PIECE_G) / 1000.0;
        assert!((sold.paid_kg - kg).abs() < 1e-6, "{sold:?}");
    }
}

/// A material is sold for one load of the payment, for as much as that buys (plan §9, "A payment
/// is carried, not refused"): copper at some sixty kilograms of grain a kilogram has terms for
/// grain, and one short of it for an axe buys less than a kilogram of it for a load, in either
/// kind of day. Before, no terms for grain were posted, as five kilograms of it cost fifteen loads.
#[test]
fn a_smith_short_of_metal_buys_less_than_a_kilogram_of_it_for_one_load_of_grain() {
    for resolved in [false, true] {
        let mut sim = world(3);
        sim.advance_minutes(DAY).expect("advances");
        let (smith, seller, settlement) = pair(&sim);
        let [copper, grain] = ["copper", "grain"].map(|g| good(&sim, &format!("core:good/{g}")));
        // The seller has lately bought fifty kilograms of grain for each of copper, has little to
        // eat, and no copper by it beyond what it would spend, so a kilogram is worth all that to
        // it.
        bought_with_copper(&mut sim, seller, smith, settlement);
        sim.with_ctx_for_tests(|pop, ctx| pop.money_day_for_tests(ctx));
        let provisions = good(&sim, "core:good/provisions");
        set(
            &mut sim,
            seller,
            &[(copper, 0.0), (grain, 0.0), (provisions, 10.0)],
        );
        // And more than twice every tool it keeps, so it takes none in payment: a tool has no
        // weight, so terms in tools would fill the four places before any grain.
        let keeps = sim.with_ctx_for_tests(|pop, ctx| pop.keep_for_tests(ctx, seller));
        let goods = sim.rules().catalog.goods.clone();
        let tools: Vec<(usize, f64)> = (0..goods.len())
            .filter(|&g| goods[g].tool.is_some() && keeps[g] > 0.0)
            .map(|g| (g, 2.0 * keeps[g] + 1.0))
            .collect();
        set(&mut sim, seller, &tools);
        let rows =
            sim.with_ctx_for_tests(|pop, ctx| pop.terms_for_tests(ctx, seller, &[(copper, 10.0)]));
        let row: Offer = *rows
            .iter()
            .find(|o| usize::from(o.payment) == grain)
            .unwrap_or_else(|| {
                let takes = sim.with_ctx_for_tests(|pop, ctx| pop.takes_for_tests(ctx, seller));
                let goods = &sim.rules().catalog.goods;
                let named: Vec<_> = takes.iter().map(|t| (&goods[t.0].id, t.1)).collect();
                panic!("no terms for grain: {rows:?} of {named:?}")
            });
        let carry = sim.rules().people.household.carry_kg;
        assert!(f64::from(row.price) > carry, "{} kg a kilogram", row.price);

        set(&mut sim, seller, &[(copper, 30.0)]);

        // The smith knows no axe but a copper one, and has none, nor copper to cast it.
        let index = |id: &str| sim.rules().catalog.technique_index(id).expect("a craft");
        let shaping = index("core:technique/stone_shaping");
        let casting = index("core:technique/copper_smelting");
        let now = sim.now();
        for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
            if p.household == smith {
                p.knows.retain(|k| usize::from(k.technique) != shaping);
                p.learn(casting, 1_000.0, p.id, 1.0, now);
            }
        }
        let axes =
            ["axe", "copper_axe", "iron_axe"].map(|g| (good(&sim, &format!("core:good/{g}")), 0.0));
        set(&mut sim, smith, &axes);
        set(&mut sim, smith, &[(copper, 0.0), (grain, 5_000.0)]);
        let keep = sim.with_ctx_for_tests(|pop, ctx| pop.keep_for_tests(ctx, smith))[copper];
        assert!(keep > 0.0, "copper is kept toward an axe");

        // The seller's one offer, put up again each morning: what it reviews is not the matter.
        let put_up = |sim: &mut Sim| {
            for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
                x.offers.clear();
                if x.id == seller {
                    x.offers.push(row);
                }
            }
        };
        put_up(&mut sim);
        let deal = sim
            .with_ctx_for_tests(|pop, ctx| pop.neighbours_deal_for_tests(ctx, smith, Some(seller)));
        let (g, units, _) = deal.expect("a deal");
        assert_eq!(g, copper);
        assert!(units > 0.0 && units < 1.0, "{units} kg");
        assert!(units * f64::from(row.price) <= carry + 1e-6);
        if resolved {
            sim.set_household_resolved([settlement]);
        }
        let key = (copper as u16, grain as u16);
        let sold = (0..30).find_map(|_| {
            sim.advance_to_midnight().expect("advances");
            put_up(&mut sim);
            sim.people().terms_weighed.sold.get(&key).copied()
        });
        let sold = sold.unwrap_or_else(|| panic!("no copper sold, by household: {resolved}"));
        let deals = sold.deals as f64;
        assert!(
            sold.units < deals && sold.paid_kg <= carry * deals + 1e-6,
            "{sold:?}"
        );
    }
}
