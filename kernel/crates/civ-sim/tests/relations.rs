//! Relations between polities (ADR-0020; plan §7, M5c): the places people work and the outsiders
//! they see there, the issue that makes for their polity, and a claim on wild ground by law.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::polity::{IssueKind, Law, LawStatus, PolicyKind};
use civ_agents::uses::{HeardClaim, Place, Worked};
use civ_agents::views::{Domain, ViewAct};
use civ_agents::word::{Blamed, Wrong};
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_sim::relations::{self, Standing};
use civ_sim::{NewWorld, Sim, persist};

const PRESET: &str = "core:worldgen/river_valley";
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

/// Two settlements of world `seed`, with a fixed identity so it lives the same life every run.
fn two_villages(seed: u64) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Neighbours".to_owned(),
            seed,
            preset_id: PRESET.to_owned(),
            size_cells: 768,
            band_size: 30,
            neighbours: vec![30],
            neighbours_known: true,
            regime_id: String::new(),
        },
        content(),
        [7; 16],
    )
    .expect("generates")
}

/// The households living in settlement `s`, in id order.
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

/// Saves `sim`, loads it, and checks every section of the loaded world is the same, and that the
/// two go on alike for `minutes`.
fn saves_and_goes_on_alike(sim: &mut Sim, minutes: i64) {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved =
        persist::save(sim, &saves, commons_persist::SaveKind::Manual, "uses").expect("saves");
    let mut loaded = persist::load(&saved.path, content()).expect("loads");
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
}

/// A fishing place both villages of world 5 worked for sixty days, and the first claim a
/// gathering decided after it: the world, the claiming polity's id, the law and the place.
fn a_claim_decided() -> (Sim, PermanentId, Law, Place) {
    let mut sim = two_villages(5);
    sim.advance_minutes(DAY).expect("lives");
    let settlements: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
    assert_eq!(settlements.len(), 2);
    let (home, away) = (settlements[0], settlements[1]);
    let (ours, theirs) = (households_of(&sim, home), households_of(&sim, away));
    assert!(!ours.is_empty() && !theirs.is_empty());
    // For the past sixty days people of both villages fished one stretch of water; the work is
    // logged as though done, and folded in at the next midnight.
    let place = Place::Patch(4_242);
    let today = sim.now().day_index();
    let pop = sim.people_mut_for_tests();
    for day in today - 60..today {
        for (&h, s) in ours
            .iter()
            .map(|h| (h, home))
            .chain(theirs.iter().map(|h| (h, away)))
        {
            // The shared fishery supplies a day's food for each household, not just
            // one member; the claim's stake follows the people relying on that place.
            let kcal = 2_500.0 * pop.household(h).expect("household").members.len() as f32;
            pop.uses.worked(Worked {
                place,
                day,
                household: h,
                settlement: s,
                kcal,
                person: None,
            });
        }
    }
    // Within a few weeks one village's gathering has decided a claim, its issue the outsiders.
    for _ in 0..40 {
        sim.advance_minutes(DAY).expect("lives");
        let decided = sim.people().polities.iter().find_map(|p| {
            p.laws
                .iter()
                .find(|l| l.kind == PolicyKind::ClaimPlace && l.outcome.is_some())
                .map(|l| (p.id, l.clone()))
        });
        if let Some((polity, law)) = decided {
            return (sim, polity, law, place);
        }
    }
    panic!("no gathering decided a claim");
}

