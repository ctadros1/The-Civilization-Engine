//! Any drive, by the day (breadth first, slice B17): what turns a machine may be falling water, the
//! sky, an engine or a motor; each gives at most its rating over a day in all that is asked of it,
//! and at most what its fuel holds; and what it has given today is saved.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::Reason;
use civ_agents::params::{Behavior, GoodPower, PowerSource};
use civ_agents::person::Flow;
use civ_agents::population::{DRIVE_HOURS, DriveBy, DriveDay};
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_core::time::MINUTES_PER_DAY;
use civ_land::power::Installation;
use civ_land::wire::{Cause, Hookup, Line};
use civ_sim::{NewWorld, Sim, persist};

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

fn world() -> Sim {
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Drives".to_owned(),
            seed: 3,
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
    .expect("generates");
    sim.advance_minutes(MINUTES_PER_DAY).expect("advances");
    sim
}

fn good(sim: &Sim, id: &str) -> usize {
    let id = format!("core:good/{id}");
    sim.rules().catalog.good_index(&id).expect("a good")
}

fn activity(sim: &Sim, id: &str) -> usize {
    let id = format!("core:activity/{id}");
    let list = &sim.rules().catalog.activities;
    list.iter().position(|a| a.id == id).expect("an activity")
}

fn set(sim: &mut Sim, household: PermanentId, kg: &[(&str, f64)]) {
    let kg: Vec<(usize, f64)> = kg.iter().map(|&(id, v)| (good(sim, id), v)).collect();
    for (_, h) in sim.people_mut_for_tests().households.iter_mut() {
        if h.id == household {
            for &(g, v) in &kg {
                h.stores[g] = v;
            }
        }
    }
}

fn held(sim: &Sim, household: PermanentId, id: &str) -> f64 {
    let g = good(sim, id);
    sim.people().household(household).expect("a home").stores[g]
}

/// A grown member of each household, oldest households first.
fn grown(sim: &Sim) -> Vec<(PermanentId, PermanentId)> {
    let now = sim.now();
    let mut out: Vec<(PermanentId, PermanentId)> = sim
        .people()
        .households
        .iter()
        .filter_map(|(_, h)| {
            let who = h.members.iter().copied().find(|&m| {
                sim.people()
                    .person(m)
                    .is_some_and(|p| p.age_years(now) >= 20.0)
            })?;
            Some((h.id, who))
        })
        .collect();
    out.sort();
    out
}

/// A ready installation of `owner`'s at its home, on a river that turns it at `KW` kilowatts.
fn give_wheel(sim: &mut Sim, owner: PermanentId, kw: f64) -> PermanentId {
    let id = sim.allocate_id_for_tests();
    let home = sim.people().household(owner).expect("a home").home;
    let land = sim.land_mut_for_tests();
    land.installations.push(Installation {
        id,
        reach: 0,
        at: [f64::from(home.0), f64::from(home.1)],
        head_m: 2.0,
        race_m3s: 0.5,
        efficiency: 0.3,
        rated_kw: kw,
        owner,
        building: None,
    });
    land.reach_discharges[0] = 50.0;
    let rules = sim.rules().land.clone();
    let i = sim.land().installations.len() - 1;
    assert!((sim.land().installation_kw(&rules, i) - kw).abs() < 1e-12);
    id
}

/// Makes the gas engine what `power` says, in this world alone.
fn engine_is(sim: &mut Sim, power: GoodPower) {
    let g = good(sim, "gas_engine");
    let rules = sim.rules_mut_for_tests().expect("rules of its own");
    rules.catalog.goods[g].power = Some(power);
}

/// Kilowatt-hours drive `by` of `holder` has given today.
fn gave(sim: &Sim, holder: PermanentId, by: DriveBy) -> f64 {
    sim.people()
        .drive_day(holder, sim.now().day_index())
        .and_then(|d| d.given.get(&by).copied())
        .unwrap_or(0.0)
}

/// Kilowatt-hours the coal gas in `kg` of it gives at efficiency `eff`.
fn gas_kwh(sim: &Sim, kg: f64, eff: f64) -> f64 {
    let gas = good(sim, "coal_gas");
    let mj = sim.rules().catalog.goods[gas]
        .fuel
        .expect("a fuel")
        .mj_per_kg;
    kg * mj * eff / 3.6
}

/// A works of `owner`'s forging bar at a tilt hammer, with no wheel and no water, and its two hands
/// at it since now.
fn a_hammer_works(sim: &mut Sim) -> (PermanentId, PermanentId, PermanentId) {
    let homes = grown(sim);
    let ((owner, who), (_, hand)) = (homes[0], homes[1]);
    let (iron, hammer) = (good(sim, "iron"), good(sim, "tilt_hammer"));
    set(
        sim,
        owner,
        &[
            ("iron_bloom", 500.0),
            ("charcoal", 5000.0),
            ("tilt_hammer", 1.0),
            ("water_wheel", 0.0),
            ("gas_engine", 0.0),
            ("coal_gas", 0.0),
            ("grain", 5000.0),
        ],
    );
    let forge = activity(sim, "forge_bar_by_hammer");
    let start = sim.now();
    let works = sim.with_ctx_for_tests(|pop, ctx| {
        let id = pop
            .found_firm_for_tests(ctx, owner, who, iron)
            .expect("a works");
        assert!(pop.put_in_station(ctx, id, hammer, 1.0));
        pop.at_work_for_tests(who, forge, id, start);
        pop.at_work_for_tests(hand, forge, id, start);
        id
    });
    (owner, who, works)
}

