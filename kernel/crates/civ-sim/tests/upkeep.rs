//! The condition of buildings (M3b slice P, ADR-0009 §4–6): each group's quality drawn once from
//! its builders' skill when its stage is finished; loss that grows month by month with exposure;
//! a roof that leaks keeps less dry; upkeep that mends the worst of what shows before anything new
//! is built; a ruin that shelters nothing; and loads weighed each day, under which a weak part
//! gives way.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::build::{self, Shape};
use civ_agents::condition;
use civ_agents::history::{Cause, ChronicleKind};
use civ_agents::params::BuildingDef;
use civ_agents::person::Flow;
use civ_agents::structure;
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_core::time::MONTH_LENGTHS;
use civ_grammar::{Expansion, GroupKind, Stage};
use civ_land::{Building, BuildingState, GroupState};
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

fn world(seed: u64) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Upkeep".to_owned(),
            seed,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 512,
            band_size: 0,
            neighbours: Vec::new(),
            neighbours_known: false,
            regime_id: String::new(),
        },
        content(),
        [7; 16],
    )
    .expect("generates")
}

fn hut_def() -> &'static BuildingDef {
    let catalog = &content().catalog;
    &catalog.buildings[catalog
        .building_index("core:building/hut")
        .expect("the hut")]
}

fn good(id: &str) -> usize {
    content()
        .catalog
        .good_index(id)
        .unwrap_or_else(|| panic!("{id}"))
}

/// World `seed`'s first household, given a finished hut at its home (its groups sound, as if
/// built at middling skill): the household and the hut.
fn housed(seed: u64) -> (Sim, PermanentId, PermanentId) {
    let mut sim = world(seed);
    let (household, home) = {
        let (_, h) = sim
            .people()
            .households
            .iter()
            .min_by_key(|(_, h)| h.id)
            .expect("a household");
        (h.id, h.home)
    };
    let spec = build::design_shape(
        hut_def(),
        &content().catalog.goods,
        Shape::Round { radius: 310 },
        home,
        None,
    )
    .expect("a hut");
    let hut = sim
        .place_building_for_tests(household, spec, Stage::ALL.len() as u8)
        .expect("placed");
    (sim, household, hut)
}

fn building(sim: &Sim, id: PermanentId) -> &Building {
    sim.land()
        .buildings
        .iter()
        .find(|b| b.id == id)
        .expect("the building")
}

fn building_mut(sim: &mut Sim, id: PermanentId) -> &mut Building {
    sim.land_mut_for_tests()
        .buildings
        .iter_mut()
        .find(|b| b.id == id)
        .expect("the building")
}

fn expansion(b: &Building) -> Expansion {
    civ_grammar::expand(&b.spec, &hut_def().rules).expect("expands")
}

fn group_of(b: &Building, kind: GroupKind) -> u32 {
    expansion(b)
        .groups
        .iter()
        .find(|g| g.kind == kind)
        .map(|g| g.id)
        .expect("a group of the kind")
}

fn loss(sim: &Sim, hut: PermanentId, group: u32) -> f32 {
    building(sim, hut).group(group).expect("in place").loss
}

/// The household's shelter derived again after a test changed its buildings by hand.
fn shelter_again(sim: &mut Sim, household: PermanentId) {
    let (now, land, rules) = (sim.now(), sim.land().clone(), sim.rules().clone());
    sim.people_mut_for_tests().buildings_changed(
        now,
        &land,
        &rules.catalog,
        &rules.people,
        household,
    );
}

fn keeping(sim: &Sim, household: PermanentId) -> civ_agents::person::Keeping {
    sim.people().household(household).expect("it").keeping
}

#[test]
fn repair_progress_crosses_the_boundary_without_changing_component_state() {
    use civ_schema::{flatbuffers, wire};
    let (mut sim, _, hut) = housed(3);
    let group = group_of(building(&sim, hut), GroupKind::Covering);
    let e = expansion(building(&sim, hut));
    let needs = condition::mend_needs(&e, group, 0.6).expect("needs");
    let mut previous_rev = 0;
    for progress in [None, Some(0.25), Some(0.75), None] {
        building_mut(&mut sim, hut).repair = progress.map(|p| civ_land::Repair {
            group,
            share: 0.6,
            work_h: (needs.labour_h * p) as f32,
        });
        let before = building(&sim, hut).clone();
        let bytes = civ_sim::frames::buildings::buildings_response(&sim);
        let response = flatbuffers::root::<wire::Response>(&bytes).expect("decodes");
        let buildings = response.body_as_buildings().expect("buildings");
        let info = buildings
            .buildings()
            .expect("list")
            .iter()
            .find(|b| b.id() == hut.get())
            .expect("hut");
        assert_ne!(
            buildings.rev(),
            previous_rev,
            "work changes the presentation revision"
        );
        previous_rev = buildings.rev();
        assert_eq!(
            info.repair_group(),
            if progress.is_some() { group } else { 0 }
        );
        assert!((f64::from(info.repair_progress()) - progress.unwrap_or(0.0)).abs() < 1e-6);
        assert_eq!(
            info.repair_share(),
            if progress.is_some() { 0.6 } else { 0.0 }
        );
        assert_eq!(info.upkeep().unwrap_or("").is_empty(), progress.is_none());
        assert_eq!(building(&sim, hut), &before, "presentation is read-only");
        assert!(
            info.groups()
                .expect("groups")
                .iter()
                .all(|g| g.state() == wire::GroupState::Sound)
        );
    }
}

