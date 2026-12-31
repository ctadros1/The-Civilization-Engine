//! Force between polities (ADR-0023; plan §7, M6c). Slice BI: a household short of food may take
//! from a home of another settlement its people have seen, and only from one they have seen; one
//! who knows who took from their settlement's stores holds that the takers' polity harms theirs,
//! and their household holds the issue `raided`; a stranger from elsewhere is not named; and the
//! incident keeps the taker's settlement through a save.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::crime::{Belief, Incident, KnownAmount, Outcome, Source};
use civ_agents::params::GoodUse;
use civ_agents::places::PlaceHow;
use civ_agents::views::Domain;
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_sim::{NewWorld, Sim, persist};

const PRESET: &str = "core:worldgen/river_valley";
const DAY: i64 = 24 * 60;
/// A world whose two villages reach each other on foot, for the scenes where a band walks from
/// one to the other. On worlds 3 and 12 they stand on opposite banks of the valley's river, too
/// big to wade, which they once reached each other round where it enters the map; that way does
/// not exist beyond the map and is closed (§9, "A river entering from beyond the map is not
/// walked round"). On world 1 the walk is about 1.8 hours.
const MET: u64 = 1;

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

/// Two villages of `band`, founded apart and unknown to each other, with a fixed identity.
fn two_villages(seed: u64, band: u32) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Neighbours".to_owned(),
            seed,
            preset_id: PRESET.to_owned(),
            size_cells: 768,
            band_size: band,
            neighbours: vec![band],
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

/// The households of settlement `s` with people, in id order.
fn households_of(sim: &Sim, s: PermanentId) -> Vec<PermanentId> {
    let mut out: Vec<PermanentId> = sim
        .people()
        .households
        .iter()
        .filter(|(_, h)| h.settlement == Some(s) && !h.members.is_empty())
        .map(|(_, h)| h.id)
        .collect();
    out.sort_unstable();
    out
}

#[test]
fn a_household_short_of_food_takes_only_from_homes_of_another_settlement_it_has_seen() {
    let mut sim = two_villages(3, 30);
    sim.advance_minutes(DAY).expect("advances");
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let (ours, theirs) = (households_of(&sim, a), households_of(&sim, b));
    let (taker, held) = (ours[0], theirs[0]);
    let rules = sim.rules().clone();
    let goods = &rules.catalog.goods;
    let provisions = goods
        .iter()
        .position(|g| g.id == "core:good/provisions")
        .expect("provisions");
    let day = sim.now().day_index();
    {
        let pop = sim.people_mut_for_tests();
        let at = pop.household(taker).expect("the taker's household").home;
        // A household of the other village lives a short walk from the taker's home: the M5
        // worlds' villages are kilometres apart, beyond what anyone walks to take.
        for (_, h) in pop.households.iter_mut() {
            if h.id == held {
                h.home = (at.0 + 40.0, at.1);
            }
            let ours = h.settlement == Some(a);
            for (kg, g) in h.stores.iter_mut().zip(goods) {
                if g.purpose == GoodUse::Food && (ours || h.id == held) {
                    *kg = 0.0;
                }
            }
            if h.id == held {
                let need = h.members.len() as f64 * rules.people.household.daily_kcal_per_person;
                h.stores[provisions] = 30.0 * need / goods[provisions].kcal_per_kg;
            }
        }
        // Only the taker's household has seen the other village's homes.
        pop.known_places.learn(taker, b, day, PlaceHow::Seen, None);
        let members = pop.household(taker).expect("household").members.clone();
        for (_, p) in pop.people.iter_mut() {
            if members.contains(&p.id) {
                p.objection = 0.0;
            }
        }
    }
    let mut found: Option<Incident> = None;
    for _ in 0..30 {
        sim.advance_minutes(DAY).expect("advances");
        found = sim
            .people()
            .order
            .incidents
            .iter()
            .find(|i| i.across.is_some())
            .cloned();
        if found.is_some() {
            break;
        }
    }
    let i = found.expect("someone of the hungry household went to the store it had seen");
    assert_eq!(i.actor_household, taker);
    assert_eq!(i.target, held);
    assert_eq!(
        i.across,
        Some(a),
        "the incident names the taker's settlement"
    );
    // Nobody else of the village went there: they had never seen it.
    assert!(
        sim.people()
            .order
            .incidents
            .iter()
            .filter(|x| x.target == held)
            .all(|x| x.actor_household == taker)
    );
    // Those of the other village who saw it name the taker only if they know them.
    let tp = &rules.people.ties;
    let pop = sim.people();
    for &w in &i.seen_by {
        let Some(belief) = pop.order.belief(w, i.id) else {
            continue;
        };
        let theirs = pop
            .person(w)
            .and_then(|p| pop.household(p.household))
            .and_then(|x| x.settlement)
            == Some(b);
        if theirs
            && pop
                .ties
                .tie(w, i.actor, sim.now().day_index(), tp)
                .is_none()
        {
            assert_eq!(belief.taker, None, "a stranger from elsewhere is not named");
        }
    }
}

#[test]
fn knowing_who_of_another_village_took_holds_its_polity_harms_ours_and_raises_raided() {
    let mut sim = two_villages(3, 30);
    sim.advance_minutes(DAY).expect("advances");
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let (ours, theirs) = (households_of(&sim, a), households_of(&sim, b));
    let (taker_hh, held) = (ours[0], theirs[0]);
    let now = sim.now();
    let day = now.day_index();
    let pop = sim.people();
    let taker = pop.household(taker_hh).expect("household").members[0];
    let holder = pop.household(held).expect("household").members[0];
    let polity_a = pop
        .polities
        .iter()
        .find(|p| p.settlement == a)
        .expect("a polity")
        .id;
    let rp = sim.rules().people.relations.clone();
    let before = sim
        .people()
        .polity_views
        .of(holder, polity_a, day, &rp)
        .map_or(rp.prior as f32, |v| v.yes[Domain::HarmsUs.index()]);
    assert!(
        !sim.people().raided_within_for_tests(held, day - 365),
        "nothing taken yet"
    );
    let id = {
        let order = &mut sim.people_mut_for_tests().order;
        let id = order.incidents.last().map_or(1, |i| i.id + 1);
        order.incidents.push(Incident {
            id,
            at: now,
            actor: taker,
            actor_household: taker_hh,
            target: held,
            place: (0.0, 0.0),
            outcome: Outcome::Taken,
            goods: Vec::new(),
            kcal: 5_000.0,
            seen_by: Vec::new(),
            noticed: true,
            food_days: f32::NAN,
            richer: f32::NAN,
            across: Some(a),
        });
        order.amounts.push(KnownAmount {
            household: held,
            incident: id,
            kcal: 5_000.0,
            lost: true,
            day,
        });
        id
    };
    // Their household found the loss and knows nobody for it: not yet raided, as they know.
    assert!(!sim.people().raided_within_for_tests(held, day - 365));
    sim.with_ctx_for_tests(|pop, ctx| {
        pop.come_to_believe_for_tests(
            ctx,
            Belief {
                holder,
                incident: id,
                taker: Some(taker),
                source: Source::Told,
                from: None,
                origin: None,
                day,
            },
        );
    });
    assert!(
        sim.people().raided_within_for_tests(held, day - 365),
        "a household that knows who of another village took from it holds `raided`"
    );
    let after = sim
        .people()
        .polity_views
        .of(holder, polity_a, day, &rp)
        .expect("a view of the takers' polity")
        .yes[Domain::HarmsUs.index()];
    assert!(
        (f64::from(after - before) - rp.heard_taking).abs() < 1e-4,
        "told of it: `heard_taking` toward harms us ({before} -> {after})"
    );
    // The incident keeps the taker's settlement through a save.
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved = persist::save(
        &mut sim,
        &saves,
        commons_persist::SaveKind::Manual,
        "raided",
    )
    .expect("saves");
    let loaded = persist::load(&saved.path, content()).expect("loads");
    let i = loaded
        .people()
        .order
        .incident(id)
        .expect("the incident is kept");
    assert_eq!(i.across, Some(a));
    assert!(loaded.people().raided_within_for_tests(held, day - 365));
}

/// A band of `n` adults of settlement `a`, called by the first, to the first household of `b`,
/// mustering at `muster_hour` the next day: set down as if called (the calling is a choice weighed
/// elsewhere; this shows what follows from it).
fn a_band(sim: &mut Sim, a: PermanentId, b: PermanentId, n: usize, muster_hour: i64) -> u32 {
    use civ_agents::war::{Band, BandPurpose, BandStage};
    let now = sim.now();
    let adult = sim.rules().people.bands.min_age;
    let theirs = households_of(sim, b)[0];
    let pop = sim.people_mut_for_tests();
    let place = pop.household(theirs).expect("household").home;
    let mut adults: Vec<PermanentId> = pop
        .people
        .iter()
        .filter(|(_, p)| p.age_years(now) >= adult && p.age_years(now) <= 50.0)
        .filter(|(_, p)| pop.household(p.household).and_then(|x| x.settlement) == Some(a))
        .map(|(_, p)| p.id)
        .collect();
    adults.sort_unstable();
    adults.truncate(n);
    let id = pop.order.bands.last().map_or(1, |x| x.id + 1);
    pop.order.bands.push(Band {
        id,
        organizer: adults[0],
        settlement: a,
        purpose: BandPurpose::Take,
        target: theirs,
        place,
        called: now.minutes(),
        muster: (now.day_index() + 1) * DAY + muster_hour * 60,
        members: adults,
        asked: Vec::new(),
        mustered: Vec::new(),
        arrived: Vec::new(),
        home: Vec::new(),
        stage: BandStage::Called,
        since: now.minutes(),
        clash: None,
        incident: None,
        law: None,
        taken: Vec::new(),
        taken_kcal: 0.0,
        approach: None,
        held: None,
    });
    id
}

/// A band set on taking: its people stand against whoever stands at the household until they
/// have taken (the scene's matter is what follows a taking, not whether one is made).
fn set_on_taking(sim: &mut Sim) {
    sim.rules_mut_for_tests()
        .expect("rules of its own")
        .people
        .bands
        .will_band = 8.0;
}