fn forge(sim: &mut Sim, who: PermanentId, works: PermanentId, minutes: u32) -> f64 {
    let (iron, forge) = (good(sim, "iron"), activity(sim, "forge_bar_by_hammer"));
    let before = sim.people().firm(works).expect("works").stores[iron];
    sim.with_ctx_for_tests(|pop, ctx| pop.firm_make_for_tests(ctx, who, forge, minutes, works));
    sim.people().firm(works).expect("works").stores[iron] - before
}

#[test]
fn an_engine_turns_the_wheel_s_hammer_on_the_heat_of_its_gas() {
    let mut sim = world();
    let (owner, who, works) = a_hammer_works(&mut sim);
    assert_eq!(forge(&mut sim, who, works, 120), 0.0, "nothing turns it");
    // An engine without its gas turns nothing either.
    set(&mut sim, owner, &[("gas_engine", 1.0)]);
    assert_eq!(forge(&mut sim, who, works, 120), 0.0, "no gas");
    set(&mut sim, owner, &[("coal_gas", 50.0)]);
    let made = forge(&mut sim, who, works, 120);
    assert!(made > 0.0, "the engine turns the hammer");
    // A kilowatt-hour a kilogram, at the engine's 12 % of the gas's heat, and no more.
    let burned = 50.0 - held(&sim, owner, "coal_gas");
    let engine = DriveBy::Good(good(&sim, "gas_engine") as u16);
    assert!((gas_kwh(&sim, burned, 0.12) - made).abs() < 1e-9, "{made}");
    assert!((gave(&sim, owner, engine) - made).abs() < 1e-9);
    let day = sim.now().day_index();
    let gas = good(&sim, "coal_gas") as u16;
    let told = sim.people().drive_day(owner, day).expect("a day").burned[&gas];
    assert!((told - burned).abs() < 1e-9);
    // It wore by the work it gave at its three kilowatts, and no wheel was asked for.
    let wear = 1.0 - held(&sim, owner, "gas_engine");
    assert!((wear - made / 3.0 / 40_000.0).abs() < 1e-12, "{wear}");
    assert_eq!(held(&sim, owner, "water_wheel"), 0.0);
    // Worn that little, it turns the hammer again; worn by a fifth, it waits to be mended.
    let again = forge(&mut sim, who, works, 60);
    assert!(again > 0.0, "a worn engine still turns");
    set(&mut sim, owner, &[("gas_engine", 0.8)]);
    assert_eq!(forge(&mut sim, who, works, 60), 0.0);
    let burned = 50.0 - held(&sim, owner, "coal_gas");
    // The gas is a cost on the works' books, as its charcoal is.
    let f = sim.people().firm(works).expect("works");
    let month = f.books.months.last().expect("a month");
    let used = month.amount(civ_agents::firm::BookKind::Used, gas);
    assert!((f64::from(used) - burned).abs() < 1e-3, "{used}");
    // The owner's page says so.
    let rows =
        civ_sim::frames::facts::rows(&sim, civ_schema::wire::FactSubject::Household, owner.get())
            .expect("rows");
    let given = rows.iter().find(|r| r.key == "drives.given").expect("work");
    assert!(given.why.contains("by its gas engine"), "{given:?}");
    let fuel = rows
        .iter()
        .find(|r| r.key == "drives.burned")
        .expect("fuel");
    assert!(fuel.value.contains("coal gas"), "{fuel:?}");
}

#[test]
fn a_works_is_turned_by_its_owners_wheel() {
    // Nothing hands a wheel's installation to a works, so its owners' is what turns it, as their
    // tools do its work.
    let mut sim = world();
    let (owner, who, works) = a_hammer_works(&mut sim);
    let site = DriveBy::Site(give_wheel(&mut sim, owner, 1.0));
    assert_eq!(forge(&mut sim, who, works, 120), 0.0, "no wheel at it");
    set(&mut sim, owner, &[("water_wheel", 1.0)]);
    let made = forge(&mut sim, who, works, 120);
    assert!(made > 0.0 && made <= 2.0 + 1e-9, "{made}");
    assert!((gave(&sim, owner, site) - made).abs() < 1e-9);
    assert!(held(&sim, owner, "water_wheel") < 1.0, "the wheel wears");
}

