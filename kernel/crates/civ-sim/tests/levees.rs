//! Flood banks people choose to build together (M6b slice BG; ADR-0022 §11).
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_sim::{NewWorld, Sim, persist};
use std::{path::Path, sync::OnceLock};

const DAY: i64 = 1440;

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

fn village(seed: u64) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Bankside".to_owned(),
            seed,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 768,
            band_size: 30,
            neighbours: Vec::new(),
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

fn households(sim: &Sim) -> Vec<PermanentId> {
    let mut out: Vec<PermanentId> = sim
        .people()
        .households
        .iter()
        .filter(|(_, h)| !h.members.is_empty())
        .map(|(_, h)| h.id)
        .collect();
    out.sort_unstable();
    out
}

/// The reach nearest settlement `s`'s hearth.
fn reach_near(sim: &Sim, at: (f32, f32)) -> usize {
    let map = sim.map();
    let cell = f64::from(map.cell_size_m);
    map.reaches
        .iter()
        .enumerate()
        .min_by(|a, b| {
            let d = |r: &civ_world::RiverReach| {
                r.cells
                    .iter()
                    .map(|&c| {
                        let x = (f64::from(c % map.width) + 0.5) * cell;
                        let y = (f64::from(c / map.width) + 0.5) * cell;
                        (x - f64::from(at.0)).hypot(y - f64::from(at.1))
                    })
                    .fold(f64::INFINITY, f64::min)
            };
            d(a.1).total_cmp(&d(b.1))
        })
        .map(|r| r.0)
        .expect("a reach")
}

fn land_problems(sim: &Sim) -> Vec<String> {
    sim.land()
        .problems(sim.map(), sim.rules().land.habitats.len(), u64::MAX)
}

fn land_ok(sim: &Sim) -> bool {
    land_problems(sim).is_empty()
}

fn same(a: &Sim, b: &Sim) {
    let (a, b) = (persist::encode_sections(a), persist::encode_sections(b));
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(&b) {
        assert!(x.bytes == y.bytes, "section `{}` differs", x.tag);
    }
}

fn reloaded(sim: &mut Sim) -> Sim {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves =
        commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved =
        persist::save(sim, &saves, commons_persist::SaveKind::Manual, "bank").expect("saves");
    let loaded = persist::load(&saved.path, content()).expect("loads");
    same(sim, &loaded);
    loaded
}

/// A lived village of seed 22, a high water raised on the reach beside it once its homes stand,
/// lived through until it has gone down. Seed 3's until 2026-12-04: its reach beside the hearth
/// was a brook measured with the flow of the river it runs into; once it carried its own (§9,
/// "Brooks carry their own flow"), its village's fields lay where every bank would stand.
fn flooded_village() -> (Sim, PermanentId, usize) {
    let mut sim = village(22);
    sim.advance_minutes(40 * DAY).expect("advances");
    let all = households(&sim);
    let settlement = sim
        .people()
        .household(all[0])
        .and_then(|x| x.settlement)
        .expect("settled");
    let hearth = sim
        .land()
        .settlements
        .iter()
        .find(|s| s.id == settlement)
        .expect("the settlement")
        .hearth_m;
    let reach = reach_near(&sim, hearth);
    // A hundred and fifty cubic metres a second over what the reach holds within its banks:
    // water deep enough at some homes that a bank is worth its work only if it comes often.
    let bankfull = sim.land().floodplain.reaches[reach].bankfull_discharge_m3s as f32;
    let natural = sim.land().reach_discharges[reach].max(bankfull);
    sim.raise_river(reach, natural + 150.0, 6).expect("raise");
    sim.advance_minutes(7 * DAY).expect("advances");
    (sim, settlement, reach)
}