#[test]
fn a_stage_finished_puts_its_groups_in_place_and_builders_learn_by_building() {
    let mut sim = world(3);
    let skill = content()
        .catalog
        .skill_index("core:skill/building")
        .expect("the building skill");
    let before: Vec<(PermanentId, f64)> = sim
        .people()
        .people
        .iter()
        .map(|(_, p)| (p.id, p.skill(skill)))
        .collect();
    sim.advance_minutes(120 * 24 * 60).expect("advances");
    let mut stages_done = 0;
    for b in &sim.land().buildings {
        let e = expansion(b);
        let done = usize::from(b.stage);
        stages_done += done;
        // Exactly the groups of the stages finished are in place, each drawn once.
        for g in &e.groups {
            let placed = b.group(g.id);
            assert_eq!(placed.is_some(), g.stage.index() < done, "group {:x}", g.id);
            if let Some(c) = placed {
                assert!((condition::MIN_QUALITY..=1.0).contains(&c.quality), "{c:?}");
                assert!(c.installed >= b.started && c.installed <= sim.now());
            }
        }
        assert_eq!(
            b.condition.len(),
            e.groups.iter().filter(|g| g.stage.index() < done).count()
        );
    }
    assert!(
        stages_done >= 4,
        "homes are under way: {stages_done} stages done"
    );
    // Building is practice: those who built are more skilled, and nobody less.
    let mut learned = 0;
    for (id, was) in before {
        let Some(p) = sim.people().person(id) else {
            continue;
        };
        assert!(
            p.skill(skill) >= was - 1e-6,
            "{id}: {was} then {}",
            p.skill(skill)
        );
        if p.skill(skill) > was + 1e-3 {
            learned += 1;
        }
    }
    assert!(learned > 0, "someone learned by building");
}

#[test]
fn thatch_wears_by_the_month_and_posts_by_the_ground_they_stand_in() {
    let (mut sim, _, hut) = housed(3);
    let b = building(&sim, hut).clone();
    let (covering, posts) = (
        group_of(&b, GroupKind::Covering),
        group_of(&b, GroupKind::Posts),
    );
    assert_eq!(loss(&sim, hut, covering), 0.0);
    let mut days = 0;
    while loss(&sim, hut, covering) == 0.0 {
        sim.advance_minutes(24 * 60).expect("advances");
        days += 1;
        assert!(days <= 32, "a month passes");
    }
    assert!(
        sim.now().date().day <= 2,
        "on the first of the month: {}",
        sim.now().date()
    );
    // As wet as the month just lived was against its usual (ADR-0012 §5).
    let u = &hut_def().upkeep;
    let land = sim.land();
    let lived = land
        .weather
        .months
        .iter()
        .rev()
        .find(|m| i64::from(m.days) == MONTH_LENGTHS[usize::from(m.month)])
        .expect("a whole month lived");
    let rain = (f64::from(lived.precip_mm)
        / land.climatology.month_precip_mm[usize::from(lived.month)])
    .clamp(condition::WET_WEAR.0, condition::WET_WEAR.1);
    let month = u.covering.per_year / 12.0 * rain;
    assert!((f64::from(loss(&sim, hut, covering)) - month).abs() < 1e-6);
    // Posts by the wetness of the habitat the hut stands in, too.
    let rules = sim.rules().clone();
    let (map, land) = (sim.map(), sim.land());
    let cell = civ_agents::population::cell_of(map, build::centre_m(&b.spec));
    let class = land.patches.class[land.patches.of_cell(cell, map.width)];
    let wetness = rules.land.habitats[usize::from(class)].wetness;
    let expected = u.posts.per_year / 12.0 * wetness * rain;
    assert!(
        (f64::from(loss(&sim, hut, posts)) - expected).abs() < 1e-6,
        "{} against {expected}",
        loss(&sim, hut, posts)
    );
    // Roofed timber does not wear under a sound roof.
    let rafters = group_of(&b, GroupKind::RoofFrame);
    assert_eq!(loss(&sim, hut, rafters), 0.0);
}