#[test]
fn outsiders_seen_at_a_place_make_an_issue_and_a_gathering_decides_a_claim_on_it() {
    let (mut sim, polity_id, law, place) = a_claim_decided();
    assert_eq!(law.issue, IssueKind::Outsiders);
    let pop = sim.people();
    let polity = pop
        .polities
        .iter()
        .find(|p| p.id == polity_id)
        .expect("its polity");
    // The law names the place, whatever its gathering decided.
    assert!(
        polity
            .claimed
            .iter()
            .any(|&(l, p)| l == law.id && p == place),
        "{:?}",
        polity.claimed
    );
    // Its people saw outsiders there and fished it themselves.
    let mine = households_of(&sim, polity.settlement);
    assert!(mine.iter().any(|&h| {
        pop.uses.households.get(&h).is_some_and(|list| {
            list.iter()
                .any(|u| u.place == place && !u.outsiders.is_empty())
        })
    }));
    if law.status == LawStatus::InForce {
        assert_eq!(polity.claims_now(), vec![place]);
        assert_eq!(polity.claim_on(place), Some(law.id));
    } else {
        assert!(polity.claims_now().is_empty());
    }
    // The chronicle tells the proposal with the places it names, as its decision does.
    let proposed = pop
        .chronicle
        .iter()
        .find(|e| e.kind == civ_agents::ChronicleKind::LawProposed && e.name.contains("claim"))
        .expect("the claim was proposed");
    assert!(
        proposed.name.contains("a claim on a place"),
        "{}",
        proposed.name
    );
    assert!(pop.problems(u64::MAX, usize::MAX).is_empty());
    // All of it saves and loads exactly, and goes on alike.
    saves_and_goes_on_alike(&mut sim, 3 * DAY);
}