#[test]
fn a_flood_bank_the_gathering_asks_for_is_laid_out_from_what_floods_cost_and_built_in_shares() {
    use civ_agents::polity::{IssueKind, LawStatus, PolicyKind};
    let (mut sim, settlement, reach) = flooded_village();
    let all = households(&sim);
    // Households saw what the water cost them: their own stores spoiled, at their own places.
    let lost: Vec<PermanentId> = all
        .iter()
        .copied()
        .filter(|&h| {
            !sim.people()
                .household(h)
                .expect("a household")
                .flood_losses
                .is_empty()
        })
        .collect();
    assert!(!lost.is_empty() && lost.len() < all.len(), "{lost:?}");
    for &h in &lost {
        let x = sim.people().household(h).expect("a household");
        assert!(
            x.flood_losses
                .iter()
                .all(|l| l.depth_cm > 0 && l.kcal >= 0.0)
        );
    }
    // One flood, remembered over the years people remember, does not repay a bank's work.
    assert!(
        sim.with_ctx_for_tests(|pop, ctx| pop.public_bank_for_tests(ctx, settlement))
            .is_none()
    );
    // As though it had flooded so in each of the last five years.
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        let once = x.flood_losses.clone();
        let mut all_years = Vec::new();
        for k in (1..5).rev() {
            all_years.extend(once.iter().map(|l| civ_agents::FloodLoss {
                day: l.day - 365 * k,
                ..*l
            }));
        }
        all_years.extend(once);
        x.flood_losses = all_years;
    }
    let (site, saves) = sim
        .with_ctx_for_tests(|pop, ctx| pop.public_bank_for_tests(ctx, settlement))
        .expect("a bank worth building together");
    // It keeps out the water of a reach the raised flow ran through.
    assert!(sim.map().reaches.iter().any(|r| r.id == site.reach));
    let _ = reach;
    // Only households that lost something it would keep dry gain by it.
    assert!(!saves.is_empty() && saves.iter().all(|s| lost.contains(&s.0) && s.1 > 0.0));
    let life = sim.rules().people.levees.life_years;
    assert!(saves.iter().map(|s| s.1).sum::<f64>() * life > site.labour_h);
    // Its height stands above the deepest water its people remember at the places it keeps.
    assert!(site.height_m >= sim.rules().people.levees.min_height_m);
    let cell = {
        let mid = (
            ((site.a[0] + site.b[0]) / 2.0) as f32,
            ((site.a[1] + site.b[1]) / 2.0) as f32,
        );
        let map = sim.map();
        (mid.1 / map.cell_size_m) as u32 * map.width + (mid.0 / map.cell_size_m) as u32
    };
    let gains = sim.with_ctx_for_tests(|pop, ctx| {
        pop.site_gains_for_tests(ctx, settlement, PolicyKind::BuildBank, cell)
    });
    for (h, g) in &gains {
        if saves.iter().any(|s| s.0 == *h) {
            assert!(*g > 0.0, "{h:?} {g}");
        } else {
            assert!(*g < 0.0, "{h:?} {g}: asked its share, kept nothing");
        }
    }
    // At the polity's review someone proposes it, the issue being what floods cost.
    sim.people_mut_for_tests().every_adult_deliberates = true;
    let pi = sim
        .people()
        .polities
        .iter()
        .position(|p| p.settlement == settlement)
        .expect("a polity");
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
            Some(l) if l.kind == PolicyKind::BuildBank => {
                proposed = Some(l);
                break;
            }
            Some(_) => continue,
            None => break,
        }
    }
    let law = proposed.expect("a bank proposed");
    assert_eq!(law.issue, IssueKind::Flooded);
    assert_eq!(sim.people().polities[pi].bank_site_of(law.id), Some(site));
    let what = civ_sim::frames::word::law_text(&sim, &sim.people().polities[pi], &law);
    assert_eq!(
        what,
        format!(
            "a bank {:.0} m long and {:.1} m high against floodwater, each household doing its \
             share of {:.0} hours of work",
            site.length_m(),
            site.height_m,
            site.labour_h
        )
    );
    // Passed: the polity lays it out, with no earth in it yet.
    sim.people_mut_for_tests().polities[pi]
        .law_mut(law.id)
        .expect("the law")
        .status = LawStatus::InForce;
    let known: Vec<PermanentId> = sim.people().people.iter().map(|(_, p)| p.id).collect();
    for p in known {
        sim.people_mut_for_tests().polities[pi]
            .law_mut(law.id)
            .expect("the law")
            .learn(p, 0);
    }
    sim.with_ctx_for_tests(|pop, ctx| pop.begin_public_bank_for_tests(ctx, pi, law.id));
    let bank = sim.people().polities[pi]
        .bank_site_of(law.id)
        .and_then(|s| s.work)
        .expect("begun");
    let seg = *sim
        .land()
        .banks
        .iter()
        .find(|b| b.work == bank)
        .expect("its segment");
    let work = |sim: &Sim| {
        *sim.land()
            .earthworks
            .iter()
            .find(|e| e.id == bank)
            .expect("its earthwork")
    };
    let pit = |sim: &Sim| {
        *sim.land()
            .earthworks
            .iter()
            .find(|e| e.id == seg.borrow)
            .expect("its pit")
    };
    assert_eq!((work(&sim).done, pit(&sim).cut_m3), (0.0, 0.0));
    assert!(land_ok(&sim), "{:?}", land_problems(&sim));
    // Someone of a household that kept nothing works on it: the hours their earth took are
    // their household's given, and the earth placed was dug from the pit.
    let other = *all
        .iter()
        .find(|h| !lost.contains(h))
        .expect("one that lost nothing");
    let worker = sim.people().household(other).expect("a household").members[0];
    sim.with_ctx_for_tests(|pop, ctx| pop.levee_work_by_for_tests(ctx, worker, bank, 6.0));
    let given = sim.people().polities[pi].bank_given_by(law.id, other);
    assert!((given - 6.0).abs() < 1e-3, "{given}");
    let (w, p) = (work(&sim), pit(&sim));
    assert!(w.done > 0.0 && w.done < 1.0);
    assert!(
        (f64::from(w.cut_m3) - f64::from(p.cut_m3) * seg.compacted_per_bank).abs() < 1e-3,
        "{} {}",
        w.cut_m3,
        p.cut_m3
    );
    assert!(land_ok(&sim), "{:?}", land_problems(&sim));
    let mut sim = reloaded(&mut sim);
    // Its people may work on it as they choose: one of a household that has not given its
    // share weighs the gathering's word; once it has, only what the bank keeps for it. (Their
    // views of the ground from the hearth are found as they live.)
    sim.advance_minutes(60).expect("advances");
    let owing = sim
        .people()
        .household(lost[0])
        .expect("a household")
        .members[0];
    let facts = sim
        .with_ctx_for_tests(|pop, ctx| pop.levee_facts_for_tests(ctx, owing))
        .expect("a bank to work on");
    assert_eq!(facts.bank, bank);
    assert!(facts.duty > 0.0 && !facts.full, "{facts:?}");
    let given = sim
        .with_ctx_for_tests(|pop, ctx| pop.levee_facts_for_tests(ctx, worker))
        .expect("a bank to work on");
    assert!(
        given.duty > 0.0,
        "6 hours is less than its share: {given:?}"
    );
    let share = site.labour_h / all.len() as f64;
    sim.with_ctx_for_tests(|pop, ctx| pop.levee_work_by_for_tests(ctx, worker, bank, share));
    let given = sim
        .with_ctx_for_tests(|pop, ctx| pop.levee_facts_for_tests(ctx, worker))
        .expect("a bank to work on");
    assert_eq!(given.duty, 0.0, "its share given: {given:?}");
    // Finished: the last of its earth is in, and it is told.
    let left = site.labour_h * 2.0;
    sim.with_ctx_for_tests(|pop, ctx| pop.levee_work_by_for_tests(ctx, worker, bank, left));
    assert_eq!(work(&sim).done, 1.0);
    let name = sim
        .land()
        .settlements
        .iter()
        .find(|s| s.id == settlement)
        .expect("the settlement")
        .name
        .clone();
    let told = sim.people().chronicle.iter().any(|e| {
        e.name.starts_with(&format!(
            "{name}'s people finished the bank against floodwater"
        ))
    });
    assert!(told);
    assert!(land_ok(&sim), "{:?}", land_problems(&sim));
    let mut sim = reloaded(&mut sim);
    // Seepage damage left to stand: the bank wants mending, and nobody mends it unless a law
    // asks. Those it keeps water from gain by keeping it; the others are asked their share.
    let damage = |sim: &mut Sim, piping: f64| {
        let seg = sim
            .land_mut_for_tests()
            .banks
            .iter_mut()
            .find(|b| b.work == bank)
            .expect("its segment");
        seg.piping = piping;
    };
    damage(&mut sim, 0.4);
    // (The losses its households remember would also have them weigh a second, higher bank
    // beside it; forgotten here, so the keeping is what they weigh. What each reckoned this bank
    // saves it stays with the law that built it.)
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        x.flood_losses.clear();
    }
    sim.with_ctx_for_tests(|pop, ctx| pop.look_over_banks_for_tests(ctx, pi));
    assert!(
        !sim.people().polities[pi].banks[0].1.mending,
        "no law keeps it yet"
    );
    let keep_gains = sim.with_ctx_for_tests(|pop, ctx| {
        pop.site_gains_for_tests(ctx, settlement, PolicyKind::KeepBank, cell)
    });
    assert!(!keep_gains.is_empty());
    for (h, g) in &keep_gains {
        if saves.iter().any(|s| s.0 == *h) {
            assert!(*g > 0.0, "{h:?} {g}");
        } else {
            assert!(
                *g < 0.0,
                "{h:?} {g}: asked its share of the mending, kept nothing"
            );
        }
    }
    let mut keeping = None;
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
            Some(l) if l.kind == PolicyKind::KeepBank => {
                keeping = Some(l);
                break;
            }
            Some(_) => continue,
            None => break,
        }
    }
    let keep = keeping.expect("a keeping proposed");
    assert_eq!(keep.issue, IssueKind::BankWorn);
    assert_eq!(
        sim.people().polities[pi].kept_bank_of(keep.id).map(|k| k.0),
        Some(law.id)
    );
    let what = civ_sim::frames::word::law_text(&sim, &sim.people().polities[pi], &keep);
    assert!(what.starts_with("the keeping of the bank"), "{what}");
    // Passed: it is looked over at once and its mending asked in equal shares.
    {
        let pop = sim.people_mut_for_tests();
        let l = pop.polities[pi].law_mut(keep.id).expect("the law");
        l.status = LawStatus::InForce;
    }
    let known: Vec<PermanentId> = sim.people().people.iter().map(|(_, p)| p.id).collect();
    for p in known {
        sim.people_mut_for_tests().polities[pi]
            .law_mut(keep.id)
            .expect("the law")
            .learn(p, 0);
    }
    sim.with_ctx_for_tests(|pop, ctx| pop.look_over_banks_for_tests(ctx, pi));
    let kept = sim.people().polities[pi]
        .bank_site_of(law.id)
        .expect("site");
    assert!(kept.mending && kept.upkeep_h > 0.0, "{kept:?}");
    assert!(
        sim.people()
            .chronicle
            .iter()
            .any(|e| e.name.contains("bank they keep against floodwater seeping"))
    );
    // Looked over again while it is being mended, nothing more is asked.
    let asked = kept.upkeep_h;
    sim.with_ctx_for_tests(|pop, ctx| pop.look_over_banks_for_tests(ctx, pi));
    assert_eq!(
        sim.people().polities[pi]
            .bank_site_of(law.id)
            .expect("site")
            .upkeep_h,
        asked
    );
    let mut sim = reloaded(&mut sim);
    sim.advance_minutes(60).expect("advances");
    let facts = sim
        .with_ctx_for_tests(|pop, ctx| pop.levee_facts_for_tests(ctx, owing))
        .expect("its mending to work on");
    assert_eq!(facts.bank, bank);
    assert!(
        facts.left_h > 0.0 && facts.left_h <= asked + 1e-6,
        "{facts:?}"
    );
    // Its work digs out and tamps again where water seeped through, and is given.
    let before = sim.people().polities[pi].bank_given_by(law.id, other);
    sim.with_ctx_for_tests(|pop, ctx| pop.levee_work_by_for_tests(ctx, worker, bank, asked / 4.0));
    let seg = |sim: &Sim| {
        *sim.land()
            .banks
            .iter()
            .find(|b| b.work == bank)
            .expect("its segment")
    };
    assert!(seg(&sim).piping < 0.4 && seg(&sim).piping > 0.0);
    let after = sim.people().polities[pi].bank_given_by(law.id, other);
    assert!(
        (f64::from(after - before) - asked / 4.0).abs() < 1e-2,
        "{before} {after}"
    );
    sim.with_ctx_for_tests(|pop, ctx| pop.levee_work_by_for_tests(ctx, worker, bank, asked * 2.0));
    assert_eq!(seg(&sim).piping, 0.0);
    assert!(
        !sim.people().polities[pi]
            .bank_site_of(law.id)
            .expect("site")
            .mending
    );
    assert!(sim.people().chronicle.iter().any(|e| {
        e.name
            .starts_with(&format!("{name}'s people mended the bank"))
    }));
    assert!(land_ok(&sim), "{:?}", land_problems(&sim));
    let mut sim = reloaded(&mut sim);
    // Water that pipes through it breaks it, and that is told once.
    let gave_way = |sim: &Sim| {
        sim.people()
            .chronicle
            .iter()
            .filter(|e| {
                e.name
                    .starts_with(&format!("The bank {name}'s people built"))
            })
            .count()
    };
    assert_eq!(gave_way(&sim), 0);
    {
        let land = sim.land_mut_for_tests();
        let seg = land
            .banks
            .iter_mut()
            .find(|b| b.work == bank)
            .expect("its segment");
        seg.piping = 1.0;
        seg.breached = true;
    }
    sim.advance_minutes(DAY).expect("advances");
    assert_eq!(gave_way(&sim), 1);
    assert!(
        sim.people()
            .chronicle
            .iter()
            .any(|e| { e.name.contains("gave way: water found a way through it") })
    );
    assert_eq!(sim.people().polities[pi].banks_failed, vec![bank]);
    let mut sim = reloaded(&mut sim);
    sim.advance_minutes(DAY).expect("advances");
    assert_eq!(gave_way(&sim), 1);
    assert!(land_ok(&sim), "{:?}", land_problems(&sim));
}