#[test]
fn a_leaking_roof_keeps_less_and_its_household_mends_it() {
    let (mut sim, household, hut) = housed(3);
    let b = building(&sim, hut).clone();
    let covering = group_of(&b, GroupKind::Covering);
    let dry = keeping(&sim, household).roofed_kg;
    assert!(dry > 0.0);
    // The thatch has lost more than half: well past the share at which it leaks.
    let u = &hut_def().upkeep;
    let lost = 0.6;
    {
        let b = building_mut(&mut sim, hut);
        let c = b
            .condition
            .iter_mut()
            .find(|c| c.group == covering)
            .expect("in place");
        c.loss = lost;
        c.state = GroupState::Symptom;
    }
    shelter_again(&mut sim, household);
    let leak = condition::leak(building(&sim, hut), u);
    let expected = (f64::from(lost) - u.covering.shows_at) / (1.0 - u.covering.shows_at);
    assert!((leak - expected).abs() < 1e-6, "{leak}");
    let wet = keeping(&sim, household).roofed_kg;
    assert!((wet - dry * (1.0 - leak)).abs() < 1e-6, "{wet} of {dry}");
    let words = condition::symptoms(building(&sim, hut), u);
    assert!(words.contains("the thatch leaks"), "{words}");
    // With thatch at hand the household mends what is lost, fitting the work in among the rest
    // (research 11-06 §1.3: repair can wait while a house is lived in), and before the roof is
    // wanted for winter the room under it is dry again.
    let thatch = good("core:good/thatch");
    for (_, h) in sim.people_mut_for_tests().households.iter_mut() {
        if h.id == household {
            h.stores[thatch] += 1_500.0;
        }
    }
    let begun = sim.now();
    let deadline = build::roof_deadline(begun.day_index(), hut_def().roof_by_day);
    let mut started = None;
    let mut observed_mender = false;
    while loss(&sim, hut, covering) >= 0.5 {
        sim.advance_minutes(60).expect("advances");
        if started.is_none() && building(&sim, hut).repair.is_some() {
            started = Some(sim.now());
        }
        if !observed_mender && building(&sim, hut).repair.is_some() {
            for (_, p) in sim.people().people.iter() {
                if p.act.target == civ_agents::Target::Building(hut)
                    && sim.rules().catalog.activities[usize::from(p.act.def)].behavior
                        == civ_agents::Behavior::Build
                    && matches!(
                        p.act.steps.get(usize::from(p.act.step)),
                        Some(civ_agents::Step::Work { .. })
                    )
                {
                    let text = civ_sim::frames::people::doing(&sim, p);
                    assert!(
                        text.contains("mending the covering") && text.contains('%'),
                        "{text}"
                    );
                    observed_mender = true;
                }
            }
        }
        assert!(
            sim.now().day_index() <= deadline,
            "mended before winter: {:?}",
            building(&sim, hut).repair
        );
    }
    let started = started.expect("a repair was under way");
    assert!(observed_mender, "someone works on the leaking roof");
    assert!(
        started.day_index() - begun.day_index() <= 7,
        "begun within the week, on {}",
        started.date()
    );
    let c = *building(&sim, hut).group(covering).expect("in place");
    // What wore while the work went on is still lost.
    assert!(c.loss < 0.05, "{c:?}");
    assert!(c.repaired > begun);
    assert_eq!(c.state, GroupState::Sound);
    assert!(building(&sim, hut).repair.is_none());
    assert!((keeping(&sim, household).roofed_kg - dry).abs() < 1.0);
    let used = sim
        .people()
        .household(household)
        .expect("it")
        .flows
        .get(civ_agents::person::Flow::Built, thatch);
    let roof = condition::mend_needs(&expansion(&b), covering, f64::from(lost)).expect("needs");
    let thatch_slot = hut_def()
        .materials
        .iter()
        .position(|&g| g == thatch)
        .expect("a thatch slot");
    assert!(
        (used - roof.materials_kg[thatch_slot]).abs() < 1.0,
        "{used} kg of thatch for {} kg",
        roof.materials_kg[thatch_slot]
    );
}