#[test]
fn a_day_s_toll_hire_and_evening_light_never_pass_the_rating() {
    let mut sim = world();
    let (owner, who, works) = a_hammer_works(&mut sim);
    let (_, neighbour) = grown(&sim)[1];
    let customer = sim.people().person(neighbour).expect("one").household;
    let kw = 0.25;
    let id = give_wheel(&mut sim, owner, kw);
    let site = DriveBy::Site(id);
    set(&mut sim, owner, &[("water_wheel", 1.0), ("dynamo", 1.0)]);
    set(&mut sim, customer, &[("grain", 5000.0)]);
    let most = kw * DRIVE_HOURS;
    // Lit by the wheel at the evening first, a kilowatt-hour of the day's six.
    let home = sim.allocate_id_for_tests();
    let line = sim.allocate_id_for_tests();
    let hookup = Hookup {
        building: home,
        household: owner,
        line,
        ask_kw: 0.2,
        cut_off: false,
        lit_until: -1,
        cause: Cause::Served,
        asked: 0,
        served: 0,
    };
    let cells = vec![0];
    sim.land_mut_for_tests()
        .wires
        .lines
        .push(a_line(line, owner, cells));
    sim.land_mut_for_tests().wires.hookups.push(hookup);
    let current = sim.with_ctx_for_tests(|pop, ctx| pop.electric_kw(ctx, owner));
    assert!((current - 0.8 * kw).abs() < 1e-9, "{current}");
    set(&mut sim, owner, &[("dynamo", 2.0)]);
    let mut asked = 0.0;
    let (mut ground, mut forged) = (0.0, 0.0);
    // Then a neighbour grinds, a hired session forges and its own people grind, over and over.
    let own = activity(&sim, "grind_grain_water");
    for _ in 0..8 {
        set(&mut sim, customer, &[("flour", 0.0)]);
        let before = held(&sim, customer, "grain");
        sim.with_ctx_for_tests(|pop, ctx| pop.mill_grind_for_tests(ctx, neighbour, id, 240));
        ground += before - held(&sim, customer, "grain");
        forged += forge(&mut sim, who, works, 240);
        sim.with_ctx_for_tests(|pop, ctx| pop.make_work_for_tests(ctx, who, own, 240));
        sim.with_ctx_for_tests(|pop, ctx| pop.wire_evening_for_tests(ctx));
        asked += 4.0 * 4.0 * kw;
        let given = gave(&sim, owner, site);
        assert!(given <= most + 1e-9, "{given} of {most} kWh");
    }
    assert!(ground > 0.0 && forged > 0.0, "{ground} {forged}");
    assert!(asked > most, "more was asked than a day holds");
    let given = gave(&sim, owner, site);
    assert!((given - most).abs() < 1e-9, "all of the day: {given}");
    // The day is spent: neither the mill nor the hammer turns, and there is no light.
    set(&mut sim, customer, &[("flour", 0.0)]);
    let before = held(&sim, customer, "grain");
    sim.with_ctx_for_tests(|pop, ctx| pop.mill_grind_for_tests(ctx, neighbour, id, 240));
    assert_eq!(held(&sim, customer, "grain"), before);
    assert_eq!(forge(&mut sim, who, works, 240), 0.0);
    let current = sim.with_ctx_for_tests(|pop, ctx| pop.electric_kw(ctx, owner));
    assert!(current.abs() < 1e-9, "{current}");
    // It has another at midnight, and yesterday's is let go.
    let rest = MINUTES_PER_DAY - sim.now().minute_of_day();
    sim.advance_minutes(rest).expect("lives");
    assert!(gave(&sim, owner, site) < most / 2.0);
    let day = sim.now().day_index();
    assert!(sim.people().drive_days.values().all(|d| d.day == day));
}

/// A whole line of `station`'s along `cells`.
fn a_line(id: PermanentId, station: PermanentId, cells: Vec<u32>) -> Line {
    Line {
        id,
        station,
        parent: None,
        cells,
        rating_kw: 6.0,
        length_m: 100.0,
        laid_m: 100.0,
        broken: false,
        worth_h: 0.0,
    }
}

#[test]
fn no_drive_gives_more_work_than_its_fuel_s_heat_or_its_sky() {
    let mut sim = world();
    let (owner, who, works) = a_hammer_works(&mut sim);
    let engine = DriveBy::Good(good(&sim, "gas_engine") as u16);
    let fuel = Some(good(&sim, "coal_gas"));
    // Engines of every efficiency, on little gas and on much, for as long as a shift.
    for (day, (kw, eff, gas)) in [(3.0, 0.12, 0.2), (3.0, 0.12, 50.0), (0.1, 1.0, 50.0)]
        .into_iter()
        .enumerate()
    {
        engine_is(
            &mut sim,
            GoodPower {
                source: PowerSource::Fuel,
                rated_kw: kw,
                efficiency: eff,
                fuel,
                share: 1.0,
            },
        );
        sim.people_mut_for_tests().drive_days.clear();
        set(&mut sim, owner, &[("gas_engine", 1.0), ("coal_gas", gas)]);
        let made = forge(&mut sim, who, works, 600);
        let burned = gas - held(&sim, owner, "coal_gas");
        let work = gave(&sim, owner, engine);
        assert!(
            made > 0.0 && (work - made).abs() < 1e-9,
            "{day}: {work} {made}"
        );
        assert!(work <= gas_kwh(&sim, burned, eff) + 1e-9, "{day}: {work}");
        assert!(work <= kw * 10.0 + 1e-9, "{day}: {work}");
    }
    // The sky's gives its share of its rating, and burns nothing.
    engine_is(
        &mut sim,
        GoodPower {
            source: PowerSource::Sky,
            rated_kw: 0.4,
            efficiency: 0.3,
            fuel: None,
            share: 0.25,
        },
    );
    sim.people_mut_for_tests().drive_days.clear();
    set(&mut sim, owner, &[("gas_engine", 1.0), ("coal_gas", 0.0)]);
    let made = forge(&mut sim, who, works, 600);
    assert!(
        (made - 0.1 * 10.0).abs() < 1e-6,
        "ten hours at a tenth of a kilowatt: {made}"
    );
    let day = sim.now().day_index();
    let row = sim.people().drive_day(owner, day).expect("a day");
    assert!(row.burned.is_empty());
}