#[test]
fn a_band_musters_walks_to_the_household_meets_whoever_stands_and_comes_home() {
    use civ_agents::war::BandStage;
    let mut sim = two_villages(MET, 30);
    sim.advance_minutes(DAY).expect("advances");
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let id = a_band(&mut sim, a, b, 5, 10);
    // The observer sees it called (wire 1.74), and who said they would go.
    let lines = civ_sim::frames::people::band_lines(&sim);
    let (_, going, words) = lines.iter().find(|l| l.0 == id).expect("it is shown");
    assert_eq!(going.len(), 5);
    assert!(words.contains("has called 5 of"), "{words}");
    let mut seen_out = false;
    for _ in 0..(3 * 24) {
        sim.advance_minutes(60).expect("advances");
        if let Some((_, _, w)) = civ_sim::frames::people::band_lines(&sim)
            .into_iter()
            .find(|l| l.0 == id)
            && w.contains(" leads ")
        {
            seen_out = true;
        }
        let band = sim
            .people()
            .order
            .bands
            .iter()
            .find(|x| x.id == id)
            .expect("band");
        if band.stage.over() {
            break;
        }
    }
    assert!(seen_out, "the observer saw it out");
    assert!(
        civ_sim::frames::people::band_lines(&sim)
            .iter()
            .all(|l| l.0 != id),
        "a band home is no longer shown"
    );
    let pop = sim.people();
    let band = pop.order.bands.iter().find(|x| x.id == id).expect("band");
    assert!(
        band.stage == BandStage::Home,
        "the band went and came home: {:?}, {} of {} came to the muster",
        band.stage,
        band.mustered.len(),
        band.members.len()
    );
    assert!(band.mustered.len() >= 2, "muster is who comes");
    assert!(band.mustered.iter().all(|m| band.members.contains(m)));
    let clash = pop
        .order
        .clashes
        .iter()
        .find(|c| Some(c.id) == band.clash)
        .expect("it met what it met");
    // Everyone of the band in it came at the muster and arrived; at most two blows a pair a
    // minute; an incident across the boundary records it.
    for f in clash
        .fighters
        .iter()
        .filter(|f| f.side == civ_agents::war::Side::Band)
    {
        assert!(band.arrived.contains(&f.person));
    }
    assert!(clash.blows.len() <= 2 * clash.frontage as usize * usize::from(clash.minutes.max(1)));
    let incident = pop
        .order
        .incidents
        .iter()
        .rev()
        .find(|i| i.target == band.target)
        .expect("the taking or the try is an incident");
    assert_eq!(incident.across, Some(a));
    assert!(
        pop.chronicle
            .iter()
            .any(|e| e.kind == civ_agents::history::ChronicleKind::Raid)
    );
    // What the band took is what the incident records.
    assert!((incident.kcal - band.taken_kcal).abs() < 1.0);
    if let Some(e) = pop
        .chronicle
        .iter()
        .rev()
        .find(|e| e.kind == civ_agents::history::ChronicleKind::Raid)
    {
        eprintln!(
            "{} of {} came to the muster, {} arrived; {} minutes, {:?}: {}",
            band.mustered.len(),
            band.members.len(),
            band.arrived.len(),
            clash.minutes,
            clash.ended,
            e.name
        );
    }
}

/// What `people` people of a household hold into a fight from `held`, each a good and how much of
/// it is in its store, by the core content.
fn armed_with(held: &[(&str, f64)], people: usize) -> Vec<civ_agents::war::Holding> {
    let goods = &content().catalog.goods;
    let mut stores = vec![0.0; goods.len()];
    for &(id, amount) in held {
        let g = goods.iter().position(|g| g.id == id).expect("a good");
        stores[g] = amount;
    }
    civ_agents::war::holdings(goods, &stores, people)
}

#[test]
fn a_worn_tool_is_held_into_a_fight_and_a_spent_one_is_not() {
    use civ_agents::war::Holding::{Axe, Hands, Spear};
    // A spear used for one hunt of three hours, of the hundred it lasts, is a spear still.
    assert_eq!(armed_with(&[("core:good/spear", 0.97)], 2), [Spear, Hands]);
    // Two and part of a third are three; whole ones count as they did.
    assert_eq!(
        armed_with(&[("core:good/spear", 2.3)], 4),
        [Spear, Spear, Spear, Hands]
    );
    assert_eq!(
        armed_with(&[("core:good/spear", 2.0)], 3),
        [Spear, Spear, Hands]
    );
    // Too little left to work with is too little to fight with.
    let least = civ_agents::decide::MIN_TOOL;
    assert_eq!(armed_with(&[("core:good/spear", least)], 1), [Spear]);
    assert_eq!(armed_with(&[("core:good/spear", least / 2.0)], 1), [Hands]);
    assert_eq!(armed_with(&[], 1), [Hands]);
    // Metal axes serve as axes, worn or whole, and spears are taken up before them.
    for axe in [
        "core:good/axe",
        "core:good/copper_axe",
        "core:good/iron_axe",
    ] {
        assert_eq!(armed_with(&[(axe, 1.0)], 2), [Axe, Hands], "{axe}");
        assert_eq!(armed_with(&[(axe, 0.5)], 2), [Axe, Hands], "{axe}");
        assert_eq!(armed_with(&[(axe, least / 2.0)], 1), [Hands], "{axe}");
        assert_eq!(
            armed_with(&[(axe, 0.5), ("core:good/spear", 0.5)], 3),
            [Spear, Axe, Hands],
            "{axe}"
        );
    }
    // Nobody holds two.
    assert_eq!(armed_with(&[("core:good/spear", 9.0)], 2), [Spear, Spear]);
}

#[test]
fn both_sides_of_a_raid_fight_with_the_worn_tools_their_households_hold() {
    use std::collections::BTreeMap;

    use civ_agents::war::{BandStage, Holding, Side, holdings};
    let mut sim = two_villages(MET, 30);
    // Two in the night, when a household is at home.
    sim.advance_minutes(DAY + 2 * 60).expect("advances");
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let id = a_band(&mut sim, a, b, 5, 10);
    let goods = sim.rules().catalog.goods.clone();
    let good = |id: &str| goods.iter().position(|g| g.id == id).expect("a good");
    let (spear, iron_axe) = (good("core:good/spear"), good("core:good/iron_axe"));
    let arms = [
        spear,
        iron_axe,
        good("core:good/axe"),
        good("core:good/copper_axe"),
    ];
    let pop = sim.people_mut_for_tests();
    // The band stands at the household, those who said they would come all there.
    let band = pop
        .order
        .bands
        .iter_mut()
        .find(|x| x.id == id)
        .expect("band");
    band.stage = BandStage::Out;
    band.mustered = band.members.clone();
    band.arrived = band.members.clone();
    let (target, place) = (band.target, band.place);
    let raiders: Vec<PermanentId> = band.members.clone();
    let mut home_of: BTreeMap<PermanentId, PermanentId> = BTreeMap::new();
    for (_, p) in pop.people.iter_mut() {
        home_of.insert(p.id, p.household);
        if p.household == target {
            p.pos = place;
            p.trip = None;
        }
    }
    // Each household of the band has one spear, used for a hunt; the one raided has an iron axe,
    // half worn.
    let raiding: Vec<PermanentId> = raiders.iter().map(|m| home_of[m]).collect();
    let mut stores: BTreeMap<PermanentId, Vec<f64>> = BTreeMap::new();
    for (_, h) in pop.households.iter_mut() {
        if raiding.contains(&h.id) || h.id == target {
            for g in arms {
                h.stores[g] = 0.0;
            }
            if h.id == target {
                h.stores[iron_axe] = 0.5;
            } else {
                h.stores[spear] = 0.97;
            }
        }
        stores.insert(h.id, h.stores.clone());
    }
    sim.with_ctx_for_tests(|pop, ctx| pop.clash_for_tests(ctx, id));
    let order = &sim.people().order;
    let band = order.bands.iter().find(|x| x.id == id).expect("band");
    let clash = order
        .clashes
        .iter()
        .find(|c| Some(c.id) == band.clash)
        .expect("it met what it met");
    let mut held: BTreeMap<(Side, PermanentId), Vec<Holding>> = BTreeMap::new();
    for f in &clash.fighters {
        held.entry((f.side, home_of[&f.person]))
            .or_default()
            .push(f.holds);
    }
    let count = |v: &[Holding], h: Holding| v.iter().filter(|&&x| x == h).count();
    for (&(side, hh), held) in &held {
        // What anyone who knew the household's store would reckon is what it fights with.
        assert_eq!(held, &holdings(&goods, &stores[&hh], held.len()));
        if side == Side::Band {
            assert_eq!(count(held, Holding::Spear), 1, "one spear: {held:?}");
            assert_eq!(count(held, Holding::Axe), 0, "no axe: {held:?}");
        }
    }
    assert_eq!(
        clash
            .fighters
            .iter()
            .filter(|f| f.side == Side::Band)
            .count(),
        raiders.len()
    );
    let theirs = held
        .get(&(Side::Defence, target))
        .expect("the household was at home");
    assert_eq!(count(theirs, Holding::Axe), 1, "one axe: {theirs:?}");
    assert_eq!(count(theirs, Holding::Spear), 0, "no spear: {theirs:?}");
}

#[test]
fn a_band_out_saves_and_loads_and_goes_on_alike() {
    use civ_agents::war::BandStage;
    let mut sim = two_villages(3, 30);
    sim.advance_minutes(DAY).expect("advances");
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let id = a_band(&mut sim, a, b, 5, 10);
    for _ in 0..48 {
        sim.advance_minutes(30).expect("advances");
        let stage = sim
            .people()
            .order
            .bands
            .iter()
            .find(|x| x.id == id)
            .map(|x| x.stage);
        if stage != Some(BandStage::Called) {
            break;
        }
    }
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved =
        persist::save(&mut sim, &saves, commons_persist::SaveKind::Manual, "band").expect("saves");
    let mut loaded = persist::load(&saved.path, content()).expect("loads");
    let same = |x: &Sim, y: &Sim| {
        let (x, y) = (persist::encode_sections(x), persist::encode_sections(y));
        assert_eq!(x.len(), y.len());
        for (p, q) in x.iter().zip(&y) {
            assert!(p.bytes == q.bytes, "section `{}` differs", p.tag);
        }
    };
    same(&sim, &loaded);
    sim.advance_minutes(DAY).expect("advances");
    loaded.advance_minutes(DAY).expect("advances");
    same(&sim, &loaded);
}