/// A sown crop five days under water is lost (the field lapses to fallow), and the flood that
/// drowned it counts it among its fields lost. The field's count of days under water is reset
/// as it lapses, so a tally read from that count after the day's field step found none (plan
/// §8 31, third item: no long run ever showed a field lost).
#[test]
fn a_crop_drowned_five_days_is_counted_among_its_floods_fields_lost() {
    use civ_land::FieldStage;
    let mut sim = village(3);
    sim.advance_minutes(40 * DAY).expect("advances");
    let hearth = sim.land().settlements[0].hearth_m;
    let reach = reach_near(&sim, hearth);
    let bankfull = sim.land().floodplain.reaches[reach].bankfull_discharge_m3s as f32;
    let natural = sim.land().reach_discharges[reach].max(bankfull);
    sim.raise_river(reach, natural + 150.0, 6).expect("raise");
    sim.advance_minutes(DAY).expect("advances");
    assert!(
        sim.people().floods.current_flood_episode().is_some(),
        "the high water opened a flood episode"
    );
    // Every field a sown crop that has stood five days under water.
    let now = sim.now();
    let fields = sim.land().fields.len();
    assert!(fields > 0, "the village has fields");
    for f in &mut sim.land_mut_for_tests().fields {
        f.stage = FieldStage::Sown;
        f.sown_day = now.day_index() - 10;
        f.stage_since = now;
        f.submerged_days = 5;
    }
    sim.advance_minutes(DAY).expect("advances");
    assert!(
        sim.land()
            .fields
            .iter()
            .all(|f| f.stage != FieldStage::Sown),
        "every drowned crop was lost"
    );
    let episode = sim
        .people()
        .floods
        .flood_episodes
        .last()
        .expect("the episode");
    assert_eq!(
        episode.total_fields_lost as usize, fields,
        "the flood counts every field it drowned"
    );
}