#[test]
fn an_engine_leaves_the_hearth_the_fuel_it_keeps() {
    // An engine that burns coal, which a hearth burns too where someone knows how.
    let mut sim = world();
    let (owner, who, works) = a_hammer_works(&mut sim);
    let coal = good(&sim, "coal");
    engine_is(
        &mut sim,
        GoodPower {
            source: PowerSource::Fuel,
            rated_kw: 300.0,
            efficiency: 0.12,
            fuel: Some(coal),
            share: 1.0,
        },
    );
    // Nobody of the household burns coal at the hearth: it is all the engine's. Two kilograms are
    // less than two beginners' ten hours at the hammer take.
    set(&mut sim, owner, &[("gas_engine", 1.0), ("coal", 2.0)]);
    let made = forge(&mut sim, who, works, 600);
    let left = held(&sim, owner, "coal");
    assert!(
        made > 0.0 && left < 1e-9,
        "all of it is burned: {left} left, {made} made"
    );
    // Once one of them does, the engine leaves the days of it the hearth keeps, and no more.
    teach(&mut sim, who, &["coal_burning"]);
    let rules = sim.rules();
    let members = sim.people().household(owner).expect("a home").members.len();
    let day_kg =
        civ_agents::population::fuel_per_day(&rules.people, members, sim.now().day_index());
    let keep = rules.people.household.fuel_target_days * day_kg
        / civ_agents::params::fuel_ratio(&rules.catalog.goods, coal);
    assert!(keep > 1.0, "{keep}");
    sim.people_mut_for_tests().drive_days.clear();
    set(&mut sim, owner, &[("coal", keep + 2.0)]);
    let made = forge(&mut sim, who, works, 600);
    assert!(made > 0.0);
    let left = held(&sim, owner, "coal");
    assert!((left - keep).abs() < 1e-6, "{left} of {keep}");
    // With only the hearth's left, nothing turns.
    assert_eq!(forge(&mut sim, who, works, 600), 0.0);
    assert!((held(&sim, owner, "coal") - left).abs() < 1e-9);
}

#[test]
fn a_motor_on_a_line_turns_a_mill_by_what_its_station_gives_and_is_paid_for() {
    let mut sim = world();
    let homes = grown(&sim);
    let ((station, _), (home, who)) = (homes[0], homes[1]);
    let site = DriveBy::Site(give_wheel(&mut sim, station, 2.0));
    engine_is(
        &mut sim,
        GoodPower {
            source: PowerSource::Current,
            rated_kw: 1.0,
            efficiency: 0.8,
            fuel: None,
            share: 1.0,
        },
    );
    let grind = activity(&sim, "grind_grain_water");
    set(&mut sim, station, &[("dynamo", 1.0)]);
    set(
        &mut sim,
        home,
        &[
            ("gas_engine", 1.0),
            ("grain", 2000.0),
            ("flour", 0.0),
            ("water_wheel", 0.0),
        ],
    );
    // What it made, some of which pays for its current.
    let made = |sim: &Sim| {
        let flour = good(sim, "flour");
        let x = sim.people().household(home).expect("a home");
        x.flows.get(Flow::Made, flour)
    };
    let ground = |sim: &mut Sim| {
        let before = made(sim);
        sim.with_ctx_for_tests(|pop, ctx| pop.make_work_for_tests(ctx, who, grind, 60));
        made(sim) - before
    };
    assert_eq!(ground(&mut sim), 0.0, "a motor off the line turns nothing");
    let (building, line) = (sim.allocate_id_for_tests(), sim.allocate_id_for_tests());
    let wires = &mut sim.land_mut_for_tests().wires;
    wires.lines.push(a_line(line, station, vec![0]));
    wires.hookups.push(Hookup {
        building,
        household: home,
        line,
        ask_kw: 0.2,
        cut_off: false,
        lit_until: -1,
        cause: Cause::Served,
        asked: 0,
        served: 0,
    });
    let kcal = |sim: &Sim| {
        let g = &sim.rules().catalog.goods;
        civ_agents::person::stock_kcal(&sim.people().household(station).expect("it").stores, g)
    };
    // Asked with nothing to grind, so that the station's food is as it is now.
    set(&mut sim, home, &[("grain", 0.0)]);
    assert_eq!(ground(&mut sim), 0.0);
    set(&mut sim, home, &[("grain", 2000.0)]);
    let paid = kcal(&sim);
    let flour = ground(&mut sim);
    // An hour at the motor's one kilowatt: 0.06 kWh and 0.98 kg of flour a kilogram of grain, by no
    // more than its miller's hands feed the stones.
    let work = flour / 0.98 * 0.06;
    assert!(work > 0.0 && work <= 1.0 + 1e-9, "{work}");
    let (motor, dynamo) = (good(&sim, "gas_engine"), good(&sim, "dynamo"));
    let by = |g: usize| DriveBy::Good(g as u16);
    let turned = gave(&sim, home, by(motor));
    assert!((turned - work).abs() < 1e-9, "{turned} for {work}");
    // The station's dynamo gave the motor's current and the line's loss, and its wheel turned it.
    let sent = gave(&sim, station, by(dynamo));
    assert!(sent >= work / 0.8 - 1e-9, "{sent} for {work}");
    assert!((gave(&sim, station, site) - sent / 0.8).abs() < 1e-9);
    assert!(sent < work / 0.8 * 1.2, "a short line loses little: {sent}");
    // Its current is paid for by the meter, a tenth of a person's day of food a kilowatt-hour.
    let owed = work / 0.8 * 0.1 * sim.rules().people.household.daily_kcal_per_person;
    assert!((kcal(&sim) - paid - owed).abs() < 1e-3, "{owed}");
    // Cut off, it turns nothing again.
    sim.land_mut_for_tests().wires.hookups[0].cut_off = true;
    assert_eq!(ground(&mut sim), 0.0);
}