#[test]
fn who_stayed_home_loses_regard_those_about_see_the_band_and_all_there_know_of_the_raid() {
    // Step two (ADR-0023 §3, §8, §10): when the band sets off, each who went thinks less of one
    // asked who said no; anyone of another settlement awake within sight of it walking hears that
    // a band was seen; everyone in the encounter hears of the raid, which names it; and a save
    // keeps both claims.
    use civ_agents::war::BandStage;
    use civ_agents::word::ClaimKind;
    let mut sim = two_villages(MET, 30);
    set_on_taking(&mut sim);
    sim.advance_minutes(DAY).expect("advances");
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let id = a_band(&mut sim, a, b, 5, 10);
    let now = sim.now();
    let adult = sim.rules().people.bands.min_age;
    let tp = sim.rules().people.ties.clone();
    let word = civ_agents::ties::Domain::Word.index();
    let (members, shirker) = {
        let pop = sim.people_mut_for_tests();
        let band = pop.order.bands.iter().find(|x| x.id == id).expect("band");
        let members = band.members.clone();
        let mut others: Vec<PermanentId> = pop
            .people
            .iter()
            .filter(|(_, p)| p.age_years(now) >= adult && p.age_years(now) <= 50.0)
            .filter(|(_, p)| pop.household(p.household).and_then(|x| x.settlement) == Some(a))
            .map(|(_, p)| p.id)
            .filter(|p| !members.contains(p))
            .collect();
        others.sort_unstable();
        let shirker = others[0];
        pop.order
            .bands
            .iter_mut()
            .find(|x| x.id == id)
            .expect("band")
            .asked = vec![shirker];
        (members, shirker)
    };
    let bad_before: Vec<f64> = members
        .iter()
        .map(|&m| {
            sim.people()
                .ties
                .tie(m, shirker, now.day_index(), &tp)
                .map_or(tp.prior, |t| f64::from(t.bad[word]))
        })
        .collect();
    let mut out_seen = false;
    for _ in 0..(3 * 24 * 4) {
        sim.advance_minutes(15).expect("advances");
        let band = sim
            .people()
            .order
            .bands
            .iter()
            .find(|x| x.id == id)
            .expect("band");
        if band.stage == BandStage::Out && !out_seen {
            out_seen = true;
            let day = sim.now().day_index();
            assert!(!band.mustered.is_empty());
            for (k, m) in members.iter().enumerate() {
                if !band.mustered.contains(m) {
                    continue;
                }
                let bad = sim
                    .people()
                    .ties
                    .tie(*m, shirker, day, &tp)
                    .map(|t| f64::from(t.bad[word]))
                    .expect("they hold a view of the one who stayed home");
                assert!(
                    bad > bad_before[k] + 0.3,
                    "staying home weighs against them: {} then {bad}",
                    bad_before[k]
                );
            }
        }
        if band.stage.over() {
            break;
        }
    }
    assert!(out_seen, "the band set off");
    let pop = sim.people();
    let band = pop.order.bands.iter().find(|x| x.id == id).expect("band");
    assert_eq!(band.stage, BandStage::Home);
    // Seen walking, by people of the other settlement only.
    let seen = pop
        .word
        .claims
        .iter()
        .find(|c| c.kind == ClaimKind::BandSeen && c.event == Some(id))
        .expect("someone about saw the band");
    assert_eq!(seen.settlement, a, "a sighting is of the band's people");
    let seers: Vec<PermanentId> = pop
        .word
        .heard
        .iter()
        .filter(|h| h.claim == seen.id && h.from.is_none())
        .map(|h| h.holder)
        .collect();
    assert!(!seers.is_empty());
    for s in &seers {
        let home = pop
            .person(*s)
            .and_then(|p| pop.household(p.household))
            .and_then(|x| x.settlement);
        assert_ne!(home, Some(a), "its own people do not report it as seen");
    }
    // The raid names the encounter, and everyone in it who lived heard of it there.
    let clash = band.clash.expect("it met what it met");
    let raid = pop
        .word
        .claims
        .iter()
        .find(|c| c.kind == ClaimKind::Raid && c.event == Some(clash))
        .expect("the raid is told");
    assert_eq!(raid.settlement, b);
    assert_eq!(raid.subject, Some(band.target));
    let x = pop
        .order
        .clashes
        .iter()
        .find(|x| x.id == clash)
        .expect("encounter");
    for f in x.fighters.iter().filter(|f| !f.killed) {
        if pop.person(f.person).is_some() {
            assert!(
                pop.word
                    .heard_by(f.person)
                    .iter()
                    .any(|h| h.claim == raid.id),
                "{:?} was there",
                f.person
            );
        }
    }
    let words = civ_sim::frames::word::claim_words(&sim, raid);
    assert!(words.contains("came in a band to"), "{words}");
    let words = civ_sim::frames::word::claim_words(&sim, seen);
    assert!(words.contains("was seen walking"), "{words}");
    // A save keeps both.
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved =
        persist::save(&mut sim, &saves, commons_persist::SaveKind::Manual, "raid").expect("saves");
    let loaded = persist::load(&saved.path, content()).expect("loads");
    let before: Vec<_> = sim.people().word.claims.clone();
    assert_eq!(loaded.people().word.claims, before);
    let b2 = loaded
        .people()
        .order
        .bands
        .iter()
        .find(|x| x.id == id)
        .expect("band");
    assert_eq!(b2.asked, vec![shirker]);
}

/// Puts a law of `kind` in force in settlement `s`'s polity, known to all its adults, naming
/// `holder` and against `target`: its id.
fn a_raid_law(
    sim: &mut Sim,
    s: PermanentId,
    kind: civ_agents::polity::PolicyKind,
    holder: Option<PermanentId>,
    target: Option<PermanentId>,
) -> PermanentId {
    use civ_agents::polity::{IssueKind, Law, LawStatus, Outcome as Decided};
    let policies = &sim.rules().catalog.policies;
    let policy = policies
        .iter()
        .position(|d| d.kind == kind)
        .expect("the content has the policy");
    let sanction = policies[policy].bundles.last().copied().unwrap_or_default();
    let id = sim.allocate_id_for_tests();
    let (now, grown) = (sim.now(), sim.rules().people.family.independent_age);
    let pop = sim.people_mut_for_tests();
    let pi = pop
        .polities
        .iter()
        .position(|p| p.settlement == s)
        .expect("its polity");
    let mut adults: Vec<PermanentId> = pop
        .households
        .iter()
        .filter(|(_, h)| h.settlement == Some(s))
        .flat_map(|(_, h)| h.members.clone())
        .filter(|&m| pop.person(m).is_some_and(|p| p.age_years(now) >= grown))
        .collect();
    adults.sort_unstable();
    let mut law = Law {
        id,
        policy: policy as u16,
        kind,
        levy_share: 0.0,
        holder,
        relief_days: 0.0,
        sanction,
        hours: (0, 0),
        status: LawStatus::InForce,
        sponsor: adults[0],
        proposed: now,
        issue: IssueKind::Raided,
        meets_day: now.day_index(),
        decided: Some(now),
        outcome: Some(Decided::Passed),
        eligible: adults.len() as u32,
        stances: Vec::new(),
        known: Vec::new(),
        compliance: Default::default(),
        watch: Default::default(),
        body: None,
        ends: None,
        agreement: None,
        target,
        let_go: Default::default(),
    };
    for &a in &adults {
        law.learn(a, now.day_index());
    }
    pop.polities[pi].laws.push(law);
    id
}

#[test]
fn a_band_a_law_sends_asks_each_household_and_the_law_lapses_when_it_is_home() {
    // Step three (ADR-0023 §5): the midnight after a law to send a band is in force, it is
    // called, led by the one the law names, against a household of the settlement it names that
    // the leader's people have seen; each other household sends its most willing grown member or
    // keeps its share back; once the band is home the law has run its course.
    use civ_agents::polity::{LawStatus, PolicyKind};
    use civ_agents::war::BandStage;
    let mut sim = two_villages(MET, 30);
    sim.advance_minutes(DAY).expect("advances");
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let now = sim.now();
    let adult = sim.rules().people.bands.min_age;
    let leader = {
        let pop = sim.people();
        let mut grown: Vec<PermanentId> = pop
            .people
            .iter()
            .filter(|(_, p)| p.age_years(now) >= adult && p.age_years(now) <= 50.0)
            .filter(|(_, p)| pop.household(p.household).and_then(|x| x.settlement) == Some(a))
            .map(|(_, p)| p.id)
            .collect();
        grown.sort_unstable();
        grown[0]
    };
    {
        let day = now.day_index();
        let pop = sim.people_mut_for_tests();
        let hh = pop.person(leader).expect("lives").household;
        pop.known_places.learn(hh, b, day, PlaceHow::Seen, None);
    }
    let law = a_raid_law(&mut sim, a, PolicyKind::SendBand, Some(leader), Some(b));
    let to_midnight = DAY - sim.now().minutes().rem_euclid(DAY) + 1;
    sim.advance_minutes(to_midnight).expect("advances");
    let (id, households) = {
        let pop = sim.people();
        let band = pop
            .order
            .bands
            .iter()
            .find(|x| x.law == Some(law))
            .expect("the law called a band");
        assert_eq!(band.organizer, leader);
        assert_eq!(
            pop.household(band.target).and_then(|x| x.settlement),
            Some(b),
            "against the settlement the law names"
        );
        // One from each household at most, asked or gone.
        let mut seen: Vec<PermanentId> = band
            .members
            .iter()
            .chain(&band.asked)
            .filter_map(|&m| pop.person(m).map(|p| p.household))
            .collect();
        let n = seen.len();
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(
            seen.len(),
            n,
            "each household sends one or keeps its share back"
        );
        (band.id, households_of(&sim, a).len())
    };
    assert!(households >= 2);
    // A band a law sent that holds the field stays to hold the village (M6c slice BM) until its
    // people go home.
    for _ in 0..(14 * 24) {
        sim.advance_minutes(60).expect("advances");
        let over = sim
            .people()
            .order
            .bands
            .iter()
            .find(|x| x.id == id)
            .is_some_and(|x| x.stage.over());
        if over {
            break;
        }
    }
    sim.advance_minutes(DAY).expect("advances");
    let pop = sim.people();
    let band = pop.order.bands.iter().find(|x| x.id == id).expect("band");
    assert!(band.stage.over(), "{:?}", band.stage);
    assert_ne!(band.stage, BandStage::Called);
    let l = pop
        .polities
        .iter()
        .flat_map(|p| &p.laws)
        .find(|l| l.id == law)
        .expect("the law");
    assert_eq!(l.status, LawStatus::Lapsed, "the law has run its course");
    assert_eq!(
        pop.order
            .bands
            .iter()
            .filter(|x| x.law == Some(law))
            .count(),
        1,
        "it sends one band"
    );
}