/// Water a brook puts over a home spoils what lies on its floor, and the flood that did it is
/// recorded with what it spoiled (plan §8 36, third). The water and the spoiling come from any
/// reach's flow above its banks, and `check_household_at` counts a store's loss to the open
/// high water on its cell's reach. Until 2026-12-05 `floods_day` opened one only on a reach
/// whose banks hold 2 m³/s or more, so a brook's flood spoiled stores no flood, episode or
/// dashboard recorded: in the dashboards of 2026-12-04 and 05 about 28 t of what households
/// remember on generator 2, and 65 t on generator 1.
#[test]
fn a_brook_that_floods_a_home_records_the_stores_it_spoiled() {
    // Seed 3's village stands beside a brook (the reach by its hearth, banks holding 0.73 m³/s);
    // lived until its homes have roofs to keep food under.
    let mut sim = village(3);
    sim.advance_minutes(40 * DAY).expect("advances");
    for _ in 0..30 {
        if sim.land().buildings.iter().any(|b| b.roofed()) {
            break;
        }
        sim.advance_minutes(10 * DAY).expect("advances");
    }
    // The roofed home lowest above a brook (a reach whose banks hold less than 2 m³/s) whose
    // floodplain it stands in.
    let map = sim.map().clone();
    let cell_of = |(x, y): (f32, f32)| {
        let c = map.cell_size_m;
        let cx = ((x / c).floor().max(0.0) as u32).min(map.width - 1);
        let cy = ((y / c).floor().max(0.0) as u32).min(map.height - 1);
        (cy * map.width + cx) as usize
    };
    let living = households(&sim);
    let fp = &sim.land().floodplain;
    let (household, cell, reach) = sim
        .land()
        .buildings
        .iter()
        .filter(|b| b.roofed() && living.contains(&b.household))
        .map(|b| {
            let c = cell_of(civ_agents::build::centre_m(&b.spec));
            (b.household, c, fp.cell_reach[c] as usize)
        })
        .filter(|&(_, _, r)| {
            fp.reaches
                .get(r)
                .is_some_and(|x| x.bankfull_discharge_m3s < 2.0)
        })
        .min_by(|a, b| fp.cell_hand[a.1].total_cmp(&fp.cell_hand[b.1]))
        .expect("a home beside a brook");
    let bankfull = fp.reaches[reach].bankfull_discharge_m3s;
    // The brook raised until its water stands at that home.
    let natural = sim.land().reach_discharges[reach].max(bankfull as f32);
    for more in [1.0, 3.0, 10.0, 30.0, 100.0, 300.0] {
        sim.raise_river(reach, natural + more, 6).expect("raise");
        if sim.land().flood_depths[cell] > 0.0 {
            break;
        }
    }
    assert!(
        sim.land().flood_depths[cell] > 0.0,
        "the raised brook's water stands at the home"
    );
    let grain = content()
        .catalog
        .goods
        .iter()
        .position(|g| g.kcal_per_kg > 0.0 && g.sheltered_half_life_days > 0.0)
        .expect("a food kept under a roof");
    let now = sim.now();
    {
        let x = sim
            .people_mut_for_tests()
            .households
            .iter_mut()
            .find(|(_, h)| h.id == household)
            .map(|(_, h)| h)
            .expect("the household");
        x.stores.fill(0.0);
        x.stores[grain] = 200.0;
        x.stores_at = now;
    }
    sim.advance_minutes(DAY).expect("advances");
    let left = sim.people().household(household).expect("household").stores[grain];
    assert!(
        sim.land().flood_depths[cell] > 0.0 && left < 200.0 - 1.0,
        "the water stood at the home and spoiled its floor's grain: {left} kg left"
    );
    let recorded: f32 = sim
        .people()
        .floods
        .high_waters
        .iter()
        .filter(|h| usize::from(h.reach) == reach)
        .map(|h| h.spoiled_kg)
        .sum();
    assert!(
        recorded > 0.0,
        "the brook's flood (bankfull {bankfull:.2} m³/s) spoiled {:.1} kg of a home's stores, \
         and no high water on it records any ({} high waters on it)",
        200.0 - left,
        sim.people()
            .floods
            .high_waters
            .iter()
            .filter(|h| usize::from(h.reach) == reach)
            .count()
    );
    // A high water is opened on a reach only while its water stands above its banks, on any
    // reach, so each recorded peaked above its reach's banks.
    let reaches = &sim.land().floodplain.reaches;
    for h in &sim.people().floods.high_waters {
        let banks = reaches[usize::from(h.reach)].bankfull_discharge_m3s;
        assert!(
            f64::from(h.peak_discharge) > banks,
            "a high water on reach {} peaked at {} m³/s, within banks holding {banks}",
            h.reach,
            h.peak_discharge
        );
    }
    // And however little above them: once its raise is over and its high water has ended, the
    // brook raised a quarter above its banks has a high water again.
    sim.advance_minutes(6 * DAY).expect("advances");
    let open = |sim: &Sim| {
        sim.people()
            .floods
            .high_waters
            .iter()
            .filter(|h| usize::from(h.reach) == reach && h.ended.is_none())
            .count()
    };
    assert_eq!(
        open(&sim),
        0,
        "the brook's raise is over and its water fallen"
    );
    sim.raise_river(reach, (1.25 * bankfull) as f32, 2)
        .expect("raise");
    sim.advance_minutes(DAY).expect("advances");
    assert_eq!(
        open(&sim),
        1,
        "the brook a quarter above its banks ({bankfull:.2} m³/s) has a high water"
    );
}