#[test]
fn neighbours_grind_at_an_engine_s_mill_for_a_toll() {
    let mut sim = world();
    let homes = grown(&sim);
    let settlement = |sim: &Sim, h| sim.people().household(h).expect("a home").settlement;
    let (owner, miller) = homes[0];
    let (customer, carrier) = homes
        .iter()
        .copied()
        .find(|&(h, _)| h != owner && settlement(&sim, h) == settlement(&sim, owner))
        .expect("a neighbour");
    set(&mut sim, owner, &[("gas_engine", 1.0), ("coal_gas", 20.0)]);
    set(&mut sim, customer, &[("grain", 60.0), ("flour", 0.0)]);
    let facts =
        |sim: &mut Sim| sim.with_ctx_for_tests(|pop, ctx| pop.mill_facts_for_tests(ctx, carrier));
    // Its owner knows no way of grinding by power: it is no mill.
    sim.with_ctx_for_tests(|pop, ctx| pop.drives_day_for_tests(ctx));
    assert!(facts(&mut sim).is_none());
    for t in ["rotary_quern", "jointed_frame", "water_wheel"] {
        let id = format!("core:technique/{t}");
        let i = sim.rules().catalog.technique_index(&id).expect("it");
        if !sim.people().person(miller).is_some_and(|p| p.knows(i)) {
            sim.introduce_technique(miller, &id, false).expect("taught");
        }
    }
    set(&mut sim, owner, &[("coal_gas", 20.0)]);
    sim.with_ctx_for_tests(|pop, ctx| pop.drives_day_for_tests(ctx));
    let mill = facts(&mut sim).expect("a mill to grind at");
    assert_eq!(mill.mill, owner);
    let used = |sim: &Sim| {
        let x = sim.people().household(customer).expect("a home");
        x.flows.get(Flow::Used, good(sim, "grain"))
    };
    let (before, flour) = (used(&sim), held(&sim, owner, "flour"));
    sim.with_ctx_for_tests(|pop, ctx| pop.mill_grind_for_tests(ctx, carrier, owner, 60));
    let ground = used(&sim) - before;
    assert!(ground > 0.0, "grain was ground");
    let row = sim.people().drive_day(owner, sim.now().day_index());
    let burned = row.expect("a day").burned[&(good(&sim, "coal_gas") as u16)];
    assert!((gas_kwh(&sim, burned, 0.12) - ground * 0.06).abs() < 1e-9);
    let toll = held(&sim, owner, "flour") - flour;
    assert!((toll - ground * 0.98 / 16.0).abs() < 1e-6, "{toll}");
    // Without gas it is no mill at the next midnight.
    set(&mut sim, owner, &[("coal_gas", 0.0)]);
    sim.people_mut_for_tests().drive_days.clear();
    sim.with_ctx_for_tests(|pop, ctx| pop.drives_day_for_tests(ctx));
    assert!(facts(&mut sim).is_none());
}

/// Teaches everyone grown of household `h` technique `t` and what it needs that they lack.
fn teach(sim: &mut Sim, who: PermanentId, techniques: &[&str]) {
    for t in techniques {
        let id = format!("core:technique/{t}");
        let i = sim.rules().catalog.technique_index(&id).expect("it");
        if !sim.people().person(who).is_some_and(|p| p.knows(i)) {
            sim.introduce_technique(who, &id, false).expect("taught");
        }
    }
}

#[test]
fn a_way_nothing_would_turn_is_left_out_for_want_of_a_drive() {
    let mut sim = world();
    let (h, who) = grown(&sim)[0];
    teach(
        &mut sim,
        who,
        &["rotary_quern", "jointed_frame", "water_wheel"],
    );
    set(
        &mut sim,
        h,
        &[("grain", 500.0), ("flour", 0.0), ("water_wheel", 1.0)],
    );
    give_wheel(&mut sim, h, 2.0);
    // Into the morning.
    let doy = sim.now().day_index().rem_euclid(365);
    let (rise, _) = civ_agents::needs::daylight(sim.rules().people.latitude_deg, doy);
    let to = (rise + 120 - sim.now().minute_of_day()).rem_euclid(MINUTES_PER_DAY);
    sim.advance_minutes(to).expect("lives");
    set(
        &mut sim,
        h,
        &[("grain", 500.0), ("flour", 0.0), ("water_wheel", 1.0)],
    );
    // A choice's receipt keeps the first few it left out, so there is only the mill to look at, and
    // rest: study is weighed by none but pupils.
    // With nothing ready to eat, flour is wanted.
    let food = |g: &civ_agents::params::GoodDef| g.edible() && !g.kept_back();
    let ready: Vec<bool> = sim.rules().catalog.goods.iter().map(food).collect();
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == h {
            for (kg, _) in x.stores.iter_mut().zip(&ready).filter(|(_, r)| **r) {
                *kg = 0.0;
            }
        }
    }
    let grind = activity(&sim, "grind_grain_water");
    let rules = sim.rules_mut_for_tests().expect("rules of its own");
    for (i, a) in rules.catalog.activities.iter_mut().enumerate() {
        if i != grind && a.behavior != Behavior::Rest {
            a.behavior = Behavior::Study;
        }
    }
    let left_out = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.decide_now_for_tests(ctx, who));
        let p = sim.people().person(who).expect("them");
        let r = p.receipts.back().expect("a receipt");
        r.excluded
            .iter()
            .find(|e| usize::from(e.0) == grind)
            .map(|e| e.1)
    };
    // The river dry, a wheel standing in it turns nothing.
    sim.land_mut_for_tests().reach_discharges[0] = 0.0;
    assert_eq!(left_out(&mut sim), Some(Reason::NoDrive));
    sim.land_mut_for_tests().reach_discharges[0] = 50.0;
    assert_ne!(left_out(&mut sim), Some(Reason::NoDrive));
}