#[test]
fn under_a_law_against_raiding_a_raid_comes_before_the_raiders_own_gathering() {
    // Step three (ADR-0023 §5): where a law against raiding is in force and known, one who heard
    // of a raid their own people made, and did not go, may bring it before their own gathering
    // for the household raided; the case is heard where the raiders live, against the one who
    // led it.
    use civ_agents::polity::PolicyKind;
    let mut sim = two_villages(MET, 30);
    set_on_taking(&mut sim);
    sim.advance_minutes(DAY).expect("advances");
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let law = a_raid_law(&mut sim, a, PolicyKind::AgainstRaiding, None, None);
    let id = a_band(&mut sim, a, b, 5, 10);
    let mut clash_day = None;
    for _ in 0..(3 * 24 * 4) {
        sim.advance_minutes(15).expect("advances");
        let band = sim
            .people()
            .order
            .bands
            .iter()
            .find(|x| x.id == id)
            .expect("band")
            .clone();
        if let (None, Some(c)) = (clash_day, band.clash) {
            // Everyone at home hears of it at once, so that someone who did not go knows.
            let day = sim.now().day_index();
            clash_day = Some(day);
            let pop = sim.people_mut_for_tests();
            let claim = pop
                .word
                .claims
                .iter()
                .find(|x| x.kind == civ_agents::word::ClaimKind::Raid && x.event == Some(c))
                .map(|x| x.id)
                .expect("the raid is told");
            let at_home: Vec<PermanentId> = pop
                .people
                .iter()
                .filter(|(_, p)| pop.household(p.household).and_then(|x| x.settlement) == Some(a))
                .map(|(_, p)| p.id)
                .collect();
            for p in at_home {
                pop.word.hear(p, claim, day, None, None);
            }
        }
        if clash_day.is_some_and(|d| sim.now().day_index() > d + 1) {
            break;
        }
    }
    let pop = sim.people();
    let band = pop.order.bands.iter().find(|x| x.id == id).expect("band");
    assert!(
        band.taken_kcal > 0.0,
        "the band took something to answer for"
    );
    let incident = band.incident.expect("the raid is an incident");
    let case = pop
        .order
        .cases
        .iter()
        .find(|c| c.incident == incident)
        .expect("someone brought the raid before their own gathering");
    assert_eq!(case.settlement, a, "heard where the raiders live");
    assert_eq!(case.law, law);
    assert_eq!(case.accused, band.organizer);
    assert_eq!(case.accuser, band.target);
    assert!(
        !band.mustered.contains(&case.by),
        "brought by one who did not go"
    );
}

/// An agreement in force between the polities of settlements `a` (side 0) and `b` with
/// `clauses`, decided at each by a law of the template for peace known to all its adults: the
/// agreement's id and side 0's law.
fn a_word(
    sim: &mut Sim,
    a: PermanentId,
    b: PermanentId,
    clauses: Vec<civ_agents::agreements::Clause>,
) -> (PermanentId, PermanentId) {
    use civ_agents::agreements::{Agreement, AgreementState};
    use civ_agents::polity::{IssueKind, PolicyKind};
    let peace = sim
        .rules()
        .catalog
        .policies
        .iter()
        .position(|d| d.kind == PolicyKind::Agreement && d.answers.contains(&IssueKind::Raided))
        .expect("a template for peace") as u16;
    let laws = [a, b].map(|s| a_raid_law(sim, s, PolicyKind::Agreement, None, None));
    let id = sim.allocate_id_for_tests();
    let day = sim.now().day_index();
    let pop = sim.people_mut_for_tests();
    let mut polities = [a, b].map(|s| {
        pop.polities
            .iter()
            .find(|p| p.settlement == s)
            .expect("its polity")
            .id
    });
    let mut negotiators = polities;
    for (s, law) in laws.iter().enumerate() {
        let p = pop
            .polities
            .iter_mut()
            .find(|p| p.id == polities[s])
            .expect("its polity");
        let l = p.law_mut(*law).expect("the law");
        l.policy = peace;
        l.agreement = Some(id);
        negotiators[s] = l.sponsor;
    }
    polities = [polities[0], polities[1]];
    pop.agreements.list.push(Agreement {
        id,
        polities,
        negotiators,
        clauses,
        term_days: 1825,
        made: day,
        laws: [Some(laws[0]), Some(laws[1])],
        passed: [Some(day); 2],
        heard: [Some(day); 2],
        state: AgreementState::InForce { since: day },
    });
    (id, laws[0])
}

#[test]
fn under_a_word_against_raiding_a_raid_comes_before_the_raiders_own_gathering() {
    // M6c slice BL, step two (ADR-0023 §8): where its polity gave its word, by an agreement in
    // force, that its people would not raid the other's, one who heard of a raid their own people
    // made on the other village, and did not go, may bring it before their own gathering under the
    // law that gave the word, as under a law against raiding; the word is kept in a save.
    use civ_agents::agreements::Clause;
    let mut sim = two_villages(MET, 30);
    set_on_taking(&mut sim);
    sim.advance_minutes(DAY).expect("advances");
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let (agreement, law) = a_word(&mut sim, a, b, vec![Clause::NoRaids { from: 0 }]);
    // Mustered at three in the morning, so that the household raided is at home to stand against
    // the band and know whose it was: by day it may be out, as in this world it now is at eleven,
    // and then nobody has seen a raider.
    let id = a_band(&mut sim, a, b, 5, 3);
    let mut clash_day = None;
    for _ in 0..(3 * 24 * 4) {
        sim.advance_minutes(15).expect("advances");
        let band = sim
            .people()
            .order
            .bands
            .iter()
            .find(|x| x.id == id)
            .expect("band")
            .clone();
        if let (None, Some(c)) = (clash_day, band.clash) {
            let day = sim.now().day_index();
            clash_day = Some(day);
            let pop = sim.people_mut_for_tests();
            let claim = pop
                .word
                .claims
                .iter()
                .find(|x| x.kind == civ_agents::word::ClaimKind::Raid && x.event == Some(c))
                .map(|x| x.id)
                .expect("the raid is told");
            let at_home: Vec<PermanentId> = pop
                .people
                .iter()
                .filter(|(_, p)| pop.household(p.household).and_then(|x| x.settlement) == Some(a))
                .map(|(_, p)| p.id)
                .collect();
            for p in at_home {
                pop.word.hear(p, claim, day, None, None);
            }
        }
        if clash_day.is_some_and(|d| sim.now().day_index() > d + 1) {
            break;
        }
    }
    let band = sim
        .people()
        .order
        .bands
        .iter()
        .find(|x| x.id == id)
        .expect("band")
        .clone();
    assert!(
        band.taken_kcal > 0.0,
        "the band took something to answer for"
    );
    let incident = band.incident.expect("the raid is an incident");
    let case = sim
        .people()
        .order
        .cases
        .iter()
        .find(|c| c.incident == incident)
        .expect("someone brought the raid before their own gathering")
        .clone();
    assert_eq!(case.settlement, a, "heard where the raiders live");
    assert_eq!(case.law, law, "under the law that gave the word");
    assert_eq!(case.accused, band.organizer);
    assert_eq!(case.accuser, band.target);
    // Those raided who named a raider hold that the raiders' polity does not keep its word.
    let polity_a = sim
        .people()
        .polities
        .iter()
        .find(|p| p.settlement == a)
        .expect("a polity")
        .id;
    let rp = sim.rules().people.relations.clone();
    let day = sim.now().day_index();
    let broken = sim
        .people()
        .people
        .iter()
        .filter_map(|(_, p)| sim.people().polity_views.of(p.id, polity_a, day, &rp))
        .filter(|v| v.no[Domain::KeepsWord.index()] > rp.prior as f32)
        .count();
    assert!(broken > 0, "someone raided holds the word broken");
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved =
        persist::save(&mut sim, &saves, commons_persist::SaveKind::Manual, "word").expect("saves");
    let loaded = persist::load(&saved.path, content()).expect("loads");
    assert_eq!(loaded.people().agreements, sim.people().agreements);
    let kept = loaded.people().agreements.get(agreement).expect("kept");
    assert_eq!(kept.clauses, vec![Clause::NoRaids { from: 0 }]);
}

#[test]
fn a_word_binds_only_the_side_that_gave_it() {
    // The word of side 1 alone does not bind side 0's people: a raid by village 0 on village 1
    // goes before no gathering where no law against raiding is in force.
    use civ_agents::agreements::Clause;
    let mut sim = two_villages(MET, 30);
    set_on_taking(&mut sim);
    sim.advance_minutes(DAY).expect("advances");
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    a_word(&mut sim, a, b, vec![Clause::NoRaids { from: 1 }]);
    let id = a_band(&mut sim, a, b, 5, 10);
    let mut clash_day = None;
    for _ in 0..(3 * 24 * 4) {
        sim.advance_minutes(15).expect("advances");
        let band = sim
            .people()
            .order
            .bands
            .iter()
            .find(|x| x.id == id)
            .expect("band")
            .clone();
        if let (None, Some(c)) = (clash_day, band.clash) {
            let day = sim.now().day_index();
            clash_day = Some(day);
            let pop = sim.people_mut_for_tests();
            let claim = pop
                .word
                .claims
                .iter()
                .find(|x| x.kind == civ_agents::word::ClaimKind::Raid && x.event == Some(c))
                .map(|x| x.id)
                .expect("the raid is told");
            let at_home: Vec<PermanentId> = pop
                .people
                .iter()
                .filter(|(_, p)| pop.household(p.household).and_then(|x| x.settlement) == Some(a))
                .map(|(_, p)| p.id)
                .collect();
            for p in at_home {
                pop.word.hear(p, claim, day, None, None);
            }
        }
        if clash_day.is_some_and(|d| sim.now().day_index() > d + 1) {
            break;
        }
    }
    let pop = sim.people();
    let band = pop.order.bands.iter().find(|x| x.id == id).expect("band");
    assert!(band.taken_kcal > 0.0, "the band took something");
    let incident = band.incident.expect("the raid is an incident");
    assert!(
        !pop.order.cases.iter().any(|c| c.incident == incident),
        "nobody brought it: their own polity gave no word"
    );
}