#[test]
fn people_who_see_outsiders_work_a_claimed_place_hold_it_against_them_and_think_worse_of_their_polity()
 {
    let (mut sim, polity_id, law, place) = a_claim_decided();
    assert_eq!(
        law.status,
        LawStatus::InForce,
        "world 5's gathering passed it"
    );
    let (ours, theirs_polity) = {
        let pop = sim.people();
        let ours = pop
            .polities
            .iter()
            .find(|p| p.id == polity_id)
            .expect("ours");
        let other = pop
            .polities
            .iter()
            .find(|p| p.id != polity_id)
            .expect("theirs");
        (ours.settlement, (other.id, other.settlement))
    };
    let (their_polity, theirs) = theirs_polity;
    let pop = sim.people();
    // One of ours who knows the claim, and one of theirs, of households of their own.
    let adult = |s: PermanentId, knows: bool| {
        households_of(&sim, s).into_iter().find_map(|h| {
            let x = pop.household(h)?;
            x.members
                .iter()
                .copied()
                .find(|&m| {
                    pop.person(m)
                        .is_some_and(|p| p.age_years(sim.now()) >= 16.0)
                        && (!knows || law.knows(m))
                })
                .map(|m| (h, m))
        })
    };
    let (our_household, witness) = adult(ours, true).expect("one of ours knows the claim");
    let (their_household, outsider) = adult(theirs, false).expect("an adult of theirs");
    assert!(pop.word.grievances_of(witness).next().is_none());
    // Today both fish the claimed place; at midnight it is folded in.
    let fish_today = |sim: &mut Sim| {
        let today = sim.now().day_index();
        let pop = sim.people_mut_for_tests();
        for (household, settlement, person) in [
            (our_household, ours, witness),
            (their_household, theirs, outsider),
        ] {
            pop.uses.worked(Worked {
                place,
                day: today,
                household,
                settlement,
                kcal: 3_000.0,
                person: Some(person),
            });
        }
    };
    fish_today(&mut sim);
    sim.advance_minutes(DAY).expect("lives");
    let pop = sim.people();
    let rp = &sim.rules().people.relations;
    // The witness holds it against the outsiders' household, under the claim.
    let g = pop
        .word
        .grievances_of(witness)
        .find(|g| g.wrong == Wrong::Trespass)
        .expect("a grievance for the trespass");
    assert_eq!(g.blamed, Blamed::Household(their_household));
    assert_eq!(g.law, law.id);
    assert!(g.harm_days > 0.0);
    // And takes it that the other polity harms theirs; nothing else of their view moved.
    let v = pop
        .polity_views
        .of(witness, their_polity, sim.now().day_index(), rp)
        .expect("a view of the other polity");
    assert!(v.lean(Domain::HarmsUs) > 0.5, "{v:?}");
    assert!((v.lean(Domain::HelpsUs) - 0.5).abs() < 1e-9);
    assert!((v.lean(Domain::KeepsWord) - 0.5).abs() < 1e-9);
    assert_eq!(v.reason.map(|r| r.act), Some(ViewAct::SawTrespass));
    // The outsider is bound by nothing; they hold it against the witness's household only if
    // their own polity claims the place too, under its own claim.
    let their_claim = pop
        .polities
        .iter()
        .find(|p| p.id == their_polity)
        .and_then(|p| p.claim_on(place));
    for g in pop
        .word
        .grievances_of(outsider)
        .filter(|g| g.wrong == Wrong::Trespass)
    {
        assert_eq!(Some(g.law), their_claim);
        assert_eq!(g.blamed, Blamed::Household(our_household));
    }
    assert!(pop.problems(u64::MAX, usize::MAX).is_empty());
    // A day's fishing is a small harm, not worth telling; days of it on end are, and word of it
    // goes round the hearth: within a month another adult of this polity has heard.
    let mut heard = false;
    for day in 0..30 {
        if day < 15 {
            fish_today(&mut sim);
        }
        sim.advance_minutes(DAY).expect("lives");
        heard = sim.people().polity_views.held.iter().any(|(&p, list)| {
            p != witness
                && sim.people().person(p).is_some_and(|person| {
                    person.age_years(sim.now()) >= sim.rules().people.family.independent_age
                        && sim
                            .people()
                            .household(person.household)
                            .is_some_and(|h| h.settlement == Some(ours))
                })
                && list.iter().any(|v| {
                    v.polity == their_polity
                        && v.reason.is_some_and(|r| r.act == ViewAct::HeardTrespass)
                })
        });
        if heard {
            break;
        }
    }
    assert!(heard, "nobody heard of the trespass");
    // Each side's relation is named from its own people: both know the other and claim the place,
    // and one of ours, who saw it, believes the other's people harm theirs.
    {
        let pop = sim.people();
        let ours = pop
            .polities
            .iter()
            .find(|p| p.id == polity_id)
            .expect("ours");
        let other = pop
            .polities
            .iter()
            .find(|p| p.id == their_polity)
            .expect("theirs");
        let e = relations::evidence(&sim, ours, other);
        assert_eq!(e.knowing, e.households);
        assert!(
            e.harms >= 1 && e.aggrieved >= 1 && e.views > e.harms,
            "{e:?}"
        );
        assert_eq!((e.claims, e.contested), (1, 1));
        let label = relations::relation_of(&sim, ours, other);
        assert!(
            matches!(label.standing, Standing::Known | Standing::Wary),
            "{label:?}"
        );
        assert!(
            label.why.iter().any(|w| w.contains("claimed by")),
            "{label:?}"
        );
    }
    relations_named_change_nothing(&mut sim);
    // All of it saves and loads exactly, and goes on alike.
    saves_and_goes_on_alike(&mut sim, 3 * DAY);
}