#[test]
fn a_household_wants_an_engine_where_it_would_save_more_hours_than_it_costs() {
    let mut sim = world();
    let (h, who) = grown(&sim)[0];
    let engine = good(&sim, "gas_engine");
    let wants = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.tools_wanted_for_tests(ctx, h))[engine]
    };
    let gas = |sim: &mut Sim, kg: f64| set(sim, h, &[("coal_gas", kg)]);
    set(&mut sim, h, &[("water_wheel", 0.0), ("gas_engine", 0.0)]);
    teach(
        &mut sim,
        who,
        &["rotary_quern", "jointed_frame", "water_wheel", "gas_engine"],
    );
    gas(&mut sim, 20.0);
    // A dear engine saves a household grinding its own flour nothing.
    let recipe = sim
        .rules()
        .catalog
        .recipes
        .iter()
        .position(|r| r.outputs.first().is_some_and(|o| o.0 == engine))
        .expect("a way of making it");
    let cost = |sim: &mut Sim, hours: f64| {
        let rules = sim.rules_mut_for_tests().expect("rules of its own");
        let r = &mut rules.catalog.recipes[recipe];
        (r.unit_h, r.inputs, r.session_inputs, r.tools) =
            (hours, Vec::new(), Vec::new(), Vec::new());
    };
    cost(&mut sim, 1.0e6);
    assert_eq!(wants(&mut sim), 0.0);
    // One that costs a few days does.
    cost(&mut sim, 20.0);
    assert_eq!(wants(&mut sim), 1.0);
    // But not where it has no gas, nor a way to any, nor a neighbour who offers some; and one it has
    // is not kept up there either.
    gas(&mut sim, 0.0);
    assert_eq!(wants(&mut sim), 0.0, "nothing to feed it");
    set(&mut sim, h, &[("gas_engine", 0.95)]);
    assert_eq!(wants(&mut sim), 0.0);
    gas(&mut sim, 20.0);
    assert_eq!(wants(&mut sim), 1.0, "kept up");
    gas(&mut sim, 0.0);
    set(&mut sim, h, &[("gas_engine", 0.0)]);
    let (seller, _) = grown(&sim)
        .into_iter()
        .find(|&(o, _)| {
            o != h
                && sim.people().household(o).expect("a home").settlement
                    == sim.people().household(h).expect("a home").settlement
        })
        .expect("a neighbour");
    let offer = civ_agents::market::Offer {
        good: good(&sim, "coal_gas") as u16,
        payment: good(&sim, "grain") as u16,
        price: 1.0,
        units: 5.0,
        ask_h: 1.0,
    };
    let offers = |sim: &mut Sim, rows: Vec<civ_agents::market::Offer>| {
        for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
            if x.id == seller {
                x.offers = rows.clone();
            }
        }
    };
    offers(&mut sim, vec![offer]);
    assert_eq!(wants(&mut sim), 1.0, "gas to be bought");
    offers(&mut sim, Vec::new());
    assert_eq!(wants(&mut sim), 0.0);
    // Nor a destructor, however cheap, where no tip holds refuse.
    let destructor = good(&sim, "destructor");
    teach(&mut sim, who, &["refuse_destructor"]);
    let rules = sim.rules_mut_for_tests().expect("rules of its own");
    for r in &mut rules.catalog.recipes {
        if r.outputs.first().is_some_and(|o| o.0 == destructor) {
            (r.unit_h, r.inputs, r.tools) = (20.0, Vec::new(), Vec::new());
        }
    }
    let theirs = sim.with_ctx_for_tests(|pop, ctx| pop.tools_wanted_for_tests(ctx, h));
    assert_eq!(theirs[destructor], 0.0, "no refuse");
    gas(&mut sim, 20.0);
    // Not to one that knows no powered way.
    let (other, maker) = grown(&sim)[1];
    let t = sim
        .rules()
        .catalog
        .technique_index("core:technique/gas_engine")
        .expect("it");
    let now = sim.now();
    for (_, p) in sim.people_mut_for_tests().people.iter_mut() {
        if p.id == maker {
            p.learn(t, 1.0, maker, 1.0, now);
        }
    }
    set(&mut sim, other, &[("coal_gas", 20.0)]);
    let theirs = sim.with_ctx_for_tests(|pop, ctx| pop.tools_wanted_for_tests(ctx, other));
    assert_eq!(theirs[engine], 0.0);
}

#[test]
fn a_neighbour_at_a_wheel_grinds_by_its_water_alone() {
    let mut sim = world();
    let homes = grown(&sim);
    let settlement = |sim: &Sim, h| sim.people().household(h).expect("a home").settlement;
    let (owner, _) = homes[0];
    let (customer, carrier) = homes
        .iter()
        .copied()
        .find(|&(h, _)| h != owner && settlement(&sim, h) == settlement(&sim, owner))
        .expect("a neighbour");
    let mill = give_wheel(&mut sim, owner, 0.5);
    let engine = DriveBy::Good(good(&sim, "gas_engine") as u16);
    let own = [
        ("water_wheel", 1.0),
        ("gas_engine", 1.0),
        ("coal_gas", 20.0),
    ];
    set(&mut sim, owner, &own);
    set(&mut sim, customer, &[("grain", 60.0), ("flour", 0.0)]);
    let facts =
        |sim: &mut Sim| sim.with_ctx_for_tests(|pop, ctx| pop.mill_facts_for_tests(ctx, carrier));
    let grind = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.mill_grind_for_tests(ctx, carrier, mill, 24));
    };
    sim.with_ctx_for_tests(|pop, ctx| pop.drives_day_for_tests(ctx));
    assert_eq!(facts(&mut sim).expect("a mill").mill, mill);
    grind(&mut sim);
    // Two fifths of an hour of half a kilowatt, and none of the owner's gas.
    let given = gave(&sim, owner, DriveBy::Site(mill));
    assert!((given - 0.2).abs() < 1e-9, "{given}");
    assert_eq!(gave(&sim, owner, engine), 0.0);
    // On a dry river it is no mill, whatever engine stands by it.
    sim.land_mut_for_tests().reach_discharges[0] = 0.0;
    set(&mut sim, owner, &own);
    set(&mut sim, customer, &[("grain", 60.0), ("flour", 0.0)]);
    assert!(facts(&mut sim).is_none());
    grind(&mut sim);
    assert_eq!(gave(&sim, owner, engine), 0.0);
    assert_eq!(held(&sim, customer, "grain"), 60.0);
}