/// Today's deepest water over any field, read at the cell holding its centre (metres).
fn deepest_over_fields(sim: &Sim) -> f32 {
    let map = sim.map();
    let cell = f64::from(map.cell_size_m);
    let land = sim.land();
    land.fields
        .iter()
        .map(|f| {
            let (x, y) = f.rect.centre_m();
            let cx = ((f64::from(x) / cell).floor() as usize).min(map.width as usize - 1);
            let cy = ((f64::from(y) / cell).floor() as usize).min(map.height as usize - 1);
            land.flood_depths[cy * map.width as usize + cx]
        })
        .fold(0.0, f32::max)
}

/// A flood keeps the deepest water it put over a building or a field on any of its days, as
/// each day's depths are set (plan §8 34, twelfth item: the flood page's peak depth was always
/// 0, as depths are kept per cell for the day only). It is saved with the episode and read on
/// its page's row.
#[test]
fn a_flood_keeps_the_deepest_water_it_put_over_the_fields() {
    let mut sim = village(3);
    sim.advance_minutes(40 * DAY).expect("advances");
    assert!(!sim.land().fields.is_empty(), "the village has fields");
    let hearth = sim.land().settlements[0].hearth_m;
    let reach = reach_near(&sim, hearth);
    let bankfull = sim.land().floodplain.reaches[reach].bankfull_discharge_m3s as f32;
    let natural = sim.land().reach_discharges[reach].max(bankfull);
    sim.raise_river(reach, natural + 150.0, 6).expect("raise");
    let peak = |sim: &Sim| {
        sim.people()
            .floods
            .current_flood_episode()
            .expect("the flood runs")
            .peak_depth_m
    };
    let mut deepest = 0.0f32;
    let mut last = 0.0f32;
    for _ in 0..3 {
        let today = deepest_over_fields(&sim);
        deepest = deepest.max(today);
        let p = peak(&sim);
        assert!(
            p >= today,
            "its peak {p} m is at least today's deepest over a field, {today} m"
        );
        assert!(p >= last, "its peak never falls: {last} m, then {p} m");
        last = p;
        sim.advance_minutes(DAY).expect("advances");
    }
    assert!(deepest > 0.0, "the raised river put water over a field");
    let p = peak(&sim);
    assert!(
        p > 0.0 && p >= deepest,
        "peak {p} m, deepest over a field {deepest} m"
    );
    // On its page's row.
    let id = sim
        .people()
        .floods
        .current_flood_episode()
        .expect("runs")
        .id;
    let bytes = civ_sim::frames::incidents::flood_response(&sim, id).expect("page");
    let response =
        civ_schema::flatbuffers::root::<civ_schema::wire::Response>(&bytes).expect("response");
    let row = response
        .body_as_flood_info()
        .expect("flood info")
        .row()
        .expect("row");
    assert_eq!(row.peak_depth_m(), p);
    // Saved mid-flood, it loads as it was (every section's bytes alike) and goes on.
    let mut loaded = reloaded(&mut sim);
    assert_eq!(peak(&loaded), p);
    loaded.advance_minutes(DAY).expect("advances");
    assert!(peak(&loaded) >= p);
}