/// A taking from the first household of `a` by an adult of the first other household of `from`,
/// under a law against taking in force at `a` (its harshest bundle, which sends the one found
/// from the valley), and a case for it brought before `a`'s gathering by an adult of the
/// household taken from, every adult of `a` believing the taker took: the case's id, the taker
/// and their household.
fn a_case_against_taking(
    sim: &mut Sim,
    a: PermanentId,
    from: PermanentId,
) -> (u32, PermanentId, PermanentId) {
    use civ_agents::polity::PolicyKind;
    let law = a_raid_law(sim, a, PolicyKind::AgainstTaking, None, None);
    let held = households_of(sim, a)[0];
    let taker_hh = households_of(sim, from)
        .into_iter()
        .find(|&h| h != held && !adults_in(sim, h).is_empty())
        .expect("another household with an adult");
    let (case, taker) = a_case_against_taking_by(sim, a, law, taker_hh);
    (case, taker, taker_hh)
}

/// The adults of household `h` now, in id order.
fn adults_in(sim: &Sim, h: PermanentId) -> Vec<PermanentId> {
    let (now, grown) = (sim.now(), sim.rules().people.family.independent_age);
    let pop = sim.people();
    let mut out: Vec<PermanentId> = pop
        .household(h)
        .expect("household")
        .members
        .iter()
        .copied()
        .filter(|&m| pop.person(m).is_some_and(|p| p.age_years(now) >= grown))
        .collect();
    out.sort_unstable();
    out
}

/// As [`a_case_against_taking`], under law `law` of `a`, by the first adult of household
/// `taker_hh`, wherever it lives: the case's id and the taker.
fn a_case_against_taking_by(
    sim: &mut Sim,
    a: PermanentId,
    law: PermanentId,
    taker_hh: PermanentId,
) -> (u32, PermanentId) {
    use civ_agents::crime::{Case, CaseStage};
    let held = households_of(sim, a)[0];
    let day = sim.now().day_index();
    let now = sim.now();
    let taker = adults_in(sim, taker_hh)[0];
    let by = adults_in(sim, held)[0];
    let at_a = adults_at(sim, a);
    let from = sim
        .people()
        .household(taker_hh)
        .and_then(|x| x.settlement)
        .expect("the taker lives in a settlement");
    let pop = sim.people_mut_for_tests();
    let across = (from != a).then_some(from);
    let (incident, case) = {
        let order = &mut pop.order;
        let incident = order.incidents.last().map_or(1, |i| i.id + 1);
        order.incidents.push(Incident {
            id: incident,
            at: now,
            actor: taker,
            actor_household: taker_hh,
            target: held,
            place: (0.0, 0.0),
            outcome: Outcome::Taken,
            goods: Vec::new(),
            kcal: 5_000.0,
            seen_by: vec![by],
            noticed: true,
            food_days: f32::NAN,
            richer: f32::NAN,
            across,
        });
        order.amounts.push(KnownAmount {
            household: held,
            incident,
            kcal: 5_000.0,
            lost: true,
            day,
        });
        let case = order.cases.last().map_or(1, |c| c.id + 1);
        order.cases.push(Case {
            id: case,
            incident,
            settlement: a,
            law,
            accuser: held,
            by,
            accused: taker,
            accused_household: taker_hh,
            kcal: 5_000.0,
            leads: vec![by],
            opened: day,
            stage: CaseStage::Open,
            heard: None,
            eligible: 0,
            stances: Vec::new(),
            exiled: false,
            forum: None,
            challenge: None,
            tags: 0,
            departed: None,
            loan: None,
            building: None,
        });
        (incident, case)
    };
    sim.with_ctx_for_tests(|pop, ctx| {
        for &holder in &at_a {
            pop.come_to_believe_for_tests(
                ctx,
                Belief {
                    holder,
                    incident,
                    taker: Some(taker),
                    source: Source::Told,
                    from: Some(by),
                    origin: Some(by),
                    day,
                },
            );
        }
    });
    (case, taker)
}

/// Every adult living in settlement `s` now, in id order.
fn adults_at(sim: &Sim, s: PermanentId) -> Vec<PermanentId> {
    let (now, grown) = (sim.now(), sim.rules().people.family.independent_age);
    let pop = sim.people();
    let mut out: Vec<PermanentId> = pop
        .people
        .iter()
        .filter(|(_, p)| p.age_years(now) >= grown)
        .filter(|(_, p)| pop.household(p.household).and_then(|x| x.settlement) == Some(s))
        .map(|(_, p)| p.id)
        .collect();
    out.sort_unstable();
    out
}

/// Polity `s`'s gathering hears case `case` now, every adult living there coming: the case and
/// the chronicle's words of its hearing.
fn heard_at(sim: &mut Sim, s: PermanentId, case: u32) -> (civ_agents::crime::Case, String) {
    let pi = sim
        .people()
        .polities
        .iter()
        .position(|p| p.settlement == s)
        .expect("its polity");
    let heard = adults_at(sim, s);
    sim.with_ctx_for_tests(|pop, ctx| pop.hear_case_for_tests(ctx, pi, &heard, case));
    let c = sim
        .people()
        .order
        .cases
        .iter()
        .find(|c| c.id == case)
        .cloned()
        .expect("the case");
    let words = sim
        .people()
        .chronicle
        .iter()
        .rev()
        .find(|e| e.kind == civ_agents::ChronicleKind::CaseHeard && e.people.contains(&c.accused))
        .map(|e| e.name.clone())
        .expect("the hearing is told");
    (c, words)
}

#[test]
fn a_case_against_one_of_another_settlement_is_heard_and_binds_nobody_there() {
    // §8 36, sixteenth (ADR-0023 §2, M6c slice BI: "their gathering may hear a case against an
    // outsider, but its finding binds nobody there"). A household of `a` brings a case against
    // one of `b` who took from it: `a`'s gathering hears it and finds, and the taker's household
    // owes what the law imposes; but the gathering cannot send from the valley one who does not
    // live in it. Before the fix every such case lapsed "no longer lived there", though the
    // accused had never lived there.
    use civ_agents::crime::{CaseStage, CaseTags};
    let mut sim = two_villages(3, 30);
    sim.advance_minutes(DAY).expect("advances");
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let (case, taker, taker_hh) = a_case_against_taking(&mut sim, a, b);
    let (c, words) = heard_at(&mut sim, a, case);
    assert_ne!(
        c.stage,
        CaseStage::Lapsed,
        "a case against one who never lived there is heard: {words}"
    );
    assert!(
        c.tags & CaseTags::OUTSIDER != 0,
        "heard as an outsider's: {c:?}"
    );
    assert_eq!(c.stage, CaseStage::Found, "{words}; {c:?}");
    // The finding is owed by the taker's household, of the other settlement.
    let pop = sim.people();
    let owed: Vec<_> = pop
        .order
        .obligations
        .iter()
        .filter(|o| o.case == Some(case))
        .collect();
    assert!(!owed.is_empty(), "the law's bundle is owed: {words}");
    assert!(owed.iter().all(|o| o.debtor == taker_hh), "{owed:?}");
    // The bundle sends the one found from the valley, but not one who does not live in it.
    assert!(!c.exiled, "{c:?}");
    assert!(pop.person(taker).is_some(), "the outsider is not sent away");
    assert!(
        pop.records.get(&taker).is_some_and(|r| r.left.is_none()),
        "{:?}",
        pop.records.get(&taker)
    );
    assert_eq!(
        pop.household(taker_hh).and_then(|x| x.settlement),
        Some(b),
        "the taker still lives where they did"
    );
}

#[test]
fn a_case_against_one_who_has_since_left_the_settlement_lapses() {
    // The other side of §8 36, sixteenth: one who lived in `a` when the case was brought, and
    // whose household has since moved to `b`, is no longer there to be heard; the case lapses
    // "no longer lived there", as it did before.
    use civ_agents::crime::CaseStage;
    let mut sim = two_villages(3, 30);
    sim.advance_minutes(DAY).expect("advances");
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let (case, taker, taker_hh) = a_case_against_taking(&mut sim, a, a);
    sim.advance_minutes(60).expect("advances");
    sim.with_ctx_for_tests(|pop, ctx| pop.relocate_for_tests(ctx, taker_hh, b));
    let pop = sim.people();
    assert_eq!(
        pop.person(taker)
            .and_then(|p| pop.household(p.household))
            .and_then(|x| x.settlement),
        Some(b),
        "the taker's household lives in `b` now"
    );
    let (c, words) = heard_at(&mut sim, a, case);
    assert_eq!(c.stage, CaseStage::Lapsed, "{words}");
    assert!(words.contains("no longer lived there"), "{words}");
}

/// Three villages of `band`, founded apart and unknown to each other, with a fixed identity.
fn three_villages(seed: u64, band: u32) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Neighbours".to_owned(),
            seed,
            preset_id: PRESET.to_owned(),
            size_cells: 768,
            band_size: band,
            neighbours: vec![band, band],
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