#[test]
fn a_drive_that_changes_hands_takes_the_day_it_has_given_with_it() {
    let mut sim = world();
    let (owner, who, works) = a_hammer_works(&mut sim);
    let (buyer, _) = grown(&sim)[1];
    let gas = good(&sim, "gas_engine");
    let engine = DriveBy::Good(gas as u16);
    let fuel = Some(good(&sim, "coal_gas"));
    engine_is(
        &mut sim,
        GoodPower {
            source: PowerSource::Fuel,
            rated_kw: 0.1,
            efficiency: 0.12,
            fuel,
            share: 1.0,
        },
    );
    set(&mut sim, owner, &[("gas_engine", 2.0), ("coal_gas", 50.0)]);
    let made = forge(&mut sim, who, works, 600);
    assert!(
        (made - 2.0).abs() < 1e-9,
        "two engines for ten hours: {made}"
    );
    // Half of what the two gave goes with the one, but for what they have worn.
    let left = held(&sim, owner, "gas_engine");
    assert!(sim.with_ctx_for_tests(|pop, ctx| pop.transfer_for_tests(ctx, owner, buyer, gas, 1.0)));
    let (kept, gone) = (gave(&sim, owner, engine), gave(&sim, buyer, engine));
    assert!((gone - made / left).abs() < 1e-9, "{gone}");
    assert!((kept + gone - made).abs() < 1e-9, "{kept} and {gone}");
}

#[test]
fn a_household_resolved_day_holds_a_wheel_to_its_day() {
    // ADR-0032 §2: a crew's sessions are held while the day is lived and its machine run once, after
    // what the same wheel ground for a neighbour meanwhile.
    let mut sim = world();
    let (owner, who, works) = a_hammer_works(&mut sim);
    let (_, hand) = grown(&sim)[1];
    let customer = sim.people().person(hand).expect("one").household;
    let kw = 0.25;
    let id = give_wheel(&mut sim, owner, kw);
    let site = DriveBy::Site(id);
    set(&mut sim, owner, &[("water_wheel", 1.0)]);
    set(&mut sim, customer, &[("grain", 5000.0)]);
    let (iron, by) = (good(&sim, "iron"), activity(&sim, "forge_bar_by_hammer"));
    sim.with_ctx_for_tests(|pop, ctx| pop.resolving_for_tests(ctx, true));
    // At the stones for a family that eats its flour as fast as it comes, until less of the wheel's
    // day is left than the crew's shift: a machine runs for one shift of ten hours, whatever its
    // hands gave (slice B11a), and so here not for want of hands or hours, but of the wheel's.
    let shift_h = sim.rules().people.firm.shift_h;
    for _ in 0..24 {
        if gave(&sim, owner, site) > kw * (DRIVE_HOURS - shift_h) {
            break;
        }
        set(&mut sim, customer, &[("flour", 0.0)]);
        sim.with_ctx_for_tests(|pop, ctx| pop.mill_grind_for_tests(ctx, hand, id, 240));
    }
    for p in [who, hand, who, hand] {
        sim.with_ctx_for_tests(|pop, ctx| pop.firm_make_for_tests(ctx, p, by, 600, works));
    }
    let ground = gave(&sim, owner, site);
    let most = kw * DRIVE_HOURS;
    assert!(
        ground > most - kw * shift_h && ground < most,
        "some of the day is left, less than a shift: {ground} of {most} kWh"
    );
    sim.with_ctx_for_tests(|pop, ctx| pop.resolving_for_tests(ctx, false));
    let made = sim.people().firm(works).expect("works").stores[iron];
    let given = gave(&sim, owner, site);
    assert!((given - most).abs() < 1e-9, "all of it: {given}");
    assert!((made - (given - ground)).abs() < 1e-9, "{made} kg");
}