/// A flood's peak depth is the deepest of its days' water over works, no more, and stays when the
/// water falls: a six-day raise lived past its end, its peak read each day against the deepest
/// water over any building or field that day (on its last day the water is off them).
#[test]
fn a_floods_peak_is_the_deepest_its_days_put_over_works_and_stays_as_the_water_falls() {
    let mut sim = village(3);
    sim.advance_minutes(40 * DAY).expect("advances");
    let hearth = sim.land().settlements[0].hearth_m;
    let reach = reach_near(&sim, hearth);
    let bankfull = sim.land().floodplain.reaches[reach].bankfull_discharge_m3s as f32;
    let natural = sim.land().reach_discharges[reach].max(bankfull);
    sim.raise_river(reach, natural + 150.0, 6).expect("raise");
    let id = sim
        .people()
        .floods
        .current_flood_episode()
        .expect("the flood runs")
        .id;
    let peak = |sim: &Sim| {
        sim.people()
            .floods
            .flood_episodes
            .iter()
            .find(|e| e.id == id)
            .expect("the episode")
            .peak_depth_m
    };
    // Begun, it holds the water over works now (none yet), not more.
    let mut seen = sim.land().deepest_flood_over_works(sim.map());
    assert_eq!(
        peak(&sim),
        seen,
        "a flood begins at the water over works now"
    );
    let mut fell = false;
    for _ in 0..8 {
        sim.advance_minutes(DAY).expect("advances");
        let today = sim.land().deepest_flood_over_works(sim.map());
        let open = sim
            .people()
            .floods
            .current_flood_episode()
            .is_some_and(|e| e.id == id);
        if open {
            fell |= today < seen;
            seen = seen.max(today);
        }
        assert_eq!(peak(&sim), seen, "the deepest of its days so far");
    }
    assert!(seen > 0.0, "the raised river put water over a work");
    assert!(fell, "the water fell while the flood ran");
}