#[test]
fn a_case_is_heard_by_where_the_accused_lived_from_the_day_it_was_brought() {
    // §8 36, sixteenth, by its residences: the accused is no longer there to be heard only if
    // they lived in the gathering's settlement when the case was brought, or came there since,
    // and live there no longer; anyone else is heard as one of another settlement. One who moved
    // out of `a` the day before the case was brought is heard as an outsider; one of `b` who came
    // to `a` after it was brought and went back is gone; one of `b` who moved to `c` since, and
    // never lived in `a`, is still heard as an outsider.
    use civ_agents::crime::{CaseStage, CaseTags};
    use civ_agents::polity::PolicyKind;
    let mut sim = three_villages(3, 30);
    sim.advance_minutes(DAY).expect("advances");
    let [a, b, c] = [0, 1, 2].map(|i| sim.land().settlements[i].id);
    let law = a_raid_law(&mut sim, a, PolicyKind::AgainstTaking, None, None);
    let held = households_of(&sim, a)[0];
    let with_adults = |sim: &Sim, s: PermanentId| -> Vec<PermanentId> {
        households_of(sim, s)
            .into_iter()
            .filter(|&h| h != held && !adults_in(sim, h).is_empty())
            .collect()
    };
    let household_of =
        |sim: &Sim, p: PermanentId| sim.people().person(p).map(|p| p.household).expect("lives");
    let move_to = |sim: &mut Sim, h: PermanentId, to: PermanentId| {
        sim.with_ctx_for_tests(|pop, ctx| pop.relocate_for_tests(ctx, h, to));
    };
    // Left `a` for `b` a day before the case was brought.
    let left = adults_in(&sim, with_adults(&sim, a)[0])[0];
    let from_a = household_of(&sim, left);
    move_to(&mut sim, from_a, b);
    sim.advance_minutes(DAY).expect("advances");
    let left_hh = household_of(&sim, left);
    let (before, _) = a_case_against_taking_by(&mut sim, a, law, left_hh);
    // Two households of `b`, cases against each brought today.
    let of_b: Vec<PermanentId> = with_adults(&sim, b)
        .into_iter()
        .filter(|&h| h != left_hh)
        .collect();
    let (came, came_taker) = a_case_against_taking_by(&mut sim, a, law, of_b[0]);
    let (away, away_taker) = a_case_against_taking_by(&mut sim, a, law, of_b[1]);
    sim.advance_minutes(60).expect("advances");
    let (came_hh, away_hh) = (
        household_of(&sim, came_taker),
        household_of(&sim, away_taker),
    );
    move_to(&mut sim, came_hh, a);
    move_to(&mut sim, away_hh, c);
    sim.advance_minutes(60).expect("advances");
    let came_hh = household_of(&sim, came_taker);
    move_to(&mut sim, came_hh, b);
    let lives_in = |sim: &Sim, p: PermanentId| {
        sim.people()
            .household(household_of(sim, p))
            .and_then(|x| x.settlement)
    };
    assert_eq!(lives_in(&sim, left), Some(b));
    assert_eq!(lives_in(&sim, came_taker), Some(b));
    assert_eq!(lives_in(&sim, away_taker), Some(c));
    let (heard, words) = heard_at(&mut sim, a, before);
    assert_eq!(heard.stage, CaseStage::Found, "left before: {words}");
    assert!(heard.tags & CaseTags::OUTSIDER != 0, "{heard:?}");
    let (heard, words) = heard_at(&mut sim, a, came);
    assert_eq!(heard.stage, CaseStage::Lapsed, "came and went: {words}");
    assert!(words.contains("no longer lived there"), "{words}");
    let (heard, words) = heard_at(&mut sim, a, away);
    assert_eq!(heard.stage, CaseStage::Found, "moved elsewhere: {words}");
    assert!(heard.tags & CaseTags::OUTSIDER != 0, "{heard:?}");
}

/// Band `id` stands at the household it goes to, everyone who said they would come there and the
/// household at home, and meets whoever stands against it now. Returns the encounter.
fn meets(sim: &mut Sim, id: u32) -> civ_agents::war::Clash {
    let pop = sim.people_mut_for_tests();
    let band = pop.order.bands.iter_mut().find(|x| x.id == id);
    let band = band.expect("band");
    band.stage = civ_agents::war::BandStage::Out;
    band.mustered = band.members.clone();
    band.arrived = band.members.clone();
    let (target, place) = (band.target, band.place);
    for (_, p) in pop.people.iter_mut() {
        if p.household == target {
            p.pos = place;
            p.trip = None;
        }
    }
    sim.with_ctx_for_tests(|pop, ctx| pop.clash_for_tests(ctx, id));
    // They were set down there and set down home again: nobody walked.
    let order = &mut sim.people_mut_for_tests().order;
    let band = order.bands.iter_mut().find(|x| x.id == id);
    let band = band.expect("band");
    band.home = band.members.clone();
    band.stage = civ_agents::war::BandStage::Home;
    order.clashes.last().expect("it met them").clone()
}

/// Saves `sim` and loads it again.
fn saved_and_loaded(sim: &mut Sim) -> Sim {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved =
        persist::save(sim, &saves, commons_persist::SaveKind::Manual, "raid").expect("saves");
    persist::load(&saved.path, content()).expect("loads")
}

#[test]
fn who_a_raid_hurt_is_kept_from_work_as_its_blows_say_after_a_load_too() {
    // Who is kept from work is read from an index of the blows (B22a-1): it must say of everyone
    // what the blows themselves do, those a band and its foes struck too, in the world that lived
    // them and in one loaded from its save, which holds no index.
    let mut sim = two_villages(MET, 30);
    {
        let rules = sim.rules_mut_for_tests().expect("rules of its own");
        let bands = &mut rules.people.bands;
        // Blows enough to read: nobody holding anything misses half the time, and none kills.
        bands.fight.land_hands = 0.5;
        bands.fight.kill_share = 0.0;
        (bands.will_band, bands.will_home) = (8.0, 8.0);
    }
    sim.advance_minutes(DAY + 2 * 60).expect("advances");
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    // Hurt twice over: two raids, the second while those of the first are still kept from work.
    let first = a_band(&mut sim, a, b, 5, 10);
    let mut struck = meets(&mut sim, first).blows;
    sim.advance_minutes(DAY).expect("advances");
    let second = a_band(&mut sim, b, a, 5, 10);
    struck.extend(meets(&mut sim, second).blows);
    assert!(struck.len() > 2, "blows to read: {struck:?}");
    let says = |sim: &Sim| {
        let pop = sim.people();
        let mut hurt = 0;
        for (_, p) in pop.people.iter() {
            let blows = pop.order.clashes.iter().flat_map(|c| {
                let day = c.at.div_euclid(DAY);
                c.blows.iter().map(move |s| (day, &s.harm))
            });
            let watch = pop.order.encounters.iter();
            let until = watch
                .flat_map(|e| e.harms.iter().map(move |h| (e.day, h)))
                .chain(blows)
                .filter(|(_, h)| h.to == p.id && !h.killed)
                .map(|(day, h)| day + i64::from(h.days))
                .max();
            assert_eq!(pop.order.hurt_until(p.id), until, "{:?}", p.id);
            hurt += usize::from(until.is_some());
        }
        hurt
    };
    let hurt = says(&sim);
    assert!(hurt > 1, "{hurt} hurt");
    let mut loaded = saved_and_loaded(&mut sim);
    assert_eq!(says(&loaded), hurt);
    for world in [&mut sim, &mut loaded] {
        world.advance_minutes(2 * DAY).expect("advances");
        says(world);
    }
}

/// Fifty fights in a doorway between the same seven people, who take up arms from what their
/// households hold: a spear and half of another, an axe and nothing, against half a stone axe,
/// half an iron one, and nothing twice. Each strikes by `arms` of what they took up. Returns the
/// blows, and a digest of all of them and of how each fight ended.
fn fixed_fights(
    arms: impl Fn(civ_agents::war::Kit) -> civ_agents::war::Arms,
) -> (Vec<Vec<civ_agents::war::Struck>>, u64) {
    use civ_agents::war::{Fighter, Holding, Kit, Side, armed, fight_with};
    let rules = content();
    let goods = &rules.catalog.goods;
    let good = |id: &str| goods.iter().position(|g| g.id == id);
    let (spear, axe) = (good("core:good/spear"), good("core:good/axe"));
    let of = |held: &[(Option<usize>, f64)]| {
        let mut stores = vec![0.0; goods.len()];
        for &(g, n) in held {
            stores[g.expect("a good")] = n;
        }
        stores
    };
    let raiders = armed(goods, &of(&[(spear, 1.5), (axe, 1.0)]), 4);
    assert_eq!(raiders, [spear, spear, axe, None]);
    let iron = good("core:good/iron_axe");
    let home = armed(goods, &of(&[(axe, 0.5), (iron, 0.5)]), 3);
    assert_eq!(home, [axe, None, None], "two halves are one axe");
    let held: Vec<Option<usize>> = raiders.iter().chain(&home).copied().collect();
    let arms: Vec<_> = held
        .iter()
        .map(|&g| {
            arms(Kit {
                holds: g.map(|g| g as u16),
                wears: None,
            })
        })
        .collect();
    let id = |n: usize| PermanentId::from_raw(n as u64).expect("not zero");
    let mut told = 0xcbf2_9ce4_8422_2325_u64;
    let mut mix = |x: u64| told = (told ^ x).wrapping_mul(0x0100_0000_01b3);
    let mut all = Vec::new();
    for seed in 0..50 {
        let mut fighters: Vec<Fighter> = held
            .iter()
            .enumerate()
            .map(|(i, &g)| Fighter {
                person: id(i + 1),
                side: if i < 4 { Side::Band } else { Side::Defence },
                holds: Holding::of(goods, g),
                will: 3.0,
                regard_leader: 0.5,
                gave_way: None,
                hurt_days: 0,
                killed: false,
            })
            .collect();
        let fight = &rules.people.params.bands.fight;
        let leads = [Some(id(1)), Some(id(5))];
        let (blows, minutes, ended) = fight_with(&mut fighters, &arms, 3, leads, 600, seed, fight);
        for b in &blows {
            mix(u64::from(b.minute));
            mix(b.harm.by.get());
            mix(b.harm.to.get());
            mix(u64::from(b.harm.days));
            mix(u64::from(b.harm.killed));
        }
        mix(u64::from(minutes));
        mix(u64::from(ended.code()));
        all.push(blows);
    }
    (all, told)
}

#[test]
fn a_fixed_fight_gives_the_blows_it_gave_when_the_numbers_were_not_the_goods() {
    // The digest was reckoned outside the kernel by the rules and numbers of 1231c, which knew a
    // spear, an axe and bare hands by name and read their chances from the people profile (B22a-2).
    let rules = content();
    let fight = &rules.people.params.bands.fight;
    let (blows, told) =
        fixed_fights(|kit| civ_agents::war::Arms::of(&rules.catalog.goods, kit, fight));
    let struck: usize = blows.iter().map(Vec::len).sum();
    assert_eq!((struck, told), (279, 0xe82c_8f9d_0c36_2c79));
}