#[test]
fn a_ruin_shelters_nothing_and_its_household_builds_anew() {
    let (mut sim, household, hut) = housed(3);
    let posts = group_of(building(&sim, hut), GroupKind::Posts);
    {
        let b = building_mut(&mut sim, hut);
        let c = b
            .condition
            .iter_mut()
            .find(|c| c.group == posts)
            .expect("in place");
        c.loss = 0.999;
        // A month in sodden ground finishes them.
        condition::wear_month(b, &hut_def().upkeep, 10.0, 1.0);
        assert_eq!(b.state, BuildingState::Ruin);
        assert!(!b.roofed());
    }
    shelter_again(&mut sim, household);
    let h = sim.people().household(household).expect("it");
    assert!(!h.sheltered, "a ruin is no roof");
    assert_eq!(
        condition::symptoms(building(&sim, hut), &hut_def().upkeep),
        "a ruin: its posts gave way"
    );
    // It begins a new home, and takes the ruin down once the new roof is on.
    let mut new_home = None;
    for _ in 0..240 {
        sim.advance_minutes(24 * 60).expect("advances");
        new_home = sim
            .land()
            .buildings
            .iter()
            .find(|b| b.household == household && b.id != hut)
            .map(|b| (b.id, b.roofed()));
        if new_home.is_some_and(|(_, roofed)| roofed) {
            break;
        }
    }
    let (id, roofed) = new_home.expect("a new home is begun");
    assert!(roofed, "its roof is on within the season");
    assert!(
        sim.land().buildings.iter().all(|b| b.id != hut),
        "the ruin is gone"
    );
    let h = sim.people().household(household).expect("it");
    assert!(h.sheltered);
    assert_eq!(h.home, build::centre_m(&building(&sim, id).spec));
}