#[test]
fn word_of_a_claim_crosses_with_visitors_and_a_household_that_heard_of_it_goes_there_less() {
    let (mut sim, polity_id, law, written) = a_claim_decided();
    assert_eq!(
        law.status,
        LawStatus::InForce,
        "world 5's gathering passed it"
    );
    let (ours, theirs, their_polity) = {
        let pop = sim.people();
        let a = pop
            .polities
            .iter()
            .find(|p| p.id == polity_id)
            .expect("ours");
        let b = pop
            .polities
            .iter()
            .find(|p| p.id != polity_id)
            .expect("theirs");
        (a.settlement, b.settlement, b.id)
    };
    // The place their households worked most in the past month (not the one the setup wrote in),
    // which our polity now claims under the same law (as though its gathering had named it too).
    sim.advance_minutes(30 * DAY).expect("lives");
    let day = sim.now().day_index();
    let half = sim.rules().people.places.use_half_life_days;
    let their_households = households_of(&sim, theirs);
    let worked_there = |sim: &Sim, place: Place| -> f64 {
        their_households
            .iter()
            .filter_map(|&h| sim.people().uses.held(h, place, day + 60, half))
            .map(|u| f64::from(u.days))
            .sum()
    };
    let place = {
        let pop = sim.people();
        let mut places: Vec<Place> = their_households
            .iter()
            .filter_map(|h| pop.uses.households.get(h))
            .flatten()
            .filter(|u| matches!(u.place, Place::Patch(_)) && u.place != written)
            .map(|u| u.place)
            .collect();
        places.sort_unstable();
        places.dedup();
        places
            .into_iter()
            .max_by(|&a, &b| worked_there(&sim, a).total_cmp(&worked_there(&sim, b)))
            .expect("they gather somewhere")
    };
    let ours_polity = sim
        .people_mut_for_tests()
        .polities
        .iter_mut()
        .find(|p| p.id == polity_id)
        .expect("ours");
    ours_polity.claimed.push((law.id, place));

    // Word of it crosses only with travellers: kin of ours living there visit, and people of ours
    // who know the claim tell them at the hearth.
    let teller = {
        let pop = sim.people();
        households_of(&sim, ours)
            .into_iter()
            .filter_map(|h| pop.household(h))
            .flat_map(|x| x.members.iter().copied())
            .find(|&m| {
                law.knows(m)
                    && pop
                        .person(m)
                        .is_some_and(|p| p.age_years(sim.now()) >= 30.0)
            })
            .expect("an elder of ours knows the claim")
    };
    // The world as it is now, to live twice below.
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved =
        persist::save(&mut sim, &saves, commons_persist::SaveKind::Manual, "two").expect("saves");
    let kin: Vec<PermanentId> = {
        let pop = sim.people();
        their_households
            .iter()
            .filter_map(|&h| pop.household(h))
            .flat_map(|x| x.members.iter().copied())
            .filter(|&m| {
                pop.person(m)
                    .is_some_and(|p| p.age_years(sim.now()) >= 16.0)
            })
            .take(4)
            .collect()
    };
    let pop = sim.people_mut_for_tests();
    for c in kin {
        pop.records.get_mut(&c).expect("on record").mother = Some(teller);
    }
    let mut heard = None;
    for _ in 0..120 {
        sim.advance_minutes(DAY).expect("lives");
        heard = their_households.iter().find_map(|&h| {
            sim.people()
                .claims_heard
                .of(h)
                .iter()
                .find(|c| c.law == law.id)
                .copied()
        });
        if heard.is_some() {
            break;
        }
    }
    let heard = heard.expect("a household of theirs heard of the claim");
    assert_eq!(heard.polity, polity_id);
    assert_ne!(heard.polity, their_polity);
    assert!(sim.people().problems(u64::MAX, usize::MAX).is_empty());

    // Two lives of the same world a month long, one in which every household of theirs has
    // heard of the claim on the place: there they work it less.
    let mut alike = persist::load(&saved.path, content()).expect("loads");
    let mut unheard = persist::load(&saved.path, content()).expect("loads");
    let pop = alike.people_mut_for_tests();
    for &h in &their_households {
        pop.claims_heard.learn(
            h,
            HeardClaim {
                place,
                law: law.id,
                polity: polity_id,
                day,
                from: teller,
            },
        );
    }
    assert!(unheard.people().claims_heard.households.is_empty());
    alike.advance_minutes(30 * DAY).expect("lives");
    unheard.advance_minutes(30 * DAY).expect("lives");
    let (knowing, not) = (worked_there(&alike, place), worked_there(&unheard, place));
    assert!(
        knowing < not,
        "{knowing} days there knowing of the claim, {not} not"
    );
    saves_and_goes_on_alike(&mut alike, 2 * DAY);

    // Unless they are going hungry: then need, not the claim, decides where they gather (M5c
    // slice AX). Two more lives of the world, their households' food gone and their people
    // drawing on their bodies' reserve, one knowing of the claim: they gather alike.
    let lives = [true, false].map(|knows| {
        let mut sim = persist::load(&saved.path, content()).expect("loads");
        let now = sim.now();
        let params = sim.rules().people.clone();
        let food: Vec<bool> = sim
            .rules()
            .catalog
            .goods
            .iter()
            .map(|g| g.kcal_per_kg > 0.0)
            .collect();
        let pop = sim.people_mut_for_tests();
        for &h in &their_households {
            let members = {
                let x = pop
                    .households
                    .iter_mut()
                    .find(|(_, x)| x.id == h)
                    .expect("lives");
                for (kg, &edible) in x.1.stores.iter_mut().zip(&food) {
                    if edible {
                        *kg = 0.0;
                    }
                }
                x.1.members.clone()
            };
            for (_, p) in pop
                .people
                .iter_mut()
                .filter(|(_, p)| members.contains(&p.id))
            {
                let reserve = civ_agents::population::reserve_kcal(p, now, &params);
                p.energy_kcal = -(0.8 * reserve) as f32;
                p.needs_at = now;
            }
            if knows {
                pop.claims_heard.learn(
                    h,
                    HeardClaim {
                        place,
                        law: law.id,
                        polity: polity_id,
                        day,
                        from: teller,
                    },
                );
            }
        }
        sim.advance_minutes(5 * DAY).expect("lives");
        sim
    });
    let (knowing, not) = (
        worked_there(&lives[0], place),
        worked_there(&lives[1], place),
    );
    assert!(not > 0.0, "they gathered there going hungry");
    assert_eq!(knowing, not, "going hungry, knowing of the claim or not");
}