#[test]
fn the_best_arms_go_out_first_and_of_two_alike_the_first_by_good() {
    use civ_agents::params::GoodArms;
    use civ_agents::war::{Holding, armed};
    let mut goods = content().catalog.goods.clone();
    let good = |id: &str| content().catalog.goods.iter().position(|g| g.id == id);
    let [spear, axe, copper, iron, sickle] = [
        "core:good/spear",
        "core:good/axe",
        "core:good/copper_axe",
        "core:good/iron_axe",
        "core:good/sickle",
    ]
    .map(|id| good(id).expect("a good"));
    let mut stores = vec![0.0; goods.len()];
    for g in [spear, axe, copper, iron, sickle] {
        stores[g] = 1.0;
    }
    let took = |goods: &[civ_agents::params::GoodDef], n| armed(goods, &stores, n);
    // A sickle is no arm; metal axes serve as axes, after the stone one.
    let some = |v: &[usize]| v.iter().map(|&g| Some(g)).collect::<Vec<_>>();
    let mut out = some(&[spear, axe, copper, iron]);
    out.push(None);
    assert_eq!(took(&goods, 5), out);
    assert_eq!(took(&goods, 2), some(&[spear, axe]), "one each");
    // Better arms go before a spear whatever they are called, and as good an arm as the axe by
    // which of the two is the first good.
    let lands = |lands| GoodArms {
        lands,
        protects: 0.0,
    };
    goods[iron].arms = Some(lands(0.1));
    goods[sickle].arms = Some(lands(0.06));
    assert_eq!(took(&goods, 5), some(&[iron, spear, axe, copper, sickle]));
    assert_eq!(Holding::of(&goods, Some(iron)), Holding::Other);
    assert_eq!(Holding::of(&goods, Some(copper)), Holding::Axe);
}

#[test]
fn what_is_worn_turns_blows_aside_with_what_is_held_and_never_all_of_them() {
    use civ_agents::params::GoodArms;
    use civ_agents::war::{Arms, Kit, MOST_TURNED, kits};
    let rules = content();
    let fight = &rules.people.params.bands.fight;
    let mut goods = rules.catalog.goods.clone();
    let good = |id: &str| rules.catalog.goods.iter().position(|g| g.id == id);
    let [spear, hoe, sickle] = ["core:good/spear", "core:good/hoe", "core:good/sickle"]
        .map(|id| good(id).expect("a good"));
    let mut stores = vec![0.0; goods.len()];
    (stores[spear], stores[hoe], stores[sickle]) = (2.0, 1.0, 1.0);
    // The core's goods turn nothing aside, and nobody wears any.
    for kit in kits(&goods, &stores, 3) {
        assert_eq!(kit.wears, None);
        assert_eq!(Arms::of(&goods, kit, fight).protects, 0.0);
    }
    // Two goods that are worn stand in for a shield and a coat: the better goes out first, one
    // each, beside what is held.
    let worn = |protects| GoodArms {
        lands: 0.0,
        protects,
    };
    goods[hoe].arms = Some(worn(0.3));
    goods[sickle].arms = Some(worn(0.5));
    let kit = |holds: Option<usize>, wears: Option<usize>| Kit {
        holds: holds.map(|g| g as u16),
        wears: wears.map(|g| g as u16),
    };
    let took = kits(&goods, &stores, 3);
    assert_eq!(
        took,
        [
            kit(Some(spear), Some(sickle)),
            kit(Some(spear), Some(hoe)),
            kit(None, None)
        ]
    );
    for (&k, (lands, protects)) in took.iter().zip([(0.08, 0.5), (0.08, 0.3), (0.03, 0.0)]) {
        let arms = Arms::of(&goods, k, fight);
        assert_eq!(arms.lands, lands);
        assert!((arms.protects - protects).abs() < 1e-12, "{arms:?}");
    }
    // What is held may turn blows aside too; each takes its share of what the other lets by, and
    // some always land.
    for (held, turned) in [(0.2, 0.6), (0.9, MOST_TURNED)] {
        goods[spear].arms = Some(GoodArms {
            lands: 0.08,
            protects: held,
        });
        let arms = Arms::of(&goods, took[0], fight);
        assert!((arms.protects - turned).abs() < 1e-12, "{held}: {arms:?}");
    }
}

#[test]
fn what_each_held_is_told_by_name_and_kept_through_a_save() {
    use civ_agents::war::{Holding, Kit, Side};
    let mut sim = two_villages(MET, 30);
    sim.advance_minutes(DAY + 2 * 60).expect("advances");
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    let id = a_band(&mut sim, a, b, 5, 10);
    let goods = sim.rules().catalog.goods.clone();
    let good = |id: &str| goods.iter().position(|g| g.id == id).expect("a good");
    let [spear, axe, copper, iron] = [
        "core:good/spear",
        "core:good/axe",
        "core:good/copper_axe",
        "core:good/iron_axe",
    ]
    .map(good);
    // Every household of the band has a spear, and the one it goes to an iron axe.
    let pop = sim.people_mut_for_tests();
    let band = pop.order.bands.iter().find(|x| x.id == id).expect("band");
    let target = band.target;
    for (_, h) in pop.households.iter_mut() {
        for g in [spear, axe, copper, iron] {
            h.stores[g] = 0.0;
        }
        if h.id == target {
            h.stores[iron] = 0.5;
        } else if h.settlement == Some(a) {
            h.stores[spear] = 1.0;
        }
    }
    let clash = meets(&mut sim, id);
    assert_eq!(clash.kits.len(), clash.fighters.len());
    let mut spears = 0;
    for (f, k) in clash.fighters.iter().zip(&clash.kits) {
        let holds = k.holds.map(usize::from);
        assert_eq!(k.wears, None);
        assert_eq!(f.holds, Holding::of(&goods, holds));
        spears += usize::from(holds == Some(spear));
        assert!(holds != Some(iron) || (f.side, f.holds) == (Side::Defence, Holding::Axe));
    }
    assert!(spears > 0);
    let irons = clash.kits.iter().filter(|k| k.holds == Some(iron as u16));
    assert_eq!(irons.count(), 1, "one axe arms one: {:?}", clash.kits);
    // The chronicle tells it by the goods' names.
    let mut chronicle = sim.people().chronicle.iter().rev();
    let raid = chronicle.find(|e| e.kind == civ_agents::history::ChronicleKind::Raid);
    let told = raid.expect("the raid is told").name.clone();
    let spears = match spears {
        1 => "1 with a spear".to_owned(),
        n => format!("{n} with spears"),
    };
    assert!(told.contains(&format!(", {spears}, to ")), "{told}");
    assert!(
        told.contains(", 1 with an iron axe, stood against them"),
        "{told}"
    );
    let kit = |holds: usize| Kit {
        holds: Some(holds as u16),
        wears: None,
    };
    assert_eq!(
        civ_agents::war::kit_words(&goods, &[kit(axe), Kit::default(), kit(spear), kit(axe)]),
        "1 with a spear and 2 with axes"
    );
    // Kept through a save; a list that is not of the fighters is refused.
    let loaded = saved_and_loaded(&mut sim);
    assert_eq!(loaded.people().order.clashes, sim.people().order.clashes);
    let info = saved_info(&mut sim);
    let (_dir, path) = published(&sim, &info);
    persist::load(&path, content()).expect("loads");
    let order = &mut sim.people_mut_for_tests().order;
    order.clashes.last_mut().expect("a clash").kits.pop();
    let (_dir, path) = published(&sim, &info);
    let Err(err) = persist::load(&path, content()) else {
        panic!("a list that is not of the fighters loaded")
    };
    assert!(format!("{err}").contains("held goods"), "{err}");
}

/// What a save of `sim` says of itself.
fn saved_info(sim: &mut Sim) -> commons_persist::SnapshotInfo {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved = persist::save(sim, &saves, commons_persist::SaveKind::Manual, "raid");
    commons_persist::SnapshotReader::open_file(
        &saved.expect("saves").path,
        commons_persist::Limits::default(),
    )
    .expect("opens")
    .info()
    .clone()
}

/// `sim` as it stands in a save that says `info` of itself.
fn published(
    sim: &Sim,
    info: &commons_persist::SnapshotInfo,
) -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let path = commons_persist::publish_file(
        dir.path(),
        "g0000000001-manual.tcesave",
        info,
        &persist::encode_sections(sim),
        commons_persist::DEFAULT_ZSTD_LEVEL,
    )
    .expect("publishes")
    .path;
    (dir, path)
}

#[test]
fn a_save_of_before_what_each_held_was_kept_loads_mid_raid_and_ends_as_it_would_have() {
    use civ_agents::war::BandStage;
    let mut sim = two_villages(MET, 30);
    set_on_taking(&mut sim);
    sim.advance_minutes(DAY + 2 * 60).expect("advances");
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    // One raid is over and its encounter kept; the band of the next is on its way.
    let first = a_band(&mut sim, b, a, 5, 10);
    meets(&mut sim, first);
    let second = a_band(&mut sim, a, b, 5, 10);
    let stage = |sim: &Sim| {
        let band = sim.people().order.bands.iter().find(|x| x.id == second);
        band.expect("band").stage
    };
    for _ in 0..96 {
        if stage(&sim) != BandStage::Called {
            break;
        }
        sim.advance_minutes(30).expect("advances");
    }
    assert_eq!(stage(&sim), BandStage::Out, "it set off");
    // As a save from before 248 holds it: nothing of what each held but their codes.
    for c in &mut sim.people_mut_for_tests().order.clashes {
        c.kits.clear();
    }
    let mut info = saved_info(&mut sim);
    info.schema_version = persist::SCHEMA_V243;
    let (_dir, path) = published(&sim, &info);
    let mut loaded = persist::load(&path, content()).expect("loads");
    // The scene's own rules, which a save does not hold.
    set_on_taking(&mut loaded);
    let clashes = |sim: &Sim| sim.people().order.clashes.clone();
    assert_eq!(clashes(&loaded), clashes(&sim));
    assert!(clashes(&loaded)[0].kits.is_empty());
    for world in [&mut sim, &mut loaded] {
        world.advance_minutes(DAY).expect("advances");
        assert!(stage(world).over(), "{:?}", stage(world));
    }
    let met = clashes(&sim);
    assert_eq!(met.len(), 2, "it met them");
    assert_eq!(met[1].kits.len(), met[1].fighters.len());
    assert_eq!(clashes(&loaded), met);
    let sections = persist::encode_sections;
    for (x, y) in sections(&sim).iter().zip(&sections(&loaded)) {
        assert!(x.bytes == y.bytes, "section `{}` differs", x.tag);
    }
    // Saved again, the old encounter still says no more than it did.
    let again = saved_and_loaded(&mut loaded);
    assert_eq!(clashes(&again), met);
}