#[test]
fn a_mill_s_wheel_is_held_to_its_day_however_the_days_are_lived() {
    // Days by the clock, by household and Accelerated, with a wheel whose neighbours grind at it by
    // their own choice, all but three hours of the day given already: it turns for those and never
    // longer than its day, by what it wore. (At the tenth of a kilowatt this once had, which kept
    // them half a day a load, nobody goes: slice B29 charges them the hours they sit.)
    let (kw, left_h) = (0.5, 3.0);
    for way in ["by the clock", "by household", "Accelerated"] {
        let mut sim = world();
        let (owner, _) = grown(&sim)[0];
        let mill = give_wheel(&mut sim, owner, kw);
        match way {
            "by household" => {
                let all: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
                sim.set_household_resolved(all);
            }
            "Accelerated" => sim.set_speed(civ_sim::SPEED_MAX).expect("Max"),
            _ => {}
        }
        sim.advance_to_midnight().expect("lives");
        // On the reach that carries most, as from midnight the river's own flow turns it.
        let flows = &sim.land().reach_discharges;
        let most_water = (0..flows.len()).max_by(|&a, &b| flows[a].total_cmp(&flows[b]));
        let site = sim.land_mut_for_tests().installations.last_mut();
        site.expect("the wheel").reach = most_water.expect("a river") as u32;
        let wheel = good(&sim, "water_wheel");
        let life = sim.rules().catalog.goods[wheel]
            .tool
            .as_ref()
            .expect("a tool")
            .life_h;
        let mut most = 0.0f64;
        for _ in 0..4 {
            for (h, _) in grown(&sim) {
                let grain = if h == owner { 0.0 } else { 400.0 };
                set(&mut sim, h, &[("grain", grain), ("flour", 0.0)]);
            }
            set(&mut sim, owner, &[("water_wheel", 1.0), ("flour", 50.0)]);
            // A household day is lived at the midnight these minutes end with.
            let row = DriveDay {
                day: sim.now().day_index() + i64::from(way == "by household"),
                turned_h: [(mill, DRIVE_HOURS - left_h)].into(),
                ..DriveDay::default()
            };
            sim.people_mut_for_tests().drive_days.insert(owner, row);
            sim.advance_minutes(MINUTES_PER_DAY).expect("lives");
            let hours = (1.0 - held(&sim, owner, "water_wheel")) * life;
            assert!(hours <= left_h + 1e-6, "{way}: {hours} h");
            most = most.max(hours);
        }
        assert!(
            most > left_h - 0.5,
            "{way}: it turned nearly all of them, {most} h"
        );
    }
}

#[test]
fn days_spread_over_the_clock_keep_the_books_of_a_world_with_a_mill_and_a_works() {
    // Live-scale slice L06.4: whatever a mill, a works' hammer and its hands make of days their
    // households live one after another, nobody and nothing is lost between two of them.
    let mut sim = world();
    let (owner, _, _) = a_hammer_works(&mut sim);
    give_wheel(&mut sim, owner, 0.5);
    set(&mut sim, owner, &[("water_wheel", 1.0)]);
    let all: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
    sim.set_household_days_spread(true);
    sim.set_household_resolved(all);
    sim.advance_to_midnight().expect("lives");
    let lived: Vec<PermanentId> = sim.people().people.iter().map(|(_, p)| p.id).collect();
    let before = (sim.people().goods_held(), sim.people().flows());
    let mut half_lived = 0;
    for _ in 0..20 {
        for minutes in [11 * 60 + 17, MINUTES_PER_DAY - (11 * 60 + 17)] {
            sim.advance_minutes(minutes).expect("lives");
            let people = sim.people();
            half_lived += usize::from(
                sim.now().minute_of_day() != 0 && people.households_left().next().is_some(),
            );
            let after = (people.goods_held(), people.flows());
            let gaps = civ_agents::population::unaccounted(
                before.0.len().max(after.0.len()),
                (&before.0, &before.1),
                (&after.0, &after.1),
            );
            assert!(
                gaps.is_empty(),
                "the books balance, coin and all: {gaps:?} at {:?}",
                sim.now()
            );
            assert!(people.problems(u64::MAX, usize::MAX).is_empty());
            assert!(people.resolution_problems().is_empty());
        }
    }
    assert_eq!(half_lived, 20, "each noon found a day half lived");
    for id in lived {
        let r = &sim.people().records[&id];
        assert!(
            sim.people().person(id).is_some() || r.died.is_some() || r.left.is_some(),
            "{} lives, or how they went is known",
            r.given
        );
    }
}

#[test]
fn a_day_half_given_is_saved_and_goes_on_alike() {
    let mut sim = world();
    let (owner, who, works) = a_hammer_works(&mut sim);
    let site = DriveBy::Site(give_wheel(&mut sim, owner, 0.25));
    set(
        &mut sim,
        owner,
        &[
            ("water_wheel", 1.0),
            ("gas_engine", 1.0),
            ("coal_gas", 30.0),
        ],
    );
    sim.advance_minutes(12 * 60).expect("to midday");
    forge(&mut sim, who, works, 600);
    let given = gave(&sim, owner, site);
    assert!(given > 0.0 && given < 0.25 * DRIVE_HOURS);
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved = persist::save(
        &mut sim,
        &saves,
        commons_persist::SaveKind::Manual,
        "drives",
    )
    .expect("saves");
    let mut loaded = persist::load(&saved.path, content()).expect("loads");
    assert_eq!(loaded.people().drive_days, sim.people().drive_days);
    // What is left of the day is as much in both, and both live on alike.
    let alike = |a: &Sim, b: &Sim| {
        for (x, y) in persist::encode_sections(a)
            .iter()
            .zip(&persist::encode_sections(b))
        {
            assert!(x.bytes == y.bytes, "section `{}` differs", x.tag);
        }
    };
    for _ in 0..4 {
        let (a, b) = (
            forge(&mut sim, who, works, 600),
            forge(&mut loaded, who, works, 600),
        );
        assert_eq!(a, b);
    }
    assert!(gave(&sim, owner, site) <= 0.25 * DRIVE_HOURS + 1e-9);
    alike(&sim, &loaded);
    for s in [&mut sim, &mut loaded] {
        s.advance_minutes(3 * MINUTES_PER_DAY).expect("lives");
    }
    alike(&sim, &loaded);
}