#[test]
fn an_unfinished_ruin_is_replaced_without_finishing_its_abandoned_stages() {
    use civ_sim::persist;
    use commons_persist::{SaveDir, SaveKind};

    let mut sim = world(3);
    // Let a household choose and raise its own frame before its supports fail.
    let mut target = None;
    for _ in 0..60 {
        sim.advance_minutes(24 * 60).expect("advances");
        target = sim
            .land()
            .buildings
            .iter()
            .find(|b| {
                b.spec.program == "core:building/hut"
                    && matches!(b.stage(), Some(Stage::Walls | Stage::Roof))
                    && b.standing()
            })
            .map(|b| (b.household, b.id));
        if target.is_some() {
            break;
        }
    }
    let (household, hut) = target.expect("an agent-designed frame is under construction");
    let posts = group_of(building(&sim, hut), GroupKind::Posts);
    {
        let b = building_mut(&mut sim, hut);
        b.condition
            .iter_mut()
            .find(|c| c.group == posts)
            .expect("posts installed")
            .loss = 0.999;
        condition::wear_month(b, &hut_def().upkeep, 10.0, 1.0);
        assert_eq!(b.state, BuildingState::Ruin);
    }
    shelter_again(&mut sim, household);
    let abandoned = building(&sim, hut).clone();

    // Resume the failed, incomplete project through the real snapshot reader.
    let dir = tempfile::tempdir().expect("temporary saves");
    let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("save directory");
    let first =
        persist::save(&mut sim, &saves, SaveKind::Manual, "unfinished ruin").expect("saves");
    sim = persist::load(&first.path, content()).expect("unfinished ruin loads");
    let second =
        persist::save(&mut sim, &saves, SaveKind::Manual, "loaded ruin").expect("saves again");
    let digests = |chunks: &[commons_persist::ChunkInfo]| {
        chunks
            .iter()
            .map(|c| {
                (
                    c.tag.to_string(),
                    c.index,
                    c.version,
                    c.raw_len,
                    c.raw_digest,
                )
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(digests(&first.chunks), digests(&second.chunks));
    assert_eq!(building(&sim, hut), &abandoned);

    let mut replacement = None;
    for _ in 0..240 {
        sim.advance_minutes(24 * 60)
            .expect("advances after the collapse");
        if let Some(ruin) = sim.land().buildings.iter().find(|b| b.id == hut) {
            assert_eq!(
                ruin.stage, abandoned.stage,
                "a ruin must not complete another stage"
            );
            assert_eq!(
                ruin.work_h, abandoned.work_h,
                "labour must not be spent on the ruin"
            );
            assert_eq!(ruin.state, BuildingState::Ruin);
        }
        replacement = sim
            .land()
            .buildings
            .iter()
            .find(|b| b.household == household && b.id != hut && b.roofed())
            .map(|b| b.id);
        if replacement.is_some() {
            break;
        }
    }
    let home = replacement.expect("the household designs and roofs a replacement");
    assert!(
        sim.land().buildings.iter().all(|b| b.id != hut),
        "the old ruin is cleared when the new roof goes on"
    );
    let h = sim
        .people()
        .household(household)
        .expect("household survives");
    assert!(h.sheltered);
    assert_eq!(h.home, build::centre_m(&building(&sim, home).spec));
}

fn longhouse_def() -> &'static BuildingDef {
    let catalog = &content().catalog;
    &catalog.buildings[catalog
        .building_index("core:building/longhouse")
        .expect("the longhouse")]
}

/// World `seed`'s first household in a finished longhouse of two bays with a loft over each, at
/// its home, holding `grain` kilograms of grain besides what it brought: the household and the
/// longhouse.
fn lofted(seed: u64, grain: f64) -> (Sim, PermanentId, PermanentId) {
    longhouse_with_lofts(seed, grain, 2)
}

fn longhouse_with_lofts(seed: u64, grain: f64, lofts: i32) -> (Sim, PermanentId, PermanentId) {
    let mut sim = world(seed);
    let (household, home) = {
        let (_, h) = sim
            .people()
            .households
            .iter()
            .min_by_key(|(_, h)| h.id)
            .expect("a household");
        (h.id, h.home)
    };
    let shape = Shape::Bays {
        bays: 2,
        storeys: 1,
        lofts,
    };
    let spec = build::design_shape(longhouse_def(), &content().catalog.goods, shape, home, None)
        .expect("a longhouse");
    let house = sim
        .place_building_for_tests(household, spec, Stage::ALL.len() as u8)
        .expect("placed");
    let g = good("core:good/grain");
    for (_, h) in sim.people_mut_for_tests().households.iter_mut() {
        if h.id == household {
            h.stores[g] += grain;
        }
    }
    shelter_again(&mut sim, household);
    (sim, household, house)
}

#[test]
fn loft_assessment_uses_real_stores_knowledge_and_worn_supports_without_granting_space() {
    let (mut sim, household, house) = longhouse_with_lofts(3, 8_000.0, 0);
    let assess = |s: &Sim| {
        s.people().assess_loft(
            s.now(),
            &s.rules().people,
            &s.rules().catalog,
            &s.rules().land,
            s.land(),
            building(s, house),
        )
    };
    assert!(assess(&sim).is_none(), "jointed framing is unknown");
    let who = sim
        .people()
        .household(household)
        .expect("owner")
        .members
        .iter()
        .filter_map(|&id| sim.people().person(id))
        .find(|p| (18.0..=55.0).contains(&p.age_years(sim.now())))
        .expect("adult")
        .id;
    sim.introduce_technique(who, "core:technique/jointed_frame", false)
        .expect("framing");
    let timber = good("core:good/timber");
    let supply = |s: &mut Sim, kg| {
        for (_, h) in s.people_mut_for_tests().households.iter_mut() {
            if h.id == household {
                h.stores[timber] = kg;
            }
        }
    };
    supply(&mut sim, 100.0);
    let before = building(&sim, house).clone();
    let room = keeping(&sim, household);
    let plan = assess(&sim).expect("an option for the framer");
    let cost: f64 = plan.quote.stages.iter().flat_map(|s| &s.materials_kg).sum();
    assert!(cost > 100.0);
    assert_eq!(plan.short_kg, vec![(timber, cost - 100.0)]);
    assert!(!plan.worth_considering());
    assert!(plan.cost_h > plan.quote.stages.iter().map(|s| s.labour_h).sum::<f64>());
    assert!(plan.saved_h > 0.0, "grain has value to this household");
    assert_eq!(plan.newly_sheltered_kg, plan.quote.storage_kg);
    assert!(plan.margin > 1.0, "{}", plan.margin);
    assert_eq!(building(&sim, house), &before);
    assert_eq!(keeping(&sim, household), room);
    supply(&mut sim, cost);
    let funded = assess(&sim).expect("materials in hand");
    assert!(funded.short_kg.is_empty());
    assert_eq!(
        sim.people().household(household).expect("owner").stores[timber],
        cost
    );
    let dir = tempfile::tempdir().expect("saves");
    let saves = commons_persist::SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION)
        .expect("directory");
    let saved = civ_sim::persist::save(
        &mut sim,
        &saves,
        commons_persist::SaveKind::Manual,
        "frame before alteration",
    )
    .expect("save");
    let loaded = civ_sim::persist::load(&saved.path, content()).expect("reload");
    assert_eq!(assess(&loaded), Some(funded));
    let e = civ_grammar::expand(&before.spec, &longhouse_def().rules).expect("house");
    let support = e
        .groups
        .iter()
        .find(|g| g.kind == GroupKind::Posts)
        .expect("posts")
        .id;
    let b = building_mut(&mut sim, house);
    b.condition
        .iter_mut()
        .find(|c| c.group == support)
        .expect("installed")
        .loss = 0.90;
    let weak = assess(&sim).expect("weighed");
    assert!(weak.margin < 1.0);
    assert!(!weak.worth_considering());
    building_mut(&mut sim, house).state = BuildingState::Damaged;
    assert!(assess(&sim).is_none());
}

/// Kilograms of every good household `household` has had spoil.
fn spoiled(sim: &Sim, household: PermanentId) -> f64 {
    let flows = &sim.people().household(household).expect("it").flows;
    (0..content().catalog.goods.len())
        .map(|g| flows.get(Flow::Spoiled, g))
        .sum()
}

#[test]
fn a_full_loft_on_sound_joists_holds_and_on_poor_ones_gives_way() {
    // A full loft on joists made as a fair builder makes them holds: 5 m poles of 15 cm.
    let (mut sim, household, house) = lofted(3, 8_000.0);
    let before = spoiled(&sim, household);
    let loft_room = longhouse_def().shapes.iter().find(|c| {
        c.shape
            == Shape::Bays {
                bays: 2,
                storeys: 1,
                lofts: 2,
            }
    });
    let room = loft_room.expect("the shape").room_kg[civ_grammar::storage::LOFT];
    assert!(room > 3_000.0, "{room} kg in two lofts");
    let joists: Vec<u32> = building(&sim, house)
        .condition
        .iter()
        .filter(|c| GroupKind::of_group(c.group) == Some(GroupKind::LoftJoists))
        .map(|c| c.group)
        .collect();
    assert_eq!(joists.len(), 2);
    sim.advance_minutes(24 * 60).expect("advances");
    let b = building(&sim, house);
    assert!(
        joists
            .iter()
            .all(|&j| b.group(j).expect("in place").state != GroupState::Failed),
        "{:?}",
        b.condition
    );
    let spoiled_anyway = spoiled(&sim, household) - before;
    // Poles a novice chose badly give way under it: the loft's grain spills, part of it lost,
    // the house is damaged, and the chronicle says what fell, under what and why.
    let (mut sim, household, house) = lofted(3, 8_000.0);
    for b in sim.land_mut_for_tests().buildings.iter_mut() {
        if b.id == house {
            for c in &mut b.condition {
                if GroupKind::of_group(c.group) == Some(GroupKind::LoftJoists) {
                    c.quality = 0.2;
                }
            }
        }
    }
    let before = spoiled(&sim, household);
    let roofed_before = keeping(&sim, household).roofed_kg;
    sim.advance_minutes(24 * 60).expect("advances");
    let b = building(&sim, house);
    assert!(
        joists
            .iter()
            .all(|&j| b.group(j).expect("in place").state == GroupState::Failed),
        "{:?}",
        b.condition
    );
    assert_eq!(b.state, BuildingState::Damaged);
    assert!(b.roofed(), "the house keeps its roof");
    // What spilled from the full lofts was lost besides what spoils in a day anyway.
    let lost = spoiled(&sim, household) - before - spoiled_anyway;
    let expected = room * civ_agents::population::SPILLED;
    assert!(
        (lost - expected).abs() < 0.02 * expected,
        "{lost} kg lost, {expected} expected"
    );
    // Its lofts hold nothing now.
    let roofed_after = keeping(&sim, household).roofed_kg;
    assert!(
        (roofed_before - roofed_after - room).abs() < 1.0,
        "{roofed_before} then {roofed_after}"
    );
    let entry = sim
        .people()
        .chronicle
        .iter()
        .rev()
        .find(|e| e.kind == ChronicleKind::BuildingFailed)
        .expect("in the chronicle");
    assert!(
        entry
            .name
            .starts_with("longhouse lost its loft: the joists broke under 3.8 t of "),
        "{}",
        entry.name
    );
    assert!(
        entry.name.ends_with("they were poorly made"),
        "{}",
        entry.name
    );
    // What gave way is rebuilt whole when it is mended.
    let def = longhouse_def();
    let r = condition::repair_of(building(&sim, house), &def.upkeep).expect("a repair");
    assert!(joists.contains(&r.group));
    assert_eq!(r.share, 1.0);
}

#[test]
fn posts_rotted_through_bring_a_hut_down_and_those_it_kills_die_of_its_collapse() {
    let (mut sim, household, hut) = housed(3);
    let posts = group_of(building(&sim, hut), GroupKind::Posts);
    for b in sim.land_mut_for_tests().buildings.iter_mut() {
        if b.id == hut {
            for c in &mut b.condition {
                if c.group == posts {
                    c.loss = 0.9;
                    c.state = GroupState::Symptom;
                }
            }
        }
    }
    sim.advance_minutes(24 * 60).expect("advances");
    let b = building(&sim, hut);
    assert_eq!(b.state, BuildingState::Ruin);
    assert!(!sim.people().household(household).expect("it").sheltered);
    let entry = sim
        .people()
        .chronicle
        .iter()
        .rev()
        .find(|e| e.kind == ChronicleKind::BuildingFailed)
        .expect("in the chronicle")
        .clone();
    assert!(
        entry.name.starts_with("hut fell: its posts gave way"),
        "{}",
        entry.name
    );
    assert!(entry.name.ends_with("they had rotted"), "{}", entry.name);
    // Those it killed, if any, died of its collapse, and the entry names them.
    let dead: Vec<PermanentId> = entry.people.iter().skip(1).copied().collect();
    assert_eq!(dead.len(), entry.number as usize);
    for who in dead {
        let r = &sim.people().records[&who];
        assert!(matches!(r.died, Some((_, Cause::Collapse))), "{r:?}");
    }
}

#[test]
fn the_months_storm_comes_on_one_day_for_every_roof_in_the_world() {
    use civ_agents::population::storm_pa;
    use civ_core::SimTime;
    let sim = world(11);
    let (climate, params) = (&sim.land().climatology, &sim.rules().land.weather);
    let day =
        |year: i64, month: u8, day: u8| SimTime::from_date(year, month, day, 0, 0).expect("a date");
    let mut loads = Vec::new();
    for year in 1..=50 {
        for month in 1..=12u8 {
            // One storm a month from the world's weather (ADR-0012 §5), striking every roof on its
            // day alone, so a roof mended after it does not meet it again.
            let (on, pa) = climate.storm(params, year, usize::from(month) - 1);
            assert!((1..=28).contains(&on), "{on}");
            let length = civ_core::time::MONTH_LENGTHS[usize::from(month) - 1] as u8;
            let struck: Vec<u8> = (1..=length)
                .filter(|&d| storm_pa(climate, params, day(year, month, d)) > 0.0)
                .collect();
            assert_eq!(struck, vec![on]);
            assert_eq!(storm_pa(climate, params, day(year, month, on)), pa);
            loads.push(pa);
        }
    }
    assert!(loads.windows(2).any(|w| w[0] != w[1]));
    loads.sort_by(f64::total_cmp);
    let median = loads[loads.len() / 2];
    assert!((median - 250.0).abs() < 40.0, "{median}");
    assert!(loads.iter().all(|&p| p > 0.0));
    // The same storms over a world made again from its seed: they are its weather's.
    let again = world(11);
    for month in 0..12 {
        assert_eq!(
            again.land().climatology.storm(params, 3, month),
            climate.storm(params, 3, month)
        );
    }
}

#[test]
fn snow_lying_loads_a_roof_and_a_rotten_one_gives_way_under_it() {
    use civ_agents::population::snow_on_roof_pa;
    let (mut sim, _household, hut) = housed(3);
    let b = building(&sim, hut).clone();
    let e = expansion(&b);
    let (x, y) = build::centre_m(&b.spec);
    let z = civ_land::height_at(sim.map(), x, y);
    let params = sim.rules().land.weather.clone();
    // No snow lies on it in the season the world begins.
    assert_eq!(snow_on_roof_pa(&sim.land().weather, &params, z, &e), 0.0);
    // Snow lying presses its water's weight on the roof's plan, less the more steeply pitched it
    // is (a hut's 45-55°: about a third of it or less).
    let deep = 400.0;
    let mut w = sim.land().weather.clone();
    w.snow_mm.iter_mut().for_each(|s| *s = deep);
    let pa = snow_on_roof_pa(&w, &params, z, &e);
    let ground = deep as f64 * structure::G;
    assert!(pa > 0.0 && pa < 0.45 * ground, "{pa} of {ground}");
    // Rafters rotted through give way under it, and the chronicle says so.
    let rafters = group_of(&b, GroupKind::RoofFrame);
    for b in sim.land_mut_for_tests().buildings.iter_mut() {
        if b.id == hut {
            for c in &mut b.condition {
                if c.group == rafters {
                    c.loss = 0.8;
                    c.state = GroupState::Symptom;
                }
            }
        }
    }
    sim.land_mut_for_tests()
        .weather
        .snow_mm
        .iter_mut()
        .for_each(|s| *s = 3_000.0);
    sim.advance_minutes(24 * 60).expect("advances");
    let entry = sim
        .people()
        .chronicle
        .iter()
        .rev()
        .find(|e| e.kind == ChronicleKind::BuildingFailed)
        .expect("in the chronicle")
        .clone();
    assert!(entry.name.contains(" under snow"), "{}", entry.name);
    assert!(entry.name.ends_with("they had rotted"), "{}", entry.name);
}

#[test]
fn a_loft_that_gives_way_makes_its_settlement_build_frames_stronger_for_a_while() {
    use civ_grammar::frame_params as fp;
    let catalog = &content().catalog;
    let def = longhouse_def();
    let shape = Shape::Bays {
        bays: 2,
        storeys: 1,
        lofts: 2,
    };
    let sized = |caution: f64| {
        let spec = build::design_cautious(
            def,
            &catalog.goods,
            shape,
            (0.0, 0.0),
            None,
            caution,
            None,
            None,
        )
        .expect("a longhouse");
        (spec.params[fp::JOIST_CM], spec.params[fp::POST_CM])
    };
    // Builders who have seen nothing fail build as usual; twice as cautious, joists of 19 cm
    // (15 x 2^(1/3): bending strength goes as d^3) and posts of 18 (15 x 2^(1/4): buckling goes
    // as d^4); never past what the program allows.
    assert_eq!(sized(1.0), (15, 15));
    assert_eq!(sized(2.0), (19, 18));
    assert_eq!(sized(100.0), (25, 30));
    assert_eq!(
        build::design_shape(def, &catalog.goods, shape, (0.0, 0.0), None),
        build::design_cautious(
            def,
            &catalog.goods,
            shape,
            (0.0, 0.0),
            None,
            1.0,
            None,
            None
        )
    );

    // A loft on poles a novice chose badly gives way under a full load...
    let (mut sim, household, house) = lofted(3, 8_000.0);
    for b in sim.land_mut_for_tests().buildings.iter_mut() {
        if b.id == house {
            for c in &mut b.condition {
                if GroupKind::of_group(c.group) == Some(GroupKind::LoftJoists) {
                    c.quality = 0.2;
                }
            }
        }
    }
    let settlement = sim.people().household(household).and_then(|h| h.settlement);
    assert!(settlement.is_some(), "the household lives in a settlement");
    let p = sim.rules().people.build.caution;
    let caution = |sim: &Sim| {
        sim.people()
            .caution(settlement, def.technique, sim.now(), &p)
    };
    assert_eq!(caution(&sim), 1.0);
    sim.advance_minutes(24 * 60).expect("advances");
    assert_eq!(building(&sim, house).state, BuildingState::Damaged);
    // ...and the settlement builds its next longhouse's joists and posts stronger: one failure
    // among fewer than ten building-years is a rate of 0.1 a year or more, ten times the half
    // rate, so caution is nine tenths of the way to its most.
    let after = caution(&sim);
    assert!(after > 1.9 && after < 2.0, "{after}");
    let (joist, post) = sized(after);
    assert!(joist >= 19 && post >= 18, "{joist} and {post} cm");
    let trust = *sim
        .people()
        .trust
        .iter()
        .find(|t| Some(t.settlement) == settlement)
        .expect("remembered");
    assert!(trust.failures >= 1.0, "{trust:?}");
    // Each month every standing building of the technique adds a month of standing; years
    // without failures bring caution back toward 1 (the half-life is the profile's).
    let to_month = {
        let d = sim.now().date();
        let length = civ_core::time::MONTH_LENGTHS[usize::from(d.month) - 1];
        (length - i64::from(d.day) + 2) * 24 * 60
    };
    sim.advance_minutes(to_month).expect("advances");
    let later = sim
        .people()
        .trust
        .iter()
        .find(|t| Some(t.settlement) == settlement)
        .copied()
        .expect("remembered");
    assert!(later.years > 0.0, "{later:?}");
    let years_on = later.caution(
        sim.now()
            .plus_minutes(16 * civ_core::time::MINUTES_PER_YEAR),
        &p,
    );
    assert!(years_on < after, "{years_on} after {after}");
}

#[test]
fn worn_daub_is_renewed_with_earth_dug_beside_the_hut() {
    use civ_land::earth::EarthKind;
    let (mut sim, household, hut) = housed(3);
    let b = building(&sim, hut).clone();
    let infill = group_of(&b, GroupKind::Infill);
    let daub = expansion(&b)
        .groups
        .iter()
        .find(|g| g.id == infill)
        .expect("the walls")
        .daub_m3();
    assert!(daub > 1.0, "{daub}");
    // Placed whole, as by a test: it has no daub pit yet.
    let pit_of = |sim: &Sim| {
        sim.land()
            .earthworks
            .iter()
            .find(|w| w.kind == EarthKind::Pit && w.plot == Some(b.plot))
            .copied()
    };
    assert!(pit_of(&sim).is_none());
    // Its walls have lost more than half their daub; with wattle rods at hand they are mended.
    let lost = 0.6;
    {
        let b = building_mut(&mut sim, hut);
        let c = b
            .condition
            .iter_mut()
            .find(|c| c.group == infill)
            .expect("in place");
        c.loss = lost;
        c.state = GroupState::Symptom;
    }
    let timber = good("core:good/timber");
    for (_, h) in sim.people_mut_for_tests().households.iter_mut() {
        if h.id == household {
            h.stores[timber] += 500.0;
        }
    }
    // Upkeep is wanted by the roof deadline in September, so spring's fieldwork comes first:
    // across sixty worlds the walls were mended in 32 to 66 days, most near day 50.
    for _ in 0..120 {
        sim.advance_minutes(24 * 60).expect("advances");
        if loss(&sim, hut, infill) < 0.05 {
            break;
        }
    }
    assert!(loss(&sim, hut, infill) < 0.05, "mended");
    // The daub renewed was dug from a pit begun beside it: what was lost of the walls' earth.
    let pit = pit_of(&sim).expect("a daub pit");
    assert_eq!(pit.deposit, None);
    let dug = f64::from(pit.cut_m3);
    assert!(
        dug >= daub * f64::from(lost) * 0.99 && dug <= daub * 0.7,
        "{dug} m³ of the walls' {daub}"
    );
}