#[test]
fn a_household_with_one_metal_axe_fields_one_axe_and_it_lands_no_more_blows() {
    use civ_agents::war::{Arms, Holding, kits};
    let rules = content();
    let (goods, fight) = (&rules.catalog.goods, &rules.people.params.bands.fight);
    let good = |id: &str| goods.iter().position(|g| g.id == id).expect("a good");
    let one = |id: &str| {
        let mut stores = vec![0.0; goods.len()];
        stores[good(id)] = 1.0;
        kits(goods, &stores, 3)
    };
    let arms = |id: &str| -> Vec<Arms> {
        let took = one(id);
        took.iter().map(|&k| Arms::of(goods, k, fight)).collect()
    };
    let stone = arms("core:good/axe");
    assert_eq!(
        stone.iter().map(|a| a.lands).collect::<Vec<_>>(),
        [0.06, 0.03, 0.03]
    );
    for id in ["core:good/copper_axe", "core:good/iron_axe"] {
        let took = one(id);
        let held: Vec<Option<usize>> = took.iter().map(|k| k.holds.map(usize::from)).collect();
        assert_eq!(
            held,
            [Some(good(id)), None, None],
            "{id}: one axe, one each"
        );
        assert_eq!(Holding::of(goods, held[0]), Holding::Axe, "{id}");
        assert_eq!(arms(id), stone, "{id}: an axe, and no better");
    }
}

#[test]
fn a_raid_is_fought_by_the_goods_arms_and_what_was_worn_is_told_and_kept() {
    // No good of the core turns blows aside yet, so a hoe stands in for a shield, and a spear that
    // never misses beside hands that never land shows whose arms each blow was struck by.
    use civ_agents::params::GoodArms;
    use civ_agents::war::{Clash, Side};
    let good = |id: &str| {
        let goods = &content().catalog.goods;
        goods.iter().position(|g| g.id == id).expect("a good")
    };
    let (spear, hoe) = (good("core:good/spear"), good("core:good/hoe"));
    let raid = |protects: f64| -> (Sim, Clash) {
        let mut sim = two_villages(MET, 30);
        sim.advance_minutes(DAY + 2 * 60).expect("advances");
        let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
        let id = a_band(&mut sim, a, b, 5, 10);
        let rules = sim.rules_mut_for_tests().expect("rules of its own");
        let bands = &mut rules.people.bands;
        (bands.fight.land_hands, bands.fight.kill_share) = (0.0, 0.0);
        (bands.will_band, bands.will_home) = (8.0, 8.0);
        rules.catalog.goods[spear].arms = Some(GoodArms {
            lands: 1.0,
            protects: 0.0,
        });
        rules.catalog.goods[hoe].arms = Some(GoodArms {
            lands: 0.0,
            protects,
        });
        let pop = sim.people_mut_for_tests();
        for (_, h) in pop.households.iter_mut() {
            let of_the_band = h.settlement == Some(a);
            for g in 0..h.stores.len() {
                if content().catalog.goods[g].tool.is_some() {
                    h.stores[g] = 0.0;
                }
            }
            h.stores[if of_the_band { spear } else { hoe }] = 9.0;
        }
        let clash = meets(&mut sim, id);
        (sim, clash)
    };
    // The blows of the first minute: later ones hang on who gave way at them.
    let first = |c: &Clash| -> Vec<(PermanentId, PermanentId)> {
        let at = c.blows.iter().map(|b| b.minute).min();
        let of = c.blows.iter().filter(|b| Some(b.minute) == at);
        of.map(|b| (b.harm.by, b.harm.to)).collect()
    };
    let (_, bare) = raid(0.0);
    assert!(bare.kits.iter().all(|k| k.wears.is_none()));
    let struck = first(&bare);
    assert!(struck.len() > 1, "{struck:?}");
    let (mut sim, guarded) = raid(0.9);
    for c in [&bare, &guarded] {
        for (f, k) in c.fighters.iter().zip(&c.kits) {
            let band = f.side == Side::Band;
            assert_eq!(k.holds, band.then_some(spear as u16));
            assert!(c.blows.iter().all(|b| band || b.harm.by != f.person));
        }
    }
    for (f, k) in guarded.fighters.iter().zip(&guarded.kits) {
        let defends = f.side == Side::Defence;
        assert_eq!(k.wears, defends.then_some(hoe as u16));
    }
    let open = bare.blows.iter().map(|b| b.minute).min();
    let still = guarded.blows.iter().filter(|b| Some(b.minute) == open);
    let still: Vec<_> = still.map(|b| (b.harm.by, b.harm.to)).collect();
    assert!(still.len() < struck.len(), "{still:?} of {struck:?}");
    assert!(still.iter().all(|b| struck.contains(b)), "{still:?}");
    let mut chronicle = sim.people().chronicle.iter().rev();
    let told = chronicle.find(|e| e.kind == civ_agents::history::ChronicleKind::Raid);
    let told = told.expect("the raid is told").name.clone();
    let worn = guarded.kits.iter().filter(|k| k.wears.is_some()).count();
    let hoes = match worn {
        1 => ", 1 with a hoe, stood against them".to_owned(),
        n => format!(", {n} with hoes, stood against them"),
    };
    assert!(told.contains(&hoes), "{told}");
    let loaded = saved_and_loaded(&mut sim);
    assert_eq!(loaded.people().order.clashes, [guarded]);
}

/// TEMPORARY, never committed: raids between two villages, told as digests.
#[test]
fn zz_lived_digest() {
    use civ_agents::war::holdings;
    let hash = |b: &[u8]| {
        b.iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, &x| (h ^ u64::from(x)).wrapping_mul(0x0100_0000_01b3))
    };
    let mut sim = two_villages(MET, 30);
    set_on_taking(&mut sim);
    sim.rules_mut_for_tests().expect("own").people.bands.fight.will_seen = 0.2;
    let goods = sim.rules().catalog.goods.clone();
    let good = |id: &str| goods.iter().position(|g| g.id == id).expect("good");
    let ids = ["core:good/spear", "core:good/axe", "core:good/copper_axe", "core:good/iron_axe"].map(good);
    // What is handed out of ten thousand stores.
    let (mut seed, mut all) = (7_u64, Vec::new());
    let mut draw = || { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; seed };
    for _ in 0..10_000 {
        let mut stores = vec![0.0; goods.len()];
        for g in ids { let x = draw(); stores[g] = if x % 3 == 0 { 0.0 } else { (x >> 8 & 0xffff) as f64 / 26000.0 }; }
        let n = (draw() % 7) as usize;
        all.extend(holdings(&goods, &stores, n).iter().map(|h| h.code()));
        all.push(99);
    }
    println!("ZZ handed {:016x} {}", hash(&all), all.len());
    sim.advance_minutes(DAY + 2 * 60).expect("advances");
    let (a, b) = (sim.land().settlements[0].id, sim.land().settlements[1].id);
    for round in 0..6 {
        let pop = sim.people_mut_for_tests();
        for (i, (_, h)) in pop.households.iter_mut().enumerate() {
            for (j, g) in ids.iter().enumerate() {
                h.stores[*g] = [0.0, 0.5, 1.0, 0.3, 1.4][(i * 3 + j * 2 + round) % 5];
            }
        }
        let (from, to) = if round % 2 == 0 { (a, b) } else { (b, a) };
        let id = a_band(&mut sim, from, to, 6, 10);
        for _ in 0..(2 * 48) {
            sim.advance_minutes(30).expect("advances");
            if zz_stage(&sim, id).over() { break; }
            if round == 5 && zz_stage(&sim, id) == civ_agents::war::BandStage::Out { break; }
        }
    }
    let id = sim.people().order.bands.last().expect("band").id;
    println!("ZZ last band {id} {:?}", zz_stage(&sim, id));
    let dir = std::path::PathBuf::from(std::env::var("ZZ_DIR").expect("ZZ_DIR"));
    let saves = commons_persist::SaveDir::create(&dir, civ_schema::SAVE_EXTENSION).expect("dir");
    let saved = persist::save(&mut sim, &saves, commons_persist::SaveKind::Manual, "old").expect("saves");
    println!("ZZ saved {:?}", saved.path);
    zz_on(sim, id);
}

fn zz_stage(sim: &Sim, id: u32) -> civ_agents::war::BandStage {
    sim.people().order.bands.iter().find(|x| x.id == id).expect("band").stage
}

/// TEMPORARY: a save the base made in mid-raid, gone on with.
#[test]
fn zz_loads_old() {
    let mut sim = persist::load(Path::new(&std::env::var("ZZ_LOAD").expect("ZZ_LOAD")), content()).expect("loads");
    set_on_taking(&mut sim);
    sim.rules_mut_for_tests().expect("own").people.bands.fight.will_seen = 0.2;
    let id = sim.people().order.bands.last().expect("band").id;
    println!("ZZ last band {id} {:?}", zz_stage(&sim, id));
    zz_on(sim, id);
}

fn zz_on(mut sim: Sim, id: u32) {
    let hash = |b: &[u8]| {
        b.iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, &x| (h ^ u64::from(x)).wrapping_mul(0x0100_0000_01b3))
    };
    for _ in 0..(2 * 48) {
        sim.advance_minutes(30).expect("advances");
        if zz_stage(&sim, id).over() { break; }
    }
    for c in &sim.people().order.clashes {
        println!("ZZ clash {} at {} minutes {} {:?} blows {}", c.id, c.at, c.minutes, c.ended, c.blows.len());
        println!("ZZ  fighters {:016x} blows {:016x}", hash(format!("{:?}", c.fighters).as_bytes()), hash(format!("{:?}", c.blows).as_bytes()));
        println!("ZZ  holds {:?}", c.fighters.iter().map(|f| f.holds.code()).collect::<Vec<_>>());
    }
    sim.advance_minutes(10 * DAY).expect("advances");
    for s in persist::encode_sections(&sim) {
        println!("ZZ section {} {:016x} {}", s.tag, hash(&s.bytes), s.bytes.len());
    }
}