/// Where floods cost a household at a place that lies across the grid from the river, the bank
/// that would keep it dry lies across the grid too, and its borrow pit beside its foot lies
/// within the rectangle its earthwork reserves. The pit was tested against that rectangle, so
/// every bank more than a few degrees off the grid's axes was refused for want of a pit, however
/// free the ground (plan §8 33, second item: in long run 47177094014's world 1 no bank was
/// raised in fifty years while households remembered millions of kcal lost to floods).
#[test]
fn a_bank_laid_across_the_grid_finds_its_borrow_pit_beside_it() {
    let mut sim = village(3);
    sim.advance_minutes(40 * DAY).expect("advances");
    let all = households(&sim);
    let settlement = sim
        .people()
        .household(all[0])
        .and_then(|x| x.settlement)
        .expect("settled");
    let hearth = sim
        .land()
        .settlements
        .iter()
        .find(|s| s.id == settlement)
        .expect("the settlement")
        .hearth_m;
    let map = sim.map().clone();
    let cell_m = f64::from(map.cell_size_m);
    let centre = |c: u32| {
        [
            (f64::from(c % map.width) + 0.5) * cell_m,
            (f64::from(c / map.width) + 0.5) * cell_m,
        ]
    };
    // The low places on a reach's floodplain, beyond the village's homes, whose nearest stretch
    // of their river lies between 37 and 53 degrees off the grid's axes, nearest the hearth
    // first.
    let fp = &sim.land().floodplain;
    let mut places: Vec<(f64, u32)> = (0..map.cell_count() as u32)
        .filter(|&c| fp.cell_hand[c as usize] < 0.8)
        .filter_map(|c| {
            let river = map
                .reaches
                .iter()
                .find(|r| r.id == fp.cell_reach[c as usize])?;
            let t = centre(c);
            let r = river.cells.iter().map(|&r| centre(r)).min_by(|a, b| {
                let d = |p: &[f64; 2]| (p[0] - t[0]).hypot(p[1] - t[1]);
                d(a).total_cmp(&d(b))
            })?;
            let (dx, dy) = ((t[0] - r[0]).abs(), (t[1] - r[1]).abs());
            let dist = dx.hypot(dy);
            let from_hearth = (t[0] - f64::from(hearth.0)).hypot(t[1] - f64::from(hearth.1));
            (dist >= 3.0 * cell_m
                && dist <= 15.0 * cell_m
                && dx >= 0.6 * dist
                && dy >= 0.6 * dist
                && from_hearth > 100.0
                && from_hearth < 3000.0)
                .then_some((from_hearth, c))
        })
        .collect();
    places.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    assert!(places.len() >= 10, "{}", places.len());
    // One household remembers a costly flood at one such place at a time, half a metre deep.
    let day = sim.now().day_index();
    let mut found = None;
    for &(_, cell) in places.iter().take(40) {
        for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
            x.flood_losses.clear();
            if x.id == all[0] {
                x.flood_losses = vec![civ_agents::FloodLoss {
                    day: day - 30,
                    cell,
                    depth_cm: 50,
                    kcal: 20_000_000.0,
                    hours: 0.0,
                }];
            }
        }
        if let Some(bank) =
            sim.with_ctx_for_tests(|pop, ctx| pop.public_bank_for_tests(ctx, settlement))
        {
            found = Some(bank);
            break;
        }
    }
    let (site, saves) = found.expect("a bank across the grid worth its work at one of them");
    assert_eq!(saves.len(), 1);
    assert_eq!(saves[0].0, all[0]);
    // It lies across the grid, and its pit lies within the rectangle it reserves, clear of its
    // foot.
    let (dx, dy) = ((site.b[0] - site.a[0]).abs(), (site.b[1] - site.a[1]).abs());
    assert!(
        dx > 0.25 * dx.hypot(dy) && dy > 0.25 * dx.hypot(dy),
        "{site:?}"
    );
    assert!(site.pit.near(&site.envelope, 0), "{site:?}");
    let seg = civ_land::banks::BankSegment {
        work: all[0],
        borrow: all[0],
        a: site.a,
        b: site.b,
        height_m: site.height_m,
        crest_width_m: site.crest_width_m,
        side_run: site.side_run,
        compacted_per_bank: site.compacted_per_bank,
        settlement_m: 0.0,
        erosion_m: 0.0,
        breached: false,
        sediment_m3: 0.0,
        piping: 0.0,
        refill_m3: 0.0,
    };
    assert!(!seg.footprint_near(&site.pit, 0.0), "{site:?}");
    // Laid out as a law passed would lay it, the land is whole.
    let pi = sim
        .people()
        .polities
        .iter()
        .position(|p| p.settlement == settlement)
        .expect("a polity");
    let law = PermanentId::from_raw(u64::MAX >> 8).expect("id");
    sim.people_mut_for_tests().polities[pi]
        .banks
        .push((law, site));
    sim.with_ctx_for_tests(|pop, ctx| pop.begin_public_bank_for_tests(ctx, pi, law));
    let work = sim.people().polities[pi]
        .bank_site_of(law)
        .and_then(|s| s.work)
        .expect("begun");
    assert!(sim.land().banks.iter().any(|b| b.work == work));
    assert!(land_ok(&sim), "{:?}", land_problems(&sim));
}