/// A copy of `sim` whose relation labels and government panel are worked out every day lives
/// exactly as one never labelled (ADR-0020 §1: nothing reads a label).
fn relations_named_change_nothing(sim: &mut Sim) {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved =
        persist::save(sim, &saves, commons_persist::SaveKind::Manual, "named").expect("saves");
    let mut plain = persist::load(&saved.path, content()).expect("loads");
    let mut named = persist::load(&saved.path, content()).expect("loads");
    for _ in 0..5 {
        plain.advance_minutes(DAY).expect("advances");
        named.advance_minutes(DAY).expect("advances");
        for a in &named.people().polities {
            for b in relations::others(&named, a.id) {
                let _ = relations::relation_of(&named, a, b);
            }
        }
        let _ = civ_sim::frames::government::government_response(&named);
    }
    let (a, b) = (
        persist::encode_sections(&plain),
        persist::encode_sections(&named),
    );
    for (x, y) in a.iter().zip(&b) {
        assert!(
            x.tag == persist::SECTION_META || x.bytes == y.bytes,
            "section `{}` differs once named",
            x.tag
        );
    }
}

#[test]
fn a_village_alone_holds_its_places_but_sees_no_outsiders() {
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Alone".to_owned(),
            seed: 5,
            preset_id: PRESET.to_owned(),
            size_cells: 768,
            band_size: 30,
            neighbours: Vec::new(),
            neighbours_known: false,
            regime_id: String::new(),
        },
        content(),
        [7; 16],
    )
    .expect("generates");
    sim.advance_minutes(20 * DAY).expect("lives");
    let pop = sim.people();
    assert!(!pop.uses.households.is_empty(), "its people work places");
    assert!(
        pop.uses
            .households
            .values()
            .flatten()
            .all(|u| u.outsiders.is_empty())
    );
    assert!(pop.polities.iter().all(|p| p.claimed.is_empty()));
}