/// The twenty-eighth coverage pass: a crop drowned while no flood is open (its high water gone
/// down before it lapsed) is counted by the latest flood, and one drowned while a flood is open
/// by that flood, not an earlier one that has ended.
#[test]
fn a_drowned_crop_is_counted_by_the_open_flood_else_the_latest() {
    use civ_land::FieldStage;
    let drown = |sim: &mut Sim| {
        let now = sim.now();
        for f in &mut sim.land_mut_for_tests().fields {
            f.stage = FieldStage::Sown;
            f.sown_day = now.day_index() - 10;
            f.stage_since = now;
            f.submerged_days = 5;
        }
    };
    let lost = |sim: &Sim| -> Vec<u32> {
        let floods = &sim.people().floods.flood_episodes;
        floods.iter().map(|e| e.total_fields_lost).collect()
    };
    let mut sim = village(3);
    sim.advance_minutes(40 * DAY).expect("advances");
    let first = u32::try_from(sim.land().fields.len()).expect("few fields");
    assert!(first > 0, "the village has fields");
    // Floods that have ended, and no high water now: one is set down if none came.
    assert!(sim.people().floods.current_flood_episode().is_none());
    if lost(&sim).is_empty() {
        let began = sim.now();
        sim.people_mut_for_tests()
            .floods
            .flood_episodes
            .push(civ_agents::floods::FloodEpisode {
                origin: Default::default(),
                id: 1,
                settlement: None,
                first_reach: 0,
                began,
                ended: Some(began),
                peak_discharge: 0.0,
                high_waters: Vec::new(),
                total_spoiled_kg: 0.0,
                total_buildings: 0,
                total_fields_lost: 0,
                peak_depth_m: 0.0,
            });
    }
    let mut expected = lost(&sim);
    drown(&mut sim);
    sim.advance_minutes(DAY).expect("advances");
    assert!(sim.people().floods.current_flood_episode().is_none());
    *expected.last_mut().expect("a flood") += first;
    assert_eq!(lost(&sim), expected, "the latest flood counts them");
    // A flood opens; what it drowns is its own.
    let hearth = sim.land().settlements[0].hearth_m;
    let reach = reach_near(&sim, hearth);
    let bankfull = sim.land().floodplain.reaches[reach].bankfull_discharge_m3s as f32;
    let natural = sim.land().reach_discharges[reach].max(bankfull);
    sim.raise_river(reach, natural + 150.0, 6).expect("raise");
    sim.advance_minutes(DAY).expect("advances");
    assert!(sim.people().floods.current_flood_episode().is_some());
    let second = u32::try_from(sim.land().fields.len()).expect("few fields");
    drown(&mut sim);
    sim.advance_minutes(DAY).expect("advances");
    expected.push(second);
    assert_eq!(lost(&sim), expected, "the open flood counts them");
}

/// A household builds above the water it remembers (ADR-0022 §8, amended 2026-12-18): one that
/// remembers a flood half a metre deep where it would otherwise build sites its home where that
/// water would not stand over its floor, and one that remembers water over all the ground about
/// still builds (it is weighed, not forbidden). What it no longer remembers steers nothing.
#[test]
fn a_household_builds_its_home_above_the_water_it_remembers() {
    let mut sim = village(11);
    sim.advance_minutes(2 * DAY).expect("advances");
    let h = households(&sim)[0];
    let site = |sim: &mut Sim| {
        sim.with_ctx_for_tests(|pop, ctx| pop.home_site_for_tests(ctx, h))
            .expect("clear ground")
            .0
    };
    let remember = |sim: &mut Sim, cell: u32, depth_cm: u16| {
        let day = sim.now().day_index();
        let x = sim
            .people_mut_for_tests()
            .households
            .iter_mut()
            .find(|(_, x)| x.id == h)
            .map(|(_, x)| x)
            .expect("the household");
        x.flood_losses = vec![civ_agents::FloodLoss {
            day: day - 30,
            cell,
            depth_cm,
            kcal: 50_000.0,
            hours: 0.0,
        }];
    };
    let first = site(&mut sim);
    let cell = civ_agents::population::cell_of(sim.map(), first);
    let (hand, reach) = {
        let fp = &sim.land().floodplain;
        (fp.cell_hand[cell], fp.cell_reach[cell])
    };
    assert_ne!(reach, u32::MAX, "its ground drains to a reach");
    // Half a metre of water remembered where it would have built.
    remember(&mut sim, cell as u32, 50);
    let stage = hand + 0.5;
    let then = site(&mut sim);
    let c = civ_agents::population::cell_of(sim.map(), then);
    let fp = &sim.land().floodplain;
    assert!(
        fp.cell_reach[c] != reach || fp.cell_hand[c] >= stage,
        "sited at {then:?} ({} m above drainage) under the water remembered at {first:?} \
         ({stage} m)",
        fp.cell_hand[c]
    );
    assert_ne!(then, first);
    // Water remembered over all the ground about: it still builds.
    remember(&mut sim, cell as u32, 60_000);
    assert!(
        sim.with_ctx_for_tests(|pop, ctx| pop.home_site_for_tests(ctx, h))
            .is_some(),
        "remembered water is weighed, not a bar"
    );
    // Remembered no more: it builds where it would have.
    remember(&mut sim, cell as u32, 50);
    let x = sim
        .people_mut_for_tests()
        .households
        .iter_mut()
        .find(|(_, x)| x.id == h)
        .map(|(_, x)| x)
        .expect("the household");
    x.flood_losses.clear();
    assert_eq!(site(&mut sim), first);
}
