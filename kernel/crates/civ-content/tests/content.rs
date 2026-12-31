//! The real `content/` directory must load cleanly; each diagnostic code has a fixture that
//! triggers it; fingerprints respond to meaning, not formatting.

use std::path::{Path, PathBuf};

use civ_agents::effects::{Per, Target, Verb};
use civ_agents::params::{BeastYield, Behavior, GoodUse};
use civ_content::reach::beyond_finding;
use civ_content::{ContentRegistry, LoadReport, load};

fn repo_content() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../content")
}

/// The river valley preset with LF line endings, so the edits below match on any checkout (Git for
/// Windows checks text out with CRLF by default).
fn real_preset() -> String {
    std::fs::read_to_string(repo_content().join("core/worldgen/river_valley.toml"))
        .expect("the river valley preset exists")
        .replace("\r\n", "\n")
}

/// A file of the real core pack, with LF line endings.
fn real(path: &str) -> String {
    std::fs::read_to_string(repo_content().join("core").join(path))
        .unwrap_or_else(|e| panic!("{path}: {e}"))
        .replace("\r\n", "\n")
}

/// The real people, land, names, activity, good, crop, building, recipe, skill, regime, technique,
/// well, disease and vehicle files
/// (`(path in the pack, body)`), which every world needs; fixtures add presets and override files.
fn people_files() -> Vec<(String, String)> {
    let mut out = Vec::new();
    for dir in [
        "people",
        "land",
        "names",
        "activity",
        "good",
        "crop",
        "building",
        "recipe",
        "skill",
        "regime",
        "technique",
        // The well system names the well-digging technique, which nothing else gates.
        "well",
        // Cholera names fluid replacement as a treatment, which nothing else gates.
        "disease",
        // The handcart names wheels on an axle, which nothing else gates.
        "vehicle",
    ] {
        let mut paths: Vec<_> = std::fs::read_dir(repo_content().join("core").join(dir))
            .expect("real content directory")
            .map(|e| e.expect("entry").path())
            .collect();
        paths.sort();
        for path in paths {
            let name = path
                .file_name()
                .expect("name")
                .to_string_lossy()
                .into_owned();
            let rel = format!("{dir}/{name}");
            out.push((rel.clone(), real(&rel)));
        }
    }
    // The plan law names laying out by cord and stake, which nothing else gates; without the
    // values it bears on, which these fixtures leave out.
    let plan = real("policy/yours_to_plan_the_ground.toml");
    let plan = plan.split("\n[bears]").next().unwrap_or(&plan).to_owned();
    out.push(("policy/yours_to_plan_the_ground.toml".to_owned(), plan));
    out
}

const PACK: &str = r#"
id = "core"
name = "Core"
version = "0.1.0"
content_schema = 1
kernel_content_api = {api}
"#;

/// The manifest of a pack this build reads.
fn pack() -> String {
    PACK.replace("{api}", &civ_content::KERNEL_CONTENT_API.to_string())
}

/// Writes a pack named `core` containing exactly the given files and loads it.
fn load_files(files: &[(&str, &str)]) -> LoadReport {
    let dir = tempfile::tempdir().expect("tempdir");
    let core = dir.path().join("core");
    std::fs::create_dir_all(core.join("worldgen")).expect("mkdir");
    std::fs::write(core.join("pack.toml"), pack()).expect("write pack");
    for (path, body) in files {
        let full = core.join(path);
        std::fs::create_dir_all(full.parent().expect("parent")).expect("mkdir");
        std::fs::write(full, body).expect("write");
    }
    load(dir.path())
}

/// Like [`load_files`], with the real people, land, names, activities and goods underneath: the given
/// files are added, replacing a real file at the same path.
fn load_fixture(files: &[(&str, &str)]) -> LoadReport {
    let base = people_files();
    let mut all: Vec<(&str, &str)> = base
        .iter()
        .filter(|(path, _)| files.iter().all(|(p, _)| p != path))
        .map(|(p, b)| (p.as_str(), b.as_str()))
        .collect();
    all.extend_from_slice(files);
    load_files(&all)
}

fn codes(report: &LoadReport) -> Vec<&'static str> {
    report.diagnostics.iter().map(|d| d.code).collect()
}

fn registry(report: LoadReport) -> ContentRegistry {
    let diagnostics = report
        .diagnostics
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>();
    report
        .registry
        .unwrap_or_else(|| panic!("content failed: {diagnostics:#?}"))
}

#[test]
fn the_repository_content_is_clean() {
    let report = load(&repo_content());
    assert!(
        report.diagnostics.is_empty(),
        "{:#?}",
        report
            .diagnostics
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
    );
    let reg = registry(report);
    assert_eq!(reg.default_preset().id, "core:worldgen/river_valley");
    assert!(reg.preset("core:worldgen/ria_coast").is_some());
    // Two packs since slice B02: what lies past the core's vocabulary has one of its own (the
    // owner's direction of 2026-12-23, docs/briefs/breadth-first.md §8, decision 10).
    let packs: Vec<&str> = reg.packs.iter().map(|p| p.id.as_str()).collect();
    assert_eq!(packs, ["core", "later"]);
    assert_eq!(reg.people.id, "core:people/early_farmers");
    assert!(!reg.people.params.names.female.is_empty(), "names resolved");
    assert_eq!(reg.land.id, "core:land/temperate_valley");
    let ids: Vec<&str> = reg
        .catalog
        .activities
        .iter()
        .map(|a| a.id.as_str())
        .collect();
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    assert_eq!(ids, sorted, "activities are in id order");
    for (activity, resource, good) in [
        ("gather_plants", "wild_plants", "core:good/wild_plant_food"),
        ("hunt", "game", "core:good/meat"),
        ("fish", "fish", "core:good/fish"),
        ("gather_wood", "deadwood", "core:good/firewood"),
    ] {
        let def = &reg.catalog.activities[reg
            .catalog
            .index_of(&format!("core:activity/{activity}"))
            .expect("the activity exists")];
        let r = def.resource.expect("gathering names a resource");
        let res = &reg.land.params.resources[r];
        assert_eq!(res.id, resource);
        assert_eq!(
            reg.catalog.goods[res.good].id, good,
            "{resource} yields {good}"
        );
    }
    let goods: Vec<&str> = reg.catalog.goods.iter().map(|g| g.id.as_str()).collect();
    let mut sorted = goods.clone();
    sorted.sort_unstable();
    assert_eq!(goods, sorted, "goods are in id order");
    assert_eq!(
        reg.catalog.goods[reg.people.params.band.provisions_good].id,
        "core:good/provisions"
    );
    // Today's work is gated by the founders' techniques (ADR-0008 §1), which every founder knows.
    let c = &reg.catalog;
    let emmer = c
        .technique_index("core:technique/emmer_growing")
        .expect("growing emmer");
    // Field work needs growing emmer, except dunging, which needs manuring (M3c slice V).
    let manuring = c
        .technique_index("core:technique/manuring")
        .expect("manuring");
    for a in c.activities.iter().filter(|a| a.task.is_some()) {
        let needs = if a.id == "core:activity/manure_field" {
            manuring
        } else {
            emmer
        };
        assert_eq!(
            c.technique_of(a),
            Some(needs),
            "{} needs its technique",
            a.id
        );
    }
    // A midden returns to the fields part of the nitrogen its people's grain took off them,
    // never more (research 03-04 §5.5: no nutrient-creating manure loops): a person's share of
    // the heap holds less than the grain they would eat in a year if it were all their food.
    let people = &reg.people.params;
    let crop = &c.crops[people.farm.crop];
    let grain_kg = people.household.daily_kcal_per_person * 365.0 / c.goods[crop.good].kcal_per_kg;
    assert!(
        people.midden.n_kg_per_person_year < grain_kg * crop.grain_n,
        "a midden's {} kg of nitrogen a person against {} kg in a year's grain",
        people.midden.n_kg_per_person_year,
        grain_kg * crop.grain_n
    );
    let grind = &c.activities[c.index_of("core:activity/grind_grain").expect("grinding")];
    assert_eq!(
        c.technique_of(grind).map(|t| c.techniques[t].id.as_str()),
        Some("core:technique/quern_grinding"),
        "a make activity needs its recipe's technique"
    );
    let hut = &c.buildings[c.building_index("core:building/hut").expect("the hut")];
    assert_eq!(
        hut.technique.map(|t| c.techniques[t].id.as_str()),
        Some("core:technique/roundhouse")
    );
    assert_eq!(
        c.work_age(emmer),
        Some(7.0),
        "children tend crops from seven"
    );
    let roundhouse = c
        .technique_index("core:technique/roundhouse")
        .expect("roundhouse");
    assert_eq!(c.work_age(roundhouse), Some(12.0), "building, from twelve");
    // Founders bring today's work, pottery and the oven among it; drying and the rotary quern are
    // found or brought in.
    let founders: Vec<&str> = reg
        .people
        .params
        .knowledge
        .founders
        .iter()
        .map(|&(t, _)| c.techniques[t].id.as_str())
        .collect();
    assert_eq!(founders.len(), 15);
    assert!(founders.contains(&"core:technique/pottery"));
    assert!(founders.contains(&"core:technique/oven_baking"));
    assert!(founders.contains(&"core:technique/manuring"));
    assert!(founders.contains(&"core:technique/well_digging"));
    assert!(founders.contains(&"core:technique/rubble_walling"));
    assert!(founders.contains(&"core:technique/mud_brick"));
    // Laying out by cord and stake, by a few founders (M8c slice CT).
    assert!(founders.contains(&"core:technique/laying_out"));
    // The timber-lined well (M6a slice AY, step three): its diggers need well digging.
    let well = &c.wells[c.well_index("core:well/timber_lined").expect("the well")];
    assert_eq!(
        well.technique.map(|t| c.techniques[t].id.as_str()),
        Some("core:technique/well_digging")
    );
    assert!(well.radius_m < well.dig_radius_m);
    for later in ["core:technique/drying", "core:technique/rotary_quern"] {
        assert!(!founders.contains(&later), "{later}");
    }
    // Every craft is learnt in upbringing; letters and reckoning are only taught (M10c slice EC).
    let letters = [
        "core:technique/reckoning",
        "core:technique/reading",
        "core:technique/writing",
    ];
    assert!(
        c.techniques
            .iter()
            .all(|t| t.upbringing != letters.contains(&t.id.as_str()))
    );
    // Drying answers food lost to spoiling; the rotary quern needs both shaping crafts.
    let drying = &c.techniques[c.technique_index("core:technique/drying").expect("drying")];
    assert_eq!(drying.answers_spoilage.len(), 2);
    let rotary = &c.techniques[c
        .technique_index("core:technique/rotary_quern")
        .expect("rotary quern")];
    assert_eq!(rotary.requires.len(), 1);
    assert_eq!(rotary.requires[0].len(), 2);
}

/// Every recipe of the core pack is made by some work (M11d, fourth part: the telegraph
/// instrument's and the gas engine's had none, so neither was ever built, however wanted).
#[test]
fn every_core_recipe_is_worked_by_an_activity() {
    let reg = registry(load(&repo_content()));
    let catalog = &reg.catalog;
    let unworked: Vec<&str> = catalog
        .recipes
        .iter()
        .enumerate()
        .filter(|&(r, _)| !catalog.activities.iter().any(|a| a.recipe == Some(r)))
        .map(|(_, d)| d.id.as_str())
        .collect();
    assert!(unworked.is_empty(), "no work makes {unworked:?}");
}

/// Recipes that somebody of no skill cannot make any of in a day, each with the skill it takes and
/// why. None today: add one only where the craft really shuts a beginner out.
const BEYOND_A_BEGINNER: [(&str, f64, &str); 0] = [];

/// What a grown person of skill `level` makes by recipe `r` in the longest session an activity
/// gives it, with all it takes at hand: units of it.
fn in_a_session(catalog: &civ_agents::params::Catalog, r: usize, level: f64) -> f64 {
    let recipe = &catalog.recipes[r];
    let pace = recipe.skill.map_or(1.0, |k| {
        civ_agents::params::interpolate(&catalog.skills[k].speed, level)
    });
    catalog
        .activities
        .iter()
        .filter(|a| a.recipe == Some(r))
        .map(|a| civ_agents::make::units_in(recipe, f64::from(a.max_minutes), pace * a.rate))
        .fold(0.0, f64::max)
}

#[test]
fn every_worked_recipe_can_be_begun_by_somebody_of_no_skill() {
    let reg = registry(load(&repo_content()));
    let catalog = &reg.catalog;
    let mut beyond = Vec::new();
    for (r, d) in catalog.recipes.iter().enumerate() {
        let listed = BEYOND_A_BEGINNER.iter().find(|(id, ..)| *id == d.id);
        let made = in_a_session(catalog, r, listed.map_or(0.0, |&(_, level, _)| level));
        // The least a household makes a session of (`best_make`): a machine is made over many.
        if made <= 1e-6 {
            beyond.push(format!("{} ({made:.6} units in a session)", d.id));
        }
        if let Some((id, _, why)) = listed {
            assert!(!why.is_empty(), "{id} is beyond a beginner for a reason");
            assert_eq!(
                in_a_session(catalog, r, 0.0),
                0.0,
                "{id} need not be listed"
            );
        }
    }
    assert!(
        beyond.is_empty(),
        "nobody unskilled makes any of {beyond:?}"
    );
}

/// The hours a tonne and the wood a kilogram of brick, tile and quicklime take in anybody's day at
/// it stay inside the research's priors (07-05 §2.3), and so do the hours of a full kiln.
#[test]
fn a_firing_takes_the_hours_and_the_wood_the_research_gives() {
    let reg = registry(load(&repo_content()));
    let catalog = &reg.catalog;
    let (brick, lime) = (((10.0, 80.0), (0.2, 1.0)), ((10.0, 60.0), (1.0, 5.0)));
    for (id, (hours, wood)) in [
        ("core:recipe/fire_bricks", brick),
        ("core:recipe/fire_bricks_with_ash", brick),
        // No figures of its own: the brick's.
        ("core:recipe/fire_tiles", brick),
        ("core:recipe/burn_lime", lime),
    ] {
        let r = catalog
            .recipes
            .iter()
            .position(|d| d.id == id)
            .unwrap_or_else(|| panic!("{id}"));
        let d = &catalog.recipes[r];
        let speeds = &catalog.skills[d.skill.expect("a craft")].speed;
        let kg = |units: f64| units * d.outputs[0].1;
        let hours_a_tonne = |units: f64, level: f64| {
            let pace = civ_agents::params::interpolate(speeds, level);
            civ_agents::make::minutes_for(d, units, pace) / 60.0 / (kg(units) / 1000.0)
        };
        let within = |x: f64, (least, most): (f64, f64)| (least..=most).contains(&x);
        for level in [0.0, 0.5, 1.0] {
            let units = in_a_session(catalog, r, level);
            let (h, w) = (
                hours_a_tonne(units, level),
                d.session_inputs[0].1 / kg(units),
            );
            eprintln!(
                "{id} at skill {level}: {:.0} kg in a day, {h:.1} h a tonne, {w:.2} kg of wood a kg",
                kg(units)
            );
            assert!(within(h, hours), "{id} at {level}: {h} h a tonne");
            assert!(within(w, wood), "{id} at {level}: {w} kg of wood a kg");
        }
        let full = hours_a_tonne(d.max_units, 0.5);
        assert!(within(full, hours), "{id}: {full} h a tonne of a full kiln");
    }
}

#[test]
fn unknown_fields_are_errors_with_a_line() {
    let body = real_preset().replace("[uplift]", "[uplift]\nuplfit_mm_per_yr = 1.0");
    let report = load_fixture(&[("worldgen/river_valley.toml", &body)]);
    assert_eq!(codes(&report), vec!["E1001", "E3003"]);
    assert!(report.diagnostics[0].line.is_some());
    assert!(report.registry.is_none());
}

#[test]
fn missing_fields_are_errors() {
    let body = real_preset().replace("talus_slope = 0.85\n", "");
    let report = load_fixture(&[("worldgen/river_valley.toml", &body)]);
    assert!(codes(&report).contains(&"E1001"));
}

#[test]
fn malformed_ids_are_rejected() {
    let body = real_preset().replace("core:worldgen/river_valley", "core/river_valley");
    assert!(codes(&load_fixture(&[("worldgen/river_valley.toml", &body)])).contains(&"E2001"));
}

#[test]
fn ids_must_match_pack_kind_and_path() {
    let wrong_pack =
        real_preset().replace("core:worldgen/river_valley", "other:worldgen/river_valley");
    assert!(
        codes(&load_fixture(&[(
            "worldgen/river_valley.toml",
            &wrong_pack
        )]))
        .contains(&"E2002")
    );

    let wrong_kind =
        real_preset().replace("core:worldgen/river_valley", "core:terrain/river_valley");
    let report = load_fixture(&[("terrain/river_valley.toml", &wrong_kind)]);
    assert!(codes(&report).contains(&"E2003"));

    let report = load_fixture(&[("worldgen/elsewhere.toml", &real_preset())]);
    assert!(codes(&report).contains(&"E2004"));
}

#[test]
fn duplicate_ids_are_rejected() {
    let body = real_preset();
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &body),
        ("worldgen/sub/river_valley.toml", &body),
    ]);
    assert!(codes(&report).contains(&"E2005"));
}

#[test]
fn out_of_range_values_are_rejected() {
    let body = real_preset().replace("outlet_edges = 1 ", "outlet_edges = 5 ");
    let report = load_fixture(&[("worldgen/river_valley.toml", &body)]);
    assert_eq!(codes(&report), vec!["E3001"]);
    assert!(report.diagnostics[0].message.contains("outlet_edges"));
}

#[test]
fn wells_check_their_numbers_and_need_their_lining_inside_their_shaft() {
    let real_well = real("well/timber_lined.toml");
    for (body, needle) in [
        (
            real_well.replace("max_depth_m = 10.0", "max_depth_m = 200.0"),
            "max_depth_m",
        ),
        (
            real_well.replace("lift_min_per_m = 0.15", "lift_min_per_m = -1.0"),
            "lift_min_per_m",
        ),
        (
            real_well.replace("radius_m = 0.6", "radius_m = 0.9"),
            "the lining is inside",
        ),
    ] {
        let report = load_fixture(&[
            ("worldgen/river_valley.toml", &real_preset()),
            ("well/timber_lined.toml", &body),
        ]);
        assert_eq!(codes(&report), vec!["E3001"], "{needle}");
        assert!(
            report.diagnostics[0].message.contains(needle),
            "{needle}: {}",
            report.diagnostics[0].message
        );
    }
}

#[test]
fn a_fuel_says_what_it_gives_burned() {
    // M10a slice DP (content API 158): a fuel carries its heat and smoke, in range, and (content
    // API 209, ADR-0038 §2) an ash share in range.
    let real_wood = real("good/firewood.toml");
    // The whole `[fuel]` table, which ends the file.
    let without_fuel = real_wood
        .find("[fuel]")
        .map_or(real_wood.clone(), |at| real_wood[..at].to_owned());
    for (body, needle) in [
        (
            real_wood.replace("mj_per_kg = 15.6", "mj_per_kg = 0.2"),
            "fuel.mj_per_kg",
        ),
        (
            real_wood.replace("smoke = 1.0", "smoke = -1.0"),
            "fuel.smoke",
        ),
        (
            real_wood.replace("ash_share = 0.005", "ash_share = 0.9"),
            "fuel.ash_share",
        ),
        (without_fuel, "a `[fuel]` table"),
    ] {
        assert_ne!(body, real_wood, "{needle}: the fixture changed nothing");
        let report = load_fixture(&[
            ("worldgen/river_valley.toml", &real_preset()),
            ("good/firewood.toml", &body),
        ]);
        assert_eq!(codes(&report), vec!["E3001"], "{needle}");
        assert!(
            report.diagnostics[0].message.contains(needle),
            "{needle}: {}",
            report.diagnostics[0].message
        );
    }
}

#[test]
fn a_machine_says_the_crew_it_wants() {
    // M10a slice DT (content API 164): a fixed tool may ask for more than one hand at it; a tool
    // carried about may not, and a crew is 1 to 20.
    let kiln = real("good/kiln.toml").replace("fixed = true", "fixed = true\ncrew = 2");
    let fine = load_fixture(&[
        ("worldgen/river_valley.toml", &real_preset()),
        ("good/kiln.toml", &kiln),
    ]);
    assert!(fine.diagnostics.is_empty(), "{:?}", fine.diagnostics);
    let axe = real("good/axe.toml").replace("fixed = false", "fixed = false\ncrew = 2");
    for (path, body, needle) in [
        ("good/axe.toml", axe, "only a fixed tool needs a crew"),
        (
            "good/kiln.toml",
            kiln.replace("crew = 2", "crew = 0"),
            "tool.crew",
        ),
        (
            "good/kiln.toml",
            kiln.replace("crew = 2", "crew = 21"),
            "tool.crew",
        ),
    ] {
        let report = load_fixture(&[
            ("worldgen/river_valley.toml", &real_preset()),
            (path, &body),
        ]);
        assert_eq!(codes(&report), vec!["E3001"], "{needle}");
        assert!(
            report.diagnostics[0].message.contains(needle),
            "{needle}: {}",
            report.diagnostics[0].message
        );
    }
}

#[test]
fn a_wheel_says_the_power_it_delivers_and_a_recipe_the_power_it_takes() {
    // M10a slice DR (content API 160): a fixed tool may carry a `[power]` table, in range; a
    // recipe may take kilowatt-hours a unit.
    let wheel = format!(
        "{}\n[power]\nsource = \"water\"\nrated_kw = 3.0\nefficiency = 0.5\n",
        real("good/kiln.toml")
    );
    let fine = load_fixture(&[
        ("worldgen/river_valley.toml", &real_preset()),
        ("good/kiln.toml", &wheel),
    ]);
    assert!(fine.diagnostics.is_empty(), "{:?}", fine.diagnostics);
    let axe = format!(
        "{}\n[power]\nsource = \"water\"\nrated_kw = 3.0\nefficiency = 0.5\n",
        real("good/axe.toml")
    );
    let recipe = real("recipe/grind_grain_rotary.toml");
    for (path, body, needle) in [
        (
            "good/kiln.toml",
            wheel.replace("source = \"water\"", "source = \"steam\""),
            "power.source",
        ),
        (
            "good/kiln.toml",
            wheel.replace("rated_kw = 3.0", "rated_kw = 0.0"),
            "power.rated_kw",
        ),
        (
            "good/kiln.toml",
            wheel.replace("efficiency = 0.5", "efficiency = 1.5"),
            "power.efficiency",
        ),
        ("good/axe.toml", axe.clone(), "only a fixed tool"),
        (
            "recipe/grind_grain_rotary.toml",
            format!("{recipe}\nkwh_per_unit = -1.0\n"),
            "kwh_per_unit",
        ),
    ] {
        let report = load_fixture(&[
            ("worldgen/river_valley.toml", &real_preset()),
            (path, &body),
        ]);
        assert_eq!(codes(&report), vec!["E3001"], "{needle}");
        assert!(
            report.diagnostics[0].message.contains(needle),
            "{needle}: {}",
            report.diagnostics[0].message
        );
    }
}

#[test]
fn a_drive_may_take_the_sky_or_current_and_be_as_large_as_a_power_station() {
    // Slice B17 (content API 249): two more sources, the sky's with the share of its rating a day
    // gives it, and ratings above a thousand kilowatts.
    let with = |power: &str| format!("{}\n[power]\n{power}\n", real("good/kiln.toml"));
    let load = |power: &str| {
        load_fixture(&[
            ("worldgen/river_valley.toml", &real_preset()),
            ("good/kiln.toml", &with(power)),
        ])
    };
    for fine in [
        "source = \"sky\"\nrated_kw = 5.0\nefficiency = 0.3\nshare = 0.25",
        "source = \"current\"\nrated_kw = 5.0\nefficiency = 0.8",
        "source = \"shaft\"\nrated_kw = 500000.0\nefficiency = 0.98",
    ] {
        let report = load(fine);
        assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
    }
    for (wrong, needle) in [
        (
            "source = \"sky\"\nrated_kw = 5.0\nefficiency = 0.3",
            "set `power.share`",
        ),
        (
            "source = \"sky\"\nrated_kw = 5.0\nefficiency = 0.3\nshare = 1.5",
            "`power.share` must be",
        ),
        (
            "source = \"current\"\nrated_kw = 5.0\nefficiency = 0.8\nshare = 0.5",
            "only a drive of the sky's",
        ),
        (
            "source = \"current\"\nrated_kw = 5.0\nefficiency = 1.1",
            "power.efficiency",
        ),
        (
            "source = \"shaft\"\nrated_kw = 20000000.0\nefficiency = 0.98",
            "power.rated_kw",
        ),
    ] {
        let report = load(wrong);
        assert_eq!(codes(&report), vec!["E3001"], "{needle}");
        assert!(
            report.diagnostics[0].message.contains(needle),
            "{needle}: {}",
            report.diagnostics[0].message
        );
    }
}

#[test]
fn a_dynamo_is_driven_by_a_shaft() {
    // M11a, first part (content API 201; ADR-0036 §2): `shaft` is a power source, and the core's
    // dynamo is a fixed tool turned by one, under a technique people at work in iron can find.
    let dynamo = format!(
        "{}\n[power]\nsource = \"shaft\"\nrated_kw = 10.0\nefficiency = 0.8\n",
        real("good/kiln.toml")
    );
    let fine = load_fixture(&[
        ("worldgen/river_valley.toml", &real_preset()),
        ("good/kiln.toml", &dynamo),
    ]);
    assert!(fine.diagnostics.is_empty(), "{:?}", fine.diagnostics);
    let root = civ_content::find_content_root(std::path::Path::new(env!("CARGO_MANIFEST_DIR")))
        .expect("content root");
    let catalog = civ_content::load(&root).registry.expect("loads").catalog;
    let g = catalog
        .goods
        .iter()
        .find(|g| g.id == "core:good/dynamo")
        .expect("the dynamo");
    let power = g.power.expect("powered");
    assert_eq!(power.source, civ_agents::params::PowerSource::Shaft);
    assert!(g.tool.as_ref().is_some_and(|t| t.fixed));
    let t = catalog
        .technique_index("core:technique/dynamo")
        .expect("the technique");
    let forging = catalog
        .activities
        .iter()
        .position(|a| a.id == "core:activity/forge_bar")
        .expect("forging bar");
    assert!(
        catalog.techniques[t].tried_in.contains(&forging),
        "a smith at the forge can find it"
    );
}

#[test]
fn diseases_check_their_numbers_and_routes() {
    let real_cholera = real("disease/cholera.toml");
    let fine = load_fixture(&[
        ("worldgen/river_valley.toml", &real_preset()),
        ("disease/cholera.toml", &real_cholera),
    ]);
    assert!(codes(&fine).is_empty(), "{:?}", codes(&fine));
    for (body, needle) in [
        (
            real_cholera.replace("symptomatic = 0.25", "symptomatic = 1.5"),
            "symptomatic",
        ),
        (
            real_cholera.replace("routes = [\"water\", \"household\"]", "routes = [\"air\"]"),
            "unknown route `air`",
        ),
        (
            real_cholera.replace(
                "immunity_years = [3.0, 10.0]",
                "immunity_years = [10.0, 3.0]",
            ),
            "immunity_years",
        ),
        (
            real_cholera.replace(
                "severe_by_age = [[0, 0.4], [80, 0.4]]",
                "severe_by_age = [[80, 0.4], [0, 0.4]]",
            ),
            "ages must rise",
        ),
        (
            real_cholera.replace(
                "incubation_days = [1.5, 1.0]",
                "incubation_days = [0.0, 1.0]",
            ),
            "incubation_days",
        ),
        (
            real_cholera.replace("decay_per_day = 0.13", "decay_per_day = 1.5"),
            "decay_per_day",
        ),
        (
            real_cholera.replace("shed_ill_per_day = 2000.0", "shed_ill_per_day = -1.0"),
            "shed_ill_per_day",
        ),
    ] {
        assert_ne!(body, real_cholera, "{needle}: the edit applies");
        let report = load_fixture(&[
            ("worldgen/river_valley.toml", &real_preset()),
            ("disease/cholera.toml", &body),
        ]);
        assert_eq!(codes(&report), vec!["E3001"], "{needle}");
        assert!(
            report.diagnostics[0].message.contains(needle),
            "{needle}: {}",
            report.diagnostics[0].message
        );
    }
}

#[test]
fn unknown_or_missing_kinds_are_rejected() {
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &real_preset()),
        (
            "technology/pottery.toml",
            "kind = \"technology\"\nid = \"core:technology/pottery\"\n",
        ),
        ("notes/x.toml", "title = \"no kind here\"\n"),
    ]);
    assert_eq!(codes(&report), vec!["E3002", "E3002"]);
}

#[test]
fn exactly_one_default_preset_is_required() {
    let no_default = real_preset().replace("default = true", "default = false");
    assert_eq!(
        codes(&load_fixture(&[(
            "worldgen/river_valley.toml",
            &no_default
        )])),
        vec!["E3003"]
    );
    let second = real_preset().replace("core:worldgen/river_valley", "core:worldgen/second");
    assert_eq!(
        codes(&load_fixture(&[
            ("worldgen/river_valley.toml", &real_preset()),
            ("worldgen/second.toml", &second),
        ])),
        vec!["E3003"]
    );
}

#[test]
fn unsupported_schemas_are_rejected() {
    let dir = tempfile::tempdir().expect("tempdir");
    let core = dir.path().join("core");
    std::fs::create_dir_all(&core).expect("mkdir");
    std::fs::write(
        core.join("pack.toml"),
        pack().replace("content_schema = 1", "content_schema = 9"),
    )
    .expect("write");
    let report = load(dir.path());
    assert!(codes(&report).contains(&"E1003"));
}

#[test]
fn the_semantic_fingerprint_follows_meaning_not_formatting() {
    let base = registry(load_fixture(&[(
        "worldgen/river_valley.toml",
        &real_preset(),
    )]));

    // Comments and blank lines change the bytes, so the artifact fingerprint changes, but the
    // semantic fingerprint does not.
    let reformatted = format!("# a new comment\n\n{}", real_preset());
    let same = registry(load_fixture(&[(
        "worldgen/river_valley.toml",
        &reformatted,
    )]));
    assert_eq!(same.fingerprint, base.fingerprint);
    assert_ne!(
        same.packs[0].artifact_fingerprint,
        base.packs[0].artifact_fingerprint
    );

    // So do line endings: a save made from a Windows checkout (CRLF) loads elsewhere without a
    // spurious "content changed" note.
    let crlf = real_preset().replace('\n', "\r\n");
    let same = registry(load_fixture(&[("worldgen/river_valley.toml", &crlf)]));
    assert_eq!(same.fingerprint, base.fingerprint);

    // A changed value changes it.
    let changed = real_preset().replace("talus_slope = 0.85", "talus_slope = 0.86");
    let different = registry(load_fixture(&[("worldgen/river_valley.toml", &changed)]));
    assert_ne!(different.fingerprint, base.fingerprint);
}

#[test]
fn people_and_land_profiles_are_needed_exactly_once() {
    let preset = real_preset();
    let mut without_people: Vec<(String, String)> = people_files()
        .into_iter()
        .filter(|(p, _)| !p.starts_with("people/"))
        .collect();
    without_people.push(("worldgen/river_valley.toml".into(), preset.clone()));
    let files: Vec<(&str, &str)> = without_people
        .iter()
        .map(|(p, b)| (p.as_str(), b.as_str()))
        .collect();
    assert_eq!(codes(&load_files(&files)), vec!["E3004"]);

    let second = real("land/temperate_valley.toml")
        .replace("core:land/temperate_valley", "core:land/second");
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("land/second.toml", &second),
    ]);
    assert_eq!(codes(&report), vec!["E3004"]);
    assert!(report.diagnostics[0].message.contains("found 2"));
}

#[test]
fn references_must_resolve() {
    let preset = real_preset();
    let people = real("people/early_farmers.toml")
        .replace("\"core:names/valley_folk\"", "\"core:names/elsewhere\"");
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("people/early_farmers.toml", &people),
    ]);
    assert_eq!(codes(&report), vec!["E2006"]);
    assert!(
        report.diagnostics[0]
            .message
            .contains("core:names/elsewhere")
    );

    // A broken name list is reported once, not again as missing.
    let names = real("names/valley_folk.toml").replace("male = [", "mail = [");
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("names/valley_folk.toml", &names),
    ]);
    assert_eq!(codes(&report), vec!["E1001"]);

    let gather = real("activity/gather_plants.toml").replace("\"wild_plants\"", "\"truffles\"");
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("activity/gather_plants.toml", &gather),
    ]);
    assert_eq!(codes(&report), vec!["E2006"]);
    assert_eq!(
        report.diagnostics[0].file,
        "core/activity/gather_plants.toml"
    );

    // A land resource's good and the band's provisions are goods that must exist.
    let land =
        real("land/temperate_valley.toml").replace("\"core:good/meat\"", "\"core:good/venison\"");
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("land/temperate_valley.toml", &land),
    ]);
    assert_eq!(codes(&report), vec!["E2006"]);
    assert!(report.diagnostics[0].message.contains("core:good/venison"));
    let people = real("people/early_farmers.toml")
        .replace("\"core:good/provisions\"", "\"core:good/barley_flour\"");
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("people/early_farmers.toml", &people),
    ]);
    assert_eq!(codes(&report), vec!["E2006"]);
    // ... and provisions must be food.
    let people = real("people/early_farmers.toml")
        .replace("\"core:good/provisions\"", "\"core:good/firewood\"");
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("people/early_farmers.toml", &people),
    ]);
    assert_eq!(codes(&report), vec!["E3001"]);
    assert!(report.diagnostics[0].message.contains("must be a food"));

    // The crop people grow, and the goods a crop yields and is sown from, must exist.
    let people =
        real("people/early_farmers.toml").replace("\"core:crop/emmer\"", "\"core:crop/rye\"");
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("people/early_farmers.toml", &people),
    ]);
    assert_eq!(codes(&report), vec!["E2006"]);
    assert!(report.diagnostics[0].message.contains("core:crop/rye"));
    let crop =
        real("crop/emmer.toml").replace("\"core:good/seed_grain\"", "\"core:good/seed_corn\"");
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("crop/emmer.toml", &crop),
    ]);
    assert!(codes(&report).contains(&"E2006"), "{:?}", codes(&report));
    assert!(
        report
            .diagnostics
            .iter()
            .any(|d| d.message.contains("core:good/seed_corn"))
    );
}

#[test]
fn crops_and_field_work_check_their_numbers() {
    let preset = real_preset();
    for (from, to, needle) in [
        (
            "sow_until_day = 125",
            "sow_until_day = 70",
            "sow_from_day <= sow_until_day",
        ),
        ("grow_days = 120", "grow_days = 300", "within the year"),
        (
            "standing_loss_per_day = 0.02",
            "standing_loss_per_day = 0.0",
            "an unreaped crop ends",
        ),
        (
            "seed_kg_per_ha = 90.0",
            "seed_kg_per_ha = 0.0",
            "`seed_kg_per_ha`",
        ),
    ] {
        let body = real("crop/emmer.toml").replace(from, to);
        assert_ne!(body, real("crop/emmer.toml"), "{needle}: the edit applies");
        let report = load_fixture(&[
            ("worldgen/river_valley.toml", &preset),
            ("crop/emmer.toml", &body),
        ]);
        assert!(
            codes(&report).contains(&"E3001"),
            "{needle}: {:?}",
            codes(&report)
        );
        assert!(
            report
                .diagnostics
                .iter()
                .any(|d| d.message.contains(needle)),
            "{needle}"
        );
    }
    // A farm activity names its task; other activities do not take one.
    let sow = real("activity/sow.toml");
    for (path, body, needle) in [
        (
            "activity/sow.toml",
            sow.replace("task = \"sow\"\n", ""),
            "names the field `task`",
        ),
        (
            "activity/sow.toml",
            sow.replace("task = \"sow\"", "task = \"plough\""),
            "unknown task",
        ),
        (
            "activity/rest.toml",
            real("activity/rest.toml")
                .replace("behavior = \"rest\"", "behavior = \"rest\"\ntask = \"sow\""),
            "only `farm` activities",
        ),
    ] {
        assert_ne!(body, real(path), "{needle}: the edit applies");
        let report = load_fixture(&[("worldgen/river_valley.toml", &preset), (path, &body)]);
        assert_eq!(codes(&report), vec!["E3001"], "{needle}");
        assert!(report.diagnostics[0].message.contains(needle), "{needle}");
    }
}

#[test]
fn buildings_check_their_numbers_and_materials() {
    let preset = real_preset();
    let reg = registry(load_fixture(&[("worldgen/river_valley.toml", &preset)]));
    let hut = &reg.catalog.buildings[reg.people.params.build.programs[0]];
    assert_eq!(hut.id, "core:building/hut");
    let goods: Vec<&str> = hut
        .materials
        .iter()
        .map(|&g| reg.catalog.goods[g].id.as_str())
        .collect();
    assert_eq!(
        goods,
        vec!["core:good/timber", "core:good/timber", "core:good/thatch"]
    );
    assert_eq!(hut.pitch_centideg, 4500);
    let real_hut = real("building/hut.toml");
    for (from, to, code, needle) in [
        (
            "grammar = \"hut\"",
            "grammar = \"tower\"",
            "E3001",
            "unknown grammar",
        ),
        (
            "pitch_deg = 45.0 ",
            "pitch_deg = 30.0 ",
            "E3001",
            "`pitch_deg`",
        ),
        ("post_h = 2.0 ", "post_h = 0.0 ", "E3001", "`rules.post_h`"),
        (
            "roof_by_day = 304",
            "roof_by_day = 400",
            "E3001",
            "`roof_by_day`",
        ),
        (
            "thatch = \"core:good/thatch\"",
            "thatch = \"core:good/grain\"",
            "E3001",
            "must be a material",
        ),
        (
            "thatch = \"core:good/thatch\"",
            "thatch = \"core:good/slate\"",
            "E2006",
            "core:good/slate",
        ),
    ] {
        let body = real_hut.replace(from, to);
        assert_ne!(body, real_hut, "{needle}: the edit applies");
        let report = load_fixture(&[
            ("worldgen/river_valley.toml", &preset),
            ("building/hut.toml", &body),
        ]);
        assert!(
            codes(&report).contains(&code),
            "{needle}: {:?}",
            codes(&report)
        );
        assert!(
            report
                .diagnostics
                .iter()
                .any(|d| d.code == code && d.message.contains(needle)),
            "{needle}"
        );
    }
    // People build programs that exist, among them at least one home the founders know how to
    // build; a horizon for storehouses is a number of days.
    let programs = "programs = [\"core:building/hut\", \"core:building/longhouse\", \"core:building/granary\", \"core:building/workshop\", \"core:building/workshop_hall\", \"core:building/yard_rooms\", \"core:building/workshop_power_house\"]";
    for (to, code, needle) in [
        (
            "programs = [\"core:building/hut\", \"core:building/palace\"]",
            "E2006",
            "build.programs",
        ),
        (
            "programs = [\"core:building/granary\"]",
            "E3001",
            "at least one dwelling",
        ),
        (
            "programs = [\"core:building/longhouse\", \"core:building/granary\"]",
            "E3001",
            "founders know how to build",
        ),
        ("programs = []", "E3001", "at least one dwelling"),
    ] {
        let people = real("people/early_farmers.toml").replace(programs, to);
        assert_ne!(people, real("people/early_farmers.toml"), "{to}");
        let report = load_fixture(&[
            ("worldgen/river_valley.toml", &preset),
            ("people/early_farmers.toml", &people),
        ]);
        assert_eq!(codes(&report), vec![code], "{to}");
        assert!(report.diagnostics[0].message.contains(needle), "{to}");
    }
    let people = real("people/early_farmers.toml")
        .replace("store_horizon_days = 1095 ", "store_horizon_days = 0 ");
    assert_ne!(people, real("people/early_farmers.toml"));
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("people/early_farmers.toml", &people),
    ]);
    assert_eq!(codes(&report), vec!["E3001"]);
    assert!(
        report.diagnostics[0]
            .message
            .contains("build.store_horizon_days")
    );
    let homes: Vec<&str> = reg
        .people
        .params
        .build
        .programs
        .iter()
        .map(|&h| reg.catalog.buildings[h].id.as_str())
        .collect();
    assert_eq!(
        homes,
        [
            "core:building/hut",
            "core:building/longhouse",
            "core:building/granary",
            "core:building/workshop",
            "core:building/workshop_hall",
            "core:building/yard_rooms",
            "core:building/workshop_power_house"
        ]
    );
    // Frame programs: a longhouse, a raised granary and a workshop, their rules from `[frame]`.
    let c = &reg.catalog;
    for (id, use_, raised, skeleton) in [
        (
            "core:building/longhouse",
            civ_land::PlotUse::Dwelling,
            false,
            false,
        ),
        (
            "core:building/granary",
            civ_land::PlotUse::Store,
            true,
            false,
        ),
        (
            "core:building/workshop",
            civ_land::PlotUse::Work,
            false,
            true,
        ),
    ] {
        let b = &c.buildings[c.building_index(id).expect(id)];
        assert_eq!(b.grammar(), civ_grammar::Grammar::Frame, "{id}");
        assert_eq!(b.use_, use_, "{id}");
        // A workshop names a fifth material, its steel skeleton's (ADR-0037 §3), and a sixth and
        // seventh, its concrete frame's concrete and bar (frame version 5).
        let slots = if skeleton {
            civ_grammar::frame_materials::COUNT_V5
        } else {
            civ_grammar::frame_materials::COUNT
        };
        assert_eq!(b.materials.len(), slots, "{id}");
        if skeleton {
            assert_eq!(
                c.goods[b.materials[usize::from(civ_grammar::frame_materials::FRAME)]].id,
                "core:good/steel_section"
            );
            let good = |slot: u8| c.goods[b.materials[usize::from(slot)]].id.as_str();
            assert_eq!(
                [
                    good(civ_grammar::frame_materials::CONCRETE),
                    good(civ_grammar::frame_materials::BAR)
                ],
                ["core:good/concrete", "core:good/reinforcing_bar"]
            );
        }
        assert_eq!(
            b.technique.map(|t| c.techniques[t].id.as_str()),
            Some("core:technique/jointed_frame")
        );
        // Frame version 3's systems, each opened by a technique of its own (ADR-0031 §2).
        let systems: Vec<Option<&str>> = b
            .systems
            .iter()
            .map(|t| t.map(|t| c.techniques[t].id.as_str()))
            .collect();
        assert_eq!(
            systems,
            [
                Some("core:technique/trussed_roof"),
                Some("core:technique/storeyed_frame"),
                Some("core:technique/tied_masonry"),
                skeleton.then_some("core:technique/skeleton_frame"),
                skeleton.then_some("core:technique/reinforced_concrete"),
            ],
            "{id}"
        );
        let civ_grammar::ProgramRules::Frame(r) = &b.rules else {
            panic!("{id} has frame rules")
        };
        assert_eq!(r.floor_raise_cm.0 > 0, raised, "{id}");
        // The least building its rules allow expands, built to its usual height and pitch.
        use civ_grammar::frame_params as fp;
        let mut params = [0; civ_grammar::PARAMS];
        params[fp::EAVE_CM] = b.eave_cm;
        params[fp::PITCH_CENTIDEG] = b.pitch_centideg;
        params[fp::BAYS] = r.bays.0;
        params[fp::DOOR] = fp::door(fp::SIDE_RIGHT, 0);
        params[fp::OVERHANG_CM] = r.overhang_cm.0;
        params[fp::FLOOR_RAISE_CM] = r.floor_raise_cm.0;
        params[fp::JOIST_CM] = if raised { r.joist_cm.0 } else { 0 };
        params[fp::POST_CM] = r.post_cm.0;
        params[fp::WALL_CM] = r.wall_cm.0;
        // Under the version its materials are named for: a skeleton's five from version 4.
        let version = if skeleton {
            civ_grammar::FRAME_VERSION
        } else {
            civ_grammar::FRAME_DESIGN_VERSION
        };
        let spec = civ_grammar::BuildingSpec {
            program: id.to_owned(),
            version,
            footprint: civ_grammar::Footprint::Rect {
                x: 100_000,
                y: 100_000,
                length: r.bays.0 * r.bay_cm.0,
                width: r.width_cm.0,
                angle: 0,
            },
            storeys: r.storeys.0,
            params,
            materials: b.materials.iter().map(|&g| c.goods[g].id.clone()).collect(),
            style_seed: 0,
        };
        let e = civ_grammar::expand(&spec, &b.rules).unwrap_or_else(|e| panic!("{id}: {e}"));
        assert!(e.total_labour_h() > 0.0, "{id}");
        // A workshop's least building as a steel skeleton expands too, its frame of sections.
        if skeleton {
            let mut steel = spec.clone();
            steel.params[fp::POST_SYSTEM] = 2;
            let e = civ_grammar::expand(&steel, &b.rules).unwrap_or_else(|e| panic!("{id}: {e}"));
            let frame = &e.stages[civ_grammar::Stage::Frame.index()].materials_kg;
            assert!(
                frame[usize::from(civ_grammar::frame_materials::FRAME)] > 0.0,
                "{id}"
            );
        }
    }
    // A works hall stands under the trusses its technique opens (slice B21): made of all a workshop
    // may be, with more places than any workshop, and after it in the catalog's order, so nothing
    // that names a program by its index moves.
    let of = |id: &str| c.building_index(id).expect(id);
    let (shop, works_hall) = (
        of("core:building/workshop"),
        of("core:building/workshop_hall"),
    );
    assert!(works_hall > shop);
    let (shop, works_hall) = (&c.buildings[shop], &c.buildings[works_hall]);
    assert_eq!(works_hall.use_, civ_land::PlotUse::Work);
    assert_eq!(works_hall.materials, shop.materials);
    assert_eq!(works_hall.systems, shop.systems);
    assert!(works_hall.technique.is_some());
    assert_eq!(works_hall.technique, works_hall.systems[0]);
    let places = |b: &civ_agents::params::BuildingDef| -> Vec<u32> {
        b.shapes.iter().map(|s| s.work_places).collect()
    };
    let (least, most) = (
        places(works_hall).into_iter().min().expect("shapes"),
        places(shop).into_iter().max().expect("shapes"),
    );
    assert!(
        least > most,
        "{least} places in the least hall, {most} in the largest workshop"
    );
    // Rooms to let stand on the storeyed posts their technique opens, three storeys at the least,
    // of a longhouse's materials; and only they ask that their floor would let.
    let (house, rooms) = (
        of("core:building/longhouse"),
        of("core:building/yard_rooms"),
    );
    assert!(rooms > of("core:building/workshop"));
    let (house, rooms) = (&c.buildings[house], &c.buildings[rooms]);
    assert_eq!(rooms.use_, civ_land::PlotUse::Dwelling);
    assert_eq!(rooms.materials, house.materials);
    assert_eq!(rooms.systems, house.systems);
    assert!(rooms.technique.is_some());
    assert_eq!(rooms.technique, rooms.systems[1]);
    assert!(rooms.shapes.iter().all(
        |s| matches!(s.shape, civ_agents::build::Shape::Bays { storeys, .. } if storeys >= 3)
    ));
    let to_let: Vec<&str> = c
        .buildings
        .iter()
        .filter(|b| b.when.to_let)
        .map(|b| b.id.as_str())
        .collect();
    assert_eq!(to_let, ["core:building/yard_rooms"]);
    // One house for drives, of a workshop's materials, after it in the catalog's order: asked for
    // by more than the largest drive there is alone, and by less than that with the least engine.
    let power = of("core:building/workshop_power_house");
    assert!(power > of("core:building/workshop"));
    let (shop, power) = (
        &c.buildings[of("core:building/workshop")],
        &c.buildings[power],
    );
    assert_eq!(power.use_, civ_land::PlotUse::Work);
    assert_eq!(
        (&power.materials, power.systems, power.technique),
        (&shop.materials, shop.systems, shop.technique)
    );
    let housing: Vec<&str> = c
        .buildings
        .iter()
        .filter(|b| b.when.houses_drives())
        .map(|b| b.id.as_str())
        .collect();
    assert_eq!(housing, ["core:building/workshop_power_house"]);
    let rated = |id: &str| {
        let g = c.goods.iter().find(|g| g.id == id).expect(id);
        g.power.expect("a drive").rated_kw
    };
    let dynamo = rated("core:good/dynamo");
    assert!(dynamo < power.when.drive_kw);
    assert!(dynamo + rated("core:good/gas_engine") > power.when.drive_kw);
    // Framing and the systems it opens are found by building huts (M8d slice CZ); none is known
    // to founders.
    let building_huts = c
        .activities
        .iter()
        .position(|a| a.id == "core:activity/build_hut")
        .expect("building huts");
    for id in [
        "core:technique/jointed_frame",
        "core:technique/trussed_roof",
        "core:technique/storeyed_frame",
        "core:technique/tied_masonry",
    ] {
        let t = c.techniques.iter().position(|t| t.id == id).expect(id);
        assert!(c.techniques[t].tried_in.contains(&building_huts), "{id}");
        assert!(c.techniques[t].e50_h < 100_000.0, "{id} can be found");
    }
    // A steel skeleton is tried toward there too, far off, and stands on rolling and framing
    // (ADR-0037 §3).
    let skeleton = c
        .techniques
        .iter()
        .find(|t| t.id == "core:technique/skeleton_frame")
        .expect("a steel skeleton");
    assert!(skeleton.tried_in.contains(&building_huts));
    assert!(skeleton.e50_h >= 100_000.0);
    let named = |id: &str| c.techniques.iter().position(|t| t.id == id).expect(id);
    assert_eq!(
        skeleton.requires,
        [vec![
            named("core:technique/rolling"),
            named("core:technique/jointed_frame")
        ]]
    );
    assert_eq!(hut.use_, civ_land::PlotUse::Dwelling);
    let real_longhouse = real("building/longhouse.toml");
    for (from, to, needle) in [
        ("use = \"dwelling\"", "use = \"palace\"", "unknown use"),
        ("ground = \"living\"", "ground = \"barn\"", "`frame.ground`"),
        ("bays = [1, 8]", "bays = [1, 13]", "`frame.bays`"),
        ("storeys = [1, 2]", "storeys = [1, 5]", "`frame.storeys`"),
        (
            "covering = \"core:good/thatch\"",
            "thatch = \"core:good/thatch\"",
            "`materials.covering` is missing",
        ),
        (
            "covering = [0.06, 0.15]",
            "covering = [0.06, 1.5]",
            "`upkeep.covering`",
        ),
        (
            "grammar = \"frame\"",
            "grammar = \"hut\"",
            "needs `[rules]`",
        ),
        ("decking_cm = 4 ", "decking_cm = 0 ", "`frame.decking_cm`"),
        // A steel skeleton needs its members' good and weight (ADR-0037 §3).
        (
            "wall_ties = \"core:technique/tied_masonry\"",
            "wall_ties = \"core:technique/tied_masonry\"\nskeleton = \"core:technique/tied_masonry\"",
            "`systems.skeleton` needs `materials.frame`",
        ),
        (
            "timber_kg_per_m3 = 760.0",
            "timber_kg_per_m3 = 760.0\nframe_kg_per_m3 = -1.0",
            "`frame.frame_kg_per_m3`",
        ),
    ] {
        let body = real_longhouse.replace(from, to);
        assert_ne!(body, real_longhouse, "{needle}: the edit applies");
        let report = load_fixture(&[
            ("worldgen/river_valley.toml", &preset),
            ("building/longhouse.toml", &body),
        ]);
        assert!(
            report
                .diagnostics
                .iter()
                .any(|d| d.message.contains(needle)),
            "{needle}: {:?}",
            report.diagnostics
        );
    }
    // Only a dwelling is built to let, and only a building for work for its drives; who weighs a
    // program is asked nothing else.
    for (path, when, needle) in [
        (
            "building/workshop.toml",
            "to_let = true",
            "`when.to_let` is for a program whose `use` is `dwelling`",
        ),
        (
            "building/longhouse.toml",
            "drive_kw = 5.0",
            "`when.drive_kw` is for a program whose `use` is `work`",
        ),
        (
            "building/workshop.toml",
            "drive_kw = -5.0",
            "`when.drive_kw` must be zero or more",
        ),
        ("building/workshop.toml", "to_sell = true", "to_sell"),
    ] {
        let body = real(path).replace("\n[design] ", &format!("\n[when]\n{when}\n\n[design] "));
        assert_ne!(body, real(path), "the edit applies");
        let report = load_fixture(&[("worldgen/river_valley.toml", &preset), (path, &body)]);
        let said = report
            .diagnostics
            .iter()
            .any(|d| d.message.contains(needle));
        assert!(said, "{needle}: {:?}", report.diagnostics);
    }
    // A granary built to a raise and an overhang that put its ladder beyond the roof's edge
    // gives nothing to build, and no bay may be as short as a post is thick.
    let real_granary = real("building/granary.toml");
    for (edits, needle) in [
        (
            vec![
                ("overhang_cm = 60\n", "overhang_cm = 40\n"),
                ("floor_raise_cm = 80 ", "floor_raise_cm = 120 "),
                ("overhang_cm = [60, 120]", "overhang_cm = [40, 120]"),
            ],
            "nothing can be built to its design",
        ),
        (
            vec![("post_cm = [12, 30]", "post_cm = [12, 250]")],
            "`frame.bay_cm` must start above",
        ),
    ] {
        let mut body = real_granary.clone();
        for (from, to) in edits {
            assert!(body.contains(from), "{needle}: {from}");
            body = body.replace(from, to);
        }
        let report = load_fixture(&[
            ("worldgen/river_valley.toml", &preset),
            ("building/granary.toml", &body),
        ]);
        assert!(
            report
                .diagnostics
                .iter()
                .any(|d| d.code == "E3001" && d.message.contains(needle)),
            "{needle}: {:?}",
            report.diagnostics
        );
    }
    // A material is never eaten, cooked, kept back or shared, and a roof never speeds spoiling.
    let timber = real("good/timber.toml");
    for (path, body, needle) in [
        (
            "good/timber.toml",
            timber.replace("shared = false", "shared = true"),
            "`shared` must be false",
        ),
        (
            "good/timber.toml",
            timber.replace("kcal_per_kg = 0.0", "kcal_per_kg = 10.0"),
            "not eaten",
        ),
        (
            "good/grain.toml",
            real("good/grain.toml").replace(
                "sheltered_half_life_days = 4932.0",
                "sheltered_half_life_days = 100.0",
            ),
            "never makes a good spoil faster",
        ),
        // Timber's strength (ADR-0009 §5): positive, its creep and its share kept in range.
        (
            "good/timber.toml",
            timber.replace("bending_mpa = 57.0", "bending_mpa = 0.0"),
            "`timber.bending_mpa`",
        ),
        (
            "good/timber.toml",
            timber.replace("sustained = 0.6", "sustained = 1.5"),
            "`timber.sustained`",
        ),
        // What bare steel keeps of its strength after a full burn is a share (ADR-0037 §5).
        (
            "good/steel_section.toml",
            real("good/steel_section.toml").replace("burnt_keeps = 0.4", "burnt_keeps = 1.2"),
            "`timber.burnt_keeps`",
        ),
        (
            "good/grain.toml",
            format!(
                "{}\n[timber]\nbending_mpa = 1.0\ncompression_mpa = 1.0\nstiffness_gpa = 1.0\n\
                 creep = 1.0\nsustained = 0.5\n",
                real("good/grain.toml")
            ),
            "only a material takes a `[timber]` table",
        ),
    ] {
        assert_ne!(body, real(path), "{needle}: the edit applies");
        let report = load_fixture(&[("worldgen/river_valley.toml", &preset), (path, &body)]);
        assert_eq!(codes(&report), vec!["E3001"], "{needle}");
        assert!(report.diagnostics[0].message.contains(needle), "{needle}");
    }
}

#[test]
fn goods_check_their_purpose() {
    let preset = real_preset();
    for (path, from, to, needle) in [
        (
            "good/meat.toml",
            "purpose = \"food\"",
            "purpose = \"toy\"",
            "unknown purpose",
        ),
        (
            "good/meat.toml",
            "kcal_per_kg = 1500.0",
            "kcal_per_kg = 0.0",
            "positive `kcal_per_kg`",
        ),
        (
            "good/firewood.toml",
            "half_life_days = 0.0",
            "half_life_days = 30.0",
            "a fuel keeps",
        ),
        (
            "good/firewood.toml",
            "eaten = \"never\"",
            "eaten = \"raw\"",
            "only food is eaten",
        ),
        (
            "good/meat.toml",
            "eaten = \"cooked\"",
            "eaten = \"boiled\"",
            "unknown `eaten`",
        ),
        (
            "good/sickle.toml",
            "life_h = 100.0",
            "life_h = 0.0",
            "`tool.life_h` must be positive",
        ),
        (
            "good/sickle.toml",
            "[tool]\nlife_h = 100.0\nper_worker = 1.0\nfixed = false\n",
            "",
            "a tool needs its `[tool]` table",
        ),
        (
            "good/seed_grain.toml",
            "reserve_for = \"core:good/grain\"",
            "reserve_for = \"core:good/firewood\"",
            "must name another food",
        ),
    ] {
        let body = real(path).replace(from, to);
        assert_ne!(body, real(path), "{needle}: the edit applies");
        let report = load_fixture(&[("worldgen/river_valley.toml", &preset), (path, &body)]);
        assert!(
            codes(&report).contains(&"E3001"),
            "{needle}: {:?}",
            codes(&report)
        );
        assert!(
            report
                .diagnostics
                .iter()
                .any(|d| d.message.contains(needle)),
            "{needle}"
        );
    }
}

#[test]
fn activities_check_their_behavior() {
    let preset = real_preset();
    let gather = real("activity/gather_plants.toml");
    for (body, needle) in [
        (
            gather.replace("\"gather\"", "\"fly\""),
            "unknown behavior `fly`",
        ),
        (
            gather.replace("resource = \"wild_plants\"\n", ""),
            "names the `resource`",
        ),
        (
            real("activity/rest.toml").replace(
                "behavior = \"rest\"",
                "behavior = \"rest\"\nresource = \"wild_plants\"",
            ),
            "only `gather` activities",
        ),
        (gather.replace("par = 3.0", "par = 0.5"), "`par`"),
        (gather.replace("rate = 1.0", "rate = 0.0"), "`rate`"),
        (
            real("activity/rest.toml").replace(
                "behavior = \"rest\"",
                "behavior = \"rest\"\nrecipe = \"core:recipe/grind_grain\"",
            ),
            "only `make` activities take a `recipe`",
        ),
        (
            gather.replace("min_minutes = 60", "min_minutes = 600"),
            "minutes",
        ),
    ] {
        let path = if body.contains("core:activity/rest") {
            "activity/rest.toml"
        } else {
            "activity/gather_plants.toml"
        };
        let report = load_fixture(&[("worldgen/river_valley.toml", &preset), (path, &body)]);
        assert_eq!(codes(&report), vec!["E3001"], "{needle}");
        assert!(
            report.diagnostics[0].message.contains(needle),
            "{needle}: {}",
            report.diagnostics[0].message
        );
    }
}

#[test]
fn norms_check_their_numbers_and_what_they_do() {
    let preset = real_preset();
    let binds = real("norm/gathering_binds.toml");
    for (body, needle) in [
        (
            binds.replace("does = \"abide_by_laws\"", "does = \"obey\""),
            "`does`",
        ),
        (
            binds.replace("learn_rate = 0.1", "learn_rate = 1.5"),
            "`expect.learn_rate`",
        ),
        (binds.replace("low = 0.2", "low = 0.95"), "`threshold.low`"),
        (
            binds.replace(
                "statement = \"what the gathering decides binds everyone\"",
                "statement = \" \"",
            ),
            "`statement`",
        ),
    ] {
        assert_ne!(body, binds, "{needle}: the edit applies");
        let report = load_fixture(&[
            ("worldgen/river_valley.toml", &preset),
            ("norm/gathering_binds.toml", &body),
        ]);
        assert_eq!(codes(&report), vec!["E3001"], "{needle}");
        assert!(
            report.diagnostics[0].message.contains(needle),
            "{needle}: {}",
            report.diagnostics[0].message
        );
    }
    // The core pack's norm compiles into the catalog.
    let ok = registry(load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("norm/gathering_binds.toml", &binds),
    ]));
    let n = &ok.catalog.norms;
    assert_eq!(n.len(), 1);
    assert_eq!(n[0].kind, civ_agents::norm::NormKind::AbideByLaws);
    assert!((n[0].expect_prior - 0.85).abs() < 1e-12);
}

#[test]
fn values_check_their_numbers_and_policies_bear_on_values_that_exist() {
    let preset = real_preset();
    let security = real("value/security.toml");
    for (body, needle) in [
        (security.replace("sd = 0.8", "sd = 9.0"), "`sd`"),
        (
            security.replace("weight = 1.0", "weight = -1.0"),
            "`weight`",
        ),
        (
            security.replace(
                "high = \"holds safety from want and harm dear\"",
                "high = \" \"",
            ),
            "`high`",
        ),
    ] {
        assert_ne!(body, security, "{needle}: the edit applies");
        let report = load_fixture(&[
            ("worldgen/river_valley.toml", &preset),
            ("value/security.toml", &body),
        ]);
        assert_eq!(codes(&report), vec!["E3001"], "{needle}");
        assert!(
            report.diagnostics[0].message.contains(needle),
            "{needle}: {}",
            report.diagnostics[0].message
        );
    }
    // A template's `bears` must name values that exist, each between -1 and 1.
    let store = real("policy/common_store.toml");
    let values = [
        ("value/security.toml", real("value/security.toml")),
        ("value/autonomy.toml", real("value/autonomy.toml")),
        ("value/reciprocity.toml", real("value/reciprocity.toml")),
    ];
    let alone = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("policy/common_store.toml", &store),
    ]);
    assert_eq!(codes(&alone), vec!["E2006", "E2006", "E2006"]);
    let mut files: Vec<(&str, &str)> = values.iter().map(|(p, b)| (*p, b.as_str())).collect();
    files.push(("worldgen/river_valley.toml", &preset));
    let too_much = store.replace(
        "\"core:value/security\" = 1.0",
        "\"core:value/security\" = 1.5",
    );
    assert_ne!(too_much, store);
    let mut bad = files.clone();
    bad.push(("policy/common_store.toml", &too_much));
    let report = load_fixture(&bad);
    assert_eq!(codes(&report), vec!["E3001"]);
    assert!(report.diagnostics[0].message.contains("`bears`"));
    files.push(("policy/common_store.toml", &store));
    let ok = registry(load_fixture(&files));
    assert_eq!(ok.catalog.values.len(), 3);
    let def = &ok.catalog.policies[0];
    assert_eq!(def.bears.len(), 3, "{:?}", def.bears);
    let security = ok
        .catalog
        .values
        .iter()
        .position(|v| v.id == "core:value/security")
        .expect("defined") as u16;
    assert!(def.bears.contains(&(security, 1.0)));
}

#[test]
fn ideologies_check_their_numbers_and_name_values_and_templates_that_exist() {
    let preset = real_preset();
    let provision = real("ideology/common_provision.toml");
    let mut base: Vec<(String, String)> = [
        "value/security.toml",
        "value/autonomy.toml",
        "value/reciprocity.toml",
        "policy/common_store.toml",
        "policy/keep_store.toml",
    ]
    .iter()
    .map(|p| (p.to_string(), real(p)))
    .collect();
    base.push(("worldgen/river_valley.toml".to_owned(), preset.clone()));
    let with = |body: &str| {
        let mut files: Vec<(&str, &str)> =
            base.iter().map(|(p, b)| (p.as_str(), b.as_str())).collect();
        files.push(("ideology/common_provision.toml", body));
        load_fixture(&files)
    };
    for (body, needle) in [
        (
            provision.replace("explains = \"food_short\"", "explains = \"famine\""),
            "`explains`",
        ),
        (
            provision.replace("adopt = 0.3", "adopt = 3.0"),
            "`spread.adopt`",
        ),
        (
            provision.replace(
                "\"core:value/security\" = 0.5",
                "\"core:value/security\" = 2.0",
            ),
            "`commitments`",
        ),
    ] {
        assert_ne!(body, provision, "{needle}: the edit applies");
        let report = with(&body);
        assert_eq!(codes(&report), vec!["E3001"], "{needle}");
        assert!(
            report.diagnostics[0].message.contains(needle),
            "{needle}: {}",
            report.diagnostics[0].message
        );
    }
    // Its commitments and program must name values and templates that exist.
    let unknown = provision.replace("core:policy/keep_store", "core:policy/keep_granary");
    assert_eq!(codes(&with(&unknown)), vec!["E2006"]);
    let ok = registry(with(&provision));
    let def = &ok.catalog.ideologies[0];
    assert_eq!(def.program.len(), 2);
    assert_eq!(def.commitments.len(), 2);
    assert_eq!(def.explains, civ_agents::polity::IssueKind::FoodShort);
}

#[test]
fn profiles_check_their_ranges_and_fields() {
    let preset = real_preset();
    let land = real("land/temperate_valley.toml").replace(
        "production_per_ha_yr = [0.0, 9.0, 6.0, 5.0, 2.5]",
        "production_per_ha_yr = [0.0, 9.0]",
    );
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("land/temperate_valley.toml", &land),
    ]);
    assert_eq!(codes(&report), vec!["E3001"]);
    assert!(
        report.diagnostics[0]
            .message
            .contains("one production figure per habitat")
    );

    // Unknown fields are caught inside nested tables too.
    let people = real("people/early_farmers.toml").replace("[sleep]", "[sleep]\ntau_awak_h = 18.0");
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("people/early_farmers.toml", &people),
    ]);
    assert_eq!(codes(&report), vec!["E1001"]);
    assert!(report.diagnostics[0].line.is_some());

    let people = real("people/early_farmers.toml").replace("min_size = 30", "min_size = 55");
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("people/early_farmers.toml", &people),
    ]);
    assert_eq!(codes(&report), vec!["E3001"]);

    // How what people shed moves (ADR-0021 §4) stays in range.
    let land =
        real("land/temperate_valley.toml").replace("capture_share = 0.1 ", "capture_share = 1.5 ");
    assert_ne!(land, real("land/temperate_valley.toml"), "the edit applies");
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("land/temperate_valley.toml", &land),
    ]);
    assert_eq!(codes(&report), vec!["E3001"]);
    assert!(
        report.diagnostics[0]
            .message
            .contains("`contamination.capture_share`")
    );

    // The month's storm on roofs (ADR-0012 §5) stays in range, and so does the snow they keep.
    let land = real("land/temperate_valley.toml")
        .replace("storm_median_kpa = 0.25", "storm_median_kpa = -1.0");
    assert_ne!(land, real("land/temperate_valley.toml"), "the edit applies");
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("land/temperate_valley.toml", &land),
    ]);
    assert_eq!(codes(&report), vec!["E3001"]);
    assert!(
        report.diagnostics[0]
            .message
            .contains("`weather.storm_median_kpa`")
    );
    let land = real("land/temperate_valley.toml")
        .replace("roof_snow_shed_deg = 60.0", "roof_snow_shed_deg = 20.0");
    assert_ne!(land, real("land/temperate_valley.toml"), "the edit applies");
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("land/temperate_valley.toml", &land),
    ]);
    assert_eq!(codes(&report), vec!["E3001"]);
    assert!(
        report.diagnostics[0]
            .message
            .contains("`weather.roof_snow_shed_deg` must be above"),
        "{}",
        report.diagnostics[0].message
    );

    // Builders never build weaker for what they have seen (ADR-0009 §6).
    let people = real("people/early_farmers.toml").replace("most = 2.0 ", "most = 0.5 ");
    assert_ne!(
        people,
        real("people/early_farmers.toml"),
        "the edit applies"
    );
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("people/early_farmers.toml", &people),
    ]);
    assert_eq!(codes(&report), vec!["E3001"]);
    assert!(
        report.diagnostics[0]
            .message
            .contains("`build.caution.most`")
    );
    let people = real("people/early_farmers.toml")
        .replace("half_life_years = 8.0 ", "half_life_years = 0.0 ");
    assert_ne!(
        people,
        real("people/early_farmers.toml"),
        "the edit applies"
    );
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("people/early_farmers.toml", &people),
    ]);
    assert_eq!(codes(&report), vec!["E3001"]);
    assert!(
        report.diagnostics[0]
            .message
            .contains("`build.caution.half_life_years`")
    );

    // A resource grows as a plant or as animals, not both.
    let land = real("land/temperate_valley.toml").replace(
        "[resource.animal]\n# Animals per hectare",
        "[resource.plant]\nproduction_per_ha_yr = [0.0, 0.0, 0.0, 0.0, 0.0]\nloss_per_day = 0.1\n\
         season = [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0]\n\
         [resource.animal]\n# Animals per hectare",
    );
    assert_ne!(land, real("land/temperate_valley.toml"), "the edit applies");
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("land/temperate_valley.toml", &land),
    ]);
    assert_eq!(codes(&report), vec!["E3001"]);
    assert!(report.diagnostics[0].message.contains("exactly one of"));
}

#[test]
fn the_fingerprint_covers_every_kind() {
    let preset = real_preset();
    let base = registry(load_fixture(&[("worldgen/river_valley.toml", &preset)]));

    // Key order, comments and `3` for `3.0` keep the meaning.
    let gather = real("activity/gather_plants.toml");
    let reordered = format!(
        "# moved par to the end\n{}par = 3\n",
        gather.replace("par = 3.0\n", "")
    );
    let same = registry(load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("activity/gather_plants.toml", &reordered),
    ]));
    assert_eq!(same.fingerprint, base.fingerprint);

    for (path, from, to) in [
        ("activity/gather_plants.toml", "par = 3.0", "par = 3.1"),
        ("people/early_farmers.toml", "w_play = 3.0", "w_play = 3.5"),
        (
            "land/temperate_valley.toml",
            "loss_per_day = 0.03",
            "loss_per_day = 0.04",
        ),
        ("names/valley_folk.toml", "\"Arden\"", "\"Arlen\""),
        (
            "good/meat.toml",
            "half_life_days = 3.0",
            "half_life_days = 4.0",
        ),
        ("crop/emmer.toml", "ky = 1.15", "ky = 1.2"),
        ("building/hut.toml", "post_kg = 34.0", "post_kg = 35.0"),
        (
            "technique/quern_grinding.toml",
            "learn_h = 20.0",
            "learn_h = 21.0",
        ),
        (
            "norm/gathering_binds.toml",
            "learn_rate = 0.1",
            "learn_rate = 0.12",
        ),
        ("value/autonomy.toml", "sd = 0.8", "sd = 0.9"),
        (
            "disease/cholera.toml",
            "household_hazard = 0.03",
            "household_hazard = 0.04",
        ),
    ] {
        let body = real(path).replace(from, to);
        assert_ne!(body, real(path), "{path}: the edit applies");
        let changed = registry(load_fixture(&[
            ("worldgen/river_valley.toml", &preset),
            (path, &body),
        ]));
        assert_ne!(changed.fingerprint, base.fingerprint, "{path}");
    }
}

#[test]
fn json_reports_are_machine_readable() {
    let report = load_fixture(&[("worldgen/elsewhere.toml", &real_preset())]);
    let json: serde_json::Value = serde_json::from_str(&report.to_json()).expect("valid JSON");
    assert_eq!(json["ok"], false);
    assert_eq!(json["diagnostics"][0]["code"], "E2004");
    assert_eq!(json["diagnostics"][0]["severity"], "error");

    let ok = load_fixture(&[("worldgen/river_valley.toml", &real_preset())]);
    let json: serde_json::Value = serde_json::from_str(&ok.to_json()).expect("valid JSON");
    assert_eq!(json["ok"], true);
    assert_eq!(json["people"], "core:people/early_farmers");
    assert_eq!(json["land"], "core:land/temperate_valley");
    assert!(json["activities"].as_array().is_some_and(|a| a.len() >= 7));
    assert!(
        json["goods"]
            .as_array()
            .is_some_and(|a| a.iter().any(|g| g == "core:good/firewood"))
    );
}

#[test]
fn recipes_and_skills_check_their_numbers_and_references() {
    let preset = real_preset();
    let grind = real("recipe/grind_grain.toml");
    let milling = real("skill/milling.toml");
    for (path, body, code, needle) in [
        (
            "recipe/grind_grain.toml",
            grind.replace("core:good/flour", "core:good/dust"),
            "E2006",
            "`outputs` refers to `core:good/dust`",
        ),
        (
            "recipe/grind_grain.toml",
            grind.replace("core:skill/milling", "core:skill/juggling"),
            "E2006",
            "`skill` refers to `core:skill/juggling`",
        ),
        (
            "recipe/grind_grain.toml",
            grind.replace(
                "tools = [\"core:good/quern\"]",
                "tools = [\"core:good/stone\"]",
            ),
            "E3001",
            "`tools` must name tools",
        ),
        (
            "recipe/grind_grain.toml",
            grind.replace(
                "outputs = [{ good = \"core:good/flour\", amount = 0.98 }]",
                "outputs = []",
            ),
            "E3001",
            "`outputs` must not be empty",
        ),
        (
            "recipe/grind_grain.toml",
            grind.replace("amount = 0.98", "amount = -1.0"),
            "E3001",
            "amounts must be positive",
        ),
        (
            "skill/milling.toml",
            milling.replace("t80_h = 150.0", "t80_h = 0.0"),
            "E3001",
            "`t80_h` must be positive",
        ),
        (
            "skill/milling.toml",
            milling.replace("founder_level = [0.4, 0.9]", "founder_level = [0.9, 0.4]"),
            "E3001",
            "`founder_level`",
        ),
        (
            "activity/grind_grain.toml",
            real("activity/grind_grain.toml")
                .replace("core:recipe/grind_grain", "core:recipe/spin_gold"),
            "E2006",
            "`recipe` refers to `core:recipe/spin_gold`",
        ),
        (
            "activity/reap.toml",
            real("activity/reap.toml").replace("core:good/sickle", "core:good/grain"),
            "E3001",
            "`tools` must name tools",
        ),
    ] {
        assert_ne!(body, real(path), "{needle}: the edit applies");
        let report = load_fixture(&[("worldgen/river_valley.toml", &preset), (path, &body)]);
        assert!(
            codes(&report).contains(&code),
            "{needle}: {:?}",
            codes(&report)
        );
        assert!(
            report
                .diagnostics
                .iter()
                .any(|d| d.message.contains(needle)),
            "{needle}: {:#?}",
            report
                .diagnostics
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
        );
    }
    // The real recipes and skills compile, with their goods, tools and skills resolved.
    let reg = registry(load(&repo_content()));
    let grind = reg
        .catalog
        .recipes
        .iter()
        .find(|r| r.id == "core:recipe/grind_grain")
        .expect("the quern recipe");
    let quern = reg
        .catalog
        .good_index("core:good/quern")
        .expect("the quern");
    assert_eq!(grind.tools, vec![quern]);
    assert_eq!(
        grind.skill.map(|k| reg.catalog.skills[k].id.as_str()),
        Some("core:skill/milling")
    );
    let seed = reg
        .catalog
        .good_index("core:good/seed_grain")
        .expect("seed");
    let grain = reg.catalog.good_index("core:good/grain").expect("grain");
    assert_eq!(reg.catalog.goods[seed].reserve_for, Some(grain));
    let reap = reg.catalog.index_of("core:activity/reap").expect("reap");
    let sickle = reg.catalog.good_index("core:good/sickle").expect("sickle");
    assert_eq!(reg.catalog.activities[reap].tools, vec![sickle]);
}

#[test]
fn techniques_check_their_references_gates_and_routes() {
    let preset = real_preset();
    let grind = real("recipe/grind_grain.toml");
    let knapping = real("technique/knapping.toml");
    let people = real("people/early_farmers.toml");
    let lone = knapping
        .replace("core:technique/knapping", "core:technique/weaving")
        .replace("Knapping sickle blades", "Weaving");
    for (files, code, needle) in [
        (
            vec![(
                "recipe/grind_grain.toml",
                grind.replace("core:technique/quern_grinding", "core:technique/magic"),
            )],
            "E2006",
            "`technique` refers to `core:technique/magic`",
        ),
        (
            vec![("technique/weaving.toml", lone.clone())],
            "E3005",
            "`core:technique/weaving` gates no work",
        ),
        (
            vec![
                (
                    "technique/knapping.toml",
                    knapping.replace(
                        "requires = []",
                        "requires = [[\"core:technique/stone_shaping\"]]",
                    ),
                ),
                (
                    "technique/stone_shaping.toml",
                    real("technique/stone_shaping.toml").replace(
                        "requires = []",
                        "requires = [[\"core:technique/knapping\"]]",
                    ),
                ),
            ],
            "E3006",
            "lead back to it",
        ),
        (
            vec![(
                "technique/knapping.toml",
                knapping.replace(
                    "requires = []",
                    "requires = [[\"core:technique/knapping\"]]",
                ),
            )],
            "E3001",
            "cannot require itself",
        ),
        (
            vec![(
                "technique/knapping.toml",
                knapping.replace("requires = []", "requires = [[]]"),
            )],
            "E3001",
            "every route in `requires`",
        ),
        (
            vec![(
                "technique/knapping.toml",
                knapping.replace("learn_h = 200.0", "learn_h = 0.0"),
            )],
            "E3001",
            "`learn_h` must be positive",
        ),
        (
            vec![(
                "technique/knapping.toml",
                knapping.replace("tried_in = []", "tried_in = [\"core:activity/juggle\"]"),
            )],
            "E2006",
            "`tried_in` refers to `core:activity/juggle`",
        ),
        (
            vec![(
                "technique/knapping.toml",
                knapping.replace("needs = []", "needs = [\"core:good/gold\"]"),
            )],
            "E2006",
            "`needs` refers to `core:good/gold`",
        ),
        (
            vec![(
                "technique/knapping.toml",
                knapping.replace("core:skill/knapping", "core:skill/juggling"),
            )],
            "E2006",
            "`domain` refers to `core:skill/juggling`",
        ),
        (
            vec![(
                "people/early_farmers.toml",
                people.replace(
                    "core:technique/pounding\", share = 1.0",
                    "core:technique/pounding\", share = 1.5",
                ),
            )],
            "E3001",
            "share of `core:technique/pounding` must be between 0 and 1",
        ),
        (
            vec![(
                "people/early_farmers.toml",
                people.replace("core:technique/pounding", "core:technique/mystery"),
            )],
            "E2006",
            "`knowledge.founders` refers to `core:technique/mystery`",
        ),
        (
            vec![(
                "activity/grind_grain.toml",
                real("activity/grind_grain.toml").replace(
                    "technique = \"\"",
                    "technique = \"core:technique/pounding\"",
                ),
            )],
            "E3001",
            "its recipe's: `technique` must be empty",
        ),
        (
            // Meal ground from bread (at either quern), and bread baked from meal: neither can
            // ever be worked.
            vec![
                (
                    "recipe/grind_grain.toml",
                    grind.replace(
                        "inputs = [{ good = \"core:good/grain\"",
                        "inputs = [{ good = \"core:good/bread\"",
                    ),
                ),
                (
                    "recipe/grind_grain_rotary.toml",
                    real("recipe/grind_grain_rotary.toml").replace(
                        "inputs = [{ good = \"core:good/grain\"",
                        "inputs = [{ good = \"core:good/bread\"",
                    ),
                ),
                (
                    "recipe/grind_grain_water.toml",
                    real("recipe/grind_grain_water.toml").replace(
                        "inputs = [{ good = \"core:good/grain\"",
                        "inputs = [{ good = \"core:good/bread\"",
                    ),
                ),
            ],
            "E3007",
            "recipe `core:recipe/grind_grain` can never be worked",
        ),
    ] {
        for (path, body) in &files {
            if repo_content().join("core").join(path).exists() {
                assert_ne!(*body, real(path), "{needle}: the edit to {path} applies");
            }
        }
        let mut all: Vec<(&str, &str)> = vec![("worldgen/river_valley.toml", &preset)];
        all.extend(files.iter().map(|(p, b)| (*p, b.as_str())));
        let report = load_fixture(&all);
        assert!(
            codes(&report).contains(&code),
            "{needle}: {:?}",
            codes(&report)
        );
        assert!(
            report
                .diagnostics
                .iter()
                .any(|d| d.message.contains(needle)),
            "{needle}: {:#?}",
            report
                .diagnostics
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
        );
    }
}

/// Slice B13a: the craft is what a couple can do with it, so it gates no other work and needs to;
/// and nobody brings it, by the profile or by any start.
#[test]
fn a_craft_of_putting_off_births_is_checked_and_nobody_brings_it() {
    let c = registry(load(&repo_content()));
    let id = "later:technique/sparing_births";
    let t = c.catalog.technique_index(id).expect(id);
    let d = &c.catalog.techniques[t];
    assert!(d.spares_births > 0.0 && d.spares_births < 1.0);
    let domain = d.domain.map(|k| c.catalog.skills[k].id.as_str());
    assert_eq!(domain, Some("later:skill/medicine"));
    assert_eq!(d.answers.hazards, [civ_agents::params::Hazard::Hunger]);
    assert!(d.upbringing, "it is learnt at home");
    let mut others = c.catalog.techniques.iter().filter(|d| d.id != id);
    assert!(others.all(|d| d.spares_births == 0.0));
    let brought = &c.people.params.knowledge.founders;
    assert!(brought.iter().all(|x| x.0 != t), "founders do not know it");
    // Nothing in the core knows of it: its people have the profile's weights and no use for them.
    let core = registry(load_fixture(&[(
        "worldgen/river_valley.toml",
        &real_preset(),
    )]));
    let techniques = &core.catalog.techniques;
    assert!(techniques.iter().all(|d| d.spares_births == 0.0));
    let plans = core.people.params.fertility.plans;
    assert!(plans.w_always + plans.w_food + plans.w_age <= 1.0 + 1e-9);

    // Its share is a share, and the weights are shares over ages that ascend.
    let preset = real_preset();
    let knapping = real("technique/knapping.toml");
    let people = real("people/early_farmers.toml");
    for (path, was, body, needle) in [
        (
            "technique/knapping.toml",
            &knapping,
            knapping.replace("e50_h =", "spares_births = 1.5\ne50_h ="),
            "`spares_births` must be between 0 and 1",
        ),
        (
            "people/early_farmers.toml",
            &people,
            people.replace("w_food = 0.5", "w_food = 1.5"),
            "`fertility.plans.w_food`",
        ),
        (
            "people/early_farmers.toml",
            &people,
            people.replace("age_until = 40.0", "age_until = 20.0"),
            "`fertility.plans` ages must be",
        ),
    ] {
        assert_ne!(*was, body, "{needle}: the edit applies");
        let report = load_fixture(&[("worldgen/river_valley.toml", &preset), (path, &body)]);
        assert!(codes(&report).contains(&"E3001"), "{needle}");
        let said = |d: &civ_content::Diagnostic| d.message.contains(needle);
        assert!(report.diagnostics.iter().any(said), "{needle}");
    }
}

/// Slice B14a: what gets better with a place's practice is said in hours, within the one ceiling,
/// and only of a technique whose work is recipes.
#[test]
fn getting_better_with_practice_is_checked_and_is_of_recipes_only() {
    let preset = real_preset();
    let knapping = real("technique/knapping.toml");
    let growing = real("technique/emmer_growing.toml");
    let with = |body: &str, half_h: &str, least: &str| {
        format!("{body}\n[better]\nhalf_h = {half_h}\nleast_hours = {least}\n")
    };
    let load = |path: &str, body: &str| {
        load_fixture(&[("worldgen/river_valley.toml", &preset), (path, body)])
    };
    let least = civ_agents::better::LEAST_HOURS;
    let good = with(&knapping, "1000.0", &format!("{least:?}"));
    let reg = registry(load("technique/knapping.toml", &good));
    let t = reg.catalog.technique_index("core:technique/knapping");
    let def = &reg.catalog.techniques[t.expect("knapping")];
    let want = civ_agents::params::Better {
        half_h: 1000.0,
        least_hours: least,
    };
    assert_eq!(def.better, Some(want));

    for (path, body, needle) in [
        (
            "technique/knapping.toml",
            with(&knapping, "0.0", "0.75"),
            "`better.half_h` must be positive",
        ),
        (
            "technique/knapping.toml",
            with(&knapping, "1000.0", "0.59"),
            "`better.least_hours` must be at least 0.6",
        ),
        (
            "technique/knapping.toml",
            with(&knapping, "1000.0", "1.0"),
            "`better.least_hours` must be at least 0.6",
        ),
        // Growing emmer is field work: no recipe is worked by it.
        (
            "technique/emmer_growing.toml",
            with(&growing, "1000.0", "0.75"),
            "no recipe names `core:technique/emmer_growing`",
        ),
    ] {
        let report = load(path, &body);
        assert_eq!(codes(&report), ["E3001"], "{needle}");
        let said = |d: &civ_content::Diagnostic| d.message.contains(needle);
        assert!(report.diagnostics.iter().any(said), "{needle}");
    }

    // The crafts of fire and metal say it, and nobody is born to a place that has practised them:
    // no founder the people profile makes brings one.
    let all = civ_content::load(&repo_content());
    let c = registry(all);
    let said: Vec<&str> = c
        .catalog
        .techniques
        .iter()
        .filter(|d| d.better.is_some())
        .map(|d| d.id.as_str())
        .collect();
    let want = [
        "core:technique/bloomery",
        "core:technique/charcoal_burning",
        "core:technique/copper_smelting",
        "core:technique/firing",
        "core:technique/forging",
        "core:technique/lime_burning",
    ];
    assert_eq!(said, want);
    let brought = &c.people.params.knowledge.founders;
    let brings = |id: &str| {
        let t = c.catalog.technique_index(id);
        brought.iter().any(|x| Some(x.0) == t)
    };
    assert!(!want.iter().any(|&id| brings(id)));
}

#[test]
fn pots_hold_goods_and_digging_needs_deposits_of_what_it_digs() {
    let preset = real_preset();
    // The real pot keeps 35 kg each, and clay is dug, not gathered.
    let reg = registry(load_fixture(&[("worldgen/river_valley.toml", &preset)]));
    let c = &reg.catalog;
    let pot = &c.goods[c
        .goods
        .iter()
        .position(|g| g.id == "core:good/pot")
        .expect("pot")];
    assert_eq!(pot.store.as_ref().map(|s| s.keeps_kg), Some(35.0));
    let dig = c
        .activities
        .iter()
        .find(|a| a.id == "core:activity/dig_clay")
        .expect("digging clay");
    assert_eq!(
        dig.digs.map(|g| c.goods[g].id.as_str()),
        Some("core:good/clay")
    );

    // A store needs its table, and only a store takes one.
    let bare = real("good/pot.toml").replace("[store]\nkeeps_kg = 35.0\n", "");
    assert_ne!(bare, real("good/pot.toml"), "the edit applies");
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("good/pot.toml", &bare),
    ]);
    assert!(
        report
            .diagnostics
            .iter()
            .any(|d| d.code == "E3001" && d.message.contains("`[store]`"))
    );
    let stored = format!("{}\n[store]\nkeeps_kg = 5.0\n", real("good/clay.toml"));
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("good/clay.toml", &stored),
    ]);
    assert!(
        report
            .diagnostics
            .iter()
            .any(|d| d.message.contains("only a store"))
    );

    // Digging stone, which the land lays down, is allowed; digging grain, which it does not, is not.
    let stone = real("activity/dig_clay.toml").replace("core:good/clay", "core:good/stone");
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        (
            "activity/dig_stone.toml",
            &stone.replace("dig_clay", "dig_stone"),
        ),
    ]);
    assert_eq!(codes(&report), Vec::<&str>::new());
    let grain = real("activity/dig_clay.toml")
        .replace("core:good/clay", "core:good/grain")
        .replace("dig_clay", "dig_grain");
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("activity/dig_grain.toml", &grain),
    ]);
    assert_eq!(codes(&report), vec!["E3001"]);
    assert!(
        report.diagnostics[0]
            .message
            .contains("lays no deposits of")
    );
}

#[test]
fn deposits_say_how_hard_their_bodies_are_to_dig_and_what_a_working_is_called() {
    let preset = real_preset();
    let reg = registry(load_fixture(&[("worldgen/river_valley.toml", &preset)]));
    let (c, land) = (&reg.catalog, &reg.land.params);
    let rule = |id: &str| {
        let g = c.goods.iter().position(|g| g.id == id).expect(id);
        land.deposits.iter().find(|r| r.good == g).expect("a rule")
    };
    // Clay is dug as earth; stone is quarried and a flint bed dug, both slower than earth.
    assert_eq!(
        (
            rule("core:good/clay").dig_h_per_m3,
            rule("core:good/clay").working.as_str()
        ),
        (0.0, "pit")
    );
    assert_eq!(
        (
            rule("core:good/stone").dig_h_per_m3,
            rule("core:good/stone").working.as_str()
        ),
        (12.0, "quarry")
    );
    assert_eq!(rule("core:good/toolstone").dig_h_per_m3, 12.0);
    for (activity, good) in [
        ("core:activity/quarry_stone", "core:good/stone"),
        ("core:activity/dig_flint", "core:good/toolstone"),
    ] {
        let a = c
            .activities
            .iter()
            .find(|a| a.id == activity)
            .expect(activity);
        assert_eq!(a.digs.map(|g| c.goods[g].id.as_str()), Some(good));
    }

    // Out of range, or no name: refused.
    let land_file = real("land/temperate_valley.toml");
    for (from, to, field) in [
        (
            "dig_h_per_m3 = 12.0\nworking = \"quarry\"",
            "dig_h_per_m3 = -1.0\nworking = \"quarry\"",
            "`dig_h_per_m3`",
        ),
        ("working = \"quarry\"", "working = \"\"", "`working`"),
    ] {
        let broken = land_file.replacen(from, to, 1);
        assert_ne!(broken, land_file, "the edit applies");
        let report = load_fixture(&[
            ("worldgen/river_valley.toml", &preset),
            ("land/temperate_valley.toml", &broken),
        ]);
        assert!(
            report.diagnostics.iter().any(|d| d.message.contains(field)),
            "{field}: {:?}",
            report.diagnostics
        );
    }
}

/// The core's deposit rules are only ever added to at the end, each new one with ids of its own
/// (B18): a rule's bodies are drawn and numbered by its place among them, and a world saved before
/// a rule gains its bodies on loading by that place. Append to this list; never change its order.
#[test]
fn the_cores_deposit_rules_are_only_ever_added_to_at_the_end() {
    let preset = real_preset();
    let reg = registry(load_fixture(&[("worldgen/river_valley.toml", &preset)]));
    let (c, land) = (&reg.catalog, &reg.land.params);
    let rules: Vec<(&str, bool)> = land
        .deposits
        .iter()
        .map(|r| (c.goods[r.good].id.as_str(), r.keyed_ids))
        .collect();
    assert_eq!(
        rules,
        [
            ("core:good/clay", false),
            ("core:good/stone", false),
            ("core:good/toolstone", false),
            ("core:good/copper_ore", false),
            ("core:good/coal", true),
            ("core:good/iron_ore", true),
            ("core:good/copper_ore", true),
        ]
    );
    let dig = c
        .activities
        .iter()
        .find(|a| a.id == "core:activity/dig_iron_ore")
        .expect("digging iron ore");
    assert_eq!(dig.digs, Some(land.deposits[5].good));
}

#[test]
fn ties_name_the_acts_the_engine_records_and_say_what_each_writes() {
    let preset = real_preset();
    let check = |from: &str, to: &str, says: &str| {
        let people = real("people/early_farmers.toml").replace(from, to);
        let report = load_fixture(&[
            ("worldgen/river_valley.toml", &preset),
            ("people/early_farmers.toml", &people),
        ]);
        let found = codes(&report);
        assert!(
            !found.is_empty() && found.iter().all(|&c| c == "E3001"),
            "{to}: {found:?}"
        );
        assert!(
            report.diagnostics.iter().any(|d| d.message.contains(says)),
            "{to}: {:?}",
            report.diagnostics
        );
    };
    // An act the engine does not record, which also leaves one unsaid.
    check(
        "act = \"traded\"",
        "act = \"bartered\"",
        "does not record: `bartered`",
    );
    check(
        "act = \"traded\"",
        "act = \"bartered\"",
        "what act `traded` writes",
    );
    check(
        "domain = \"provision\"",
        "domain = \"bounty\"",
        "unknown domain `bounty`",
    );
    check("room = 48", "room = 0", "`ties.room`");
    check(
        "act = \"hearth\", familiarity = 0.1",
        "act = \"hearth\", familiarity = 1.5",
        "`familiarity` must be between 0 and 1",
    );
}

#[test]
fn bank_erosion_priors_refuse_invalid_and_unknown_fields() {
    let land = real("land/temperate_valley.toml");
    for replacement in [
        "erosion_per_head_day = -1.0",
        "erosion_per_head_day = 11.0",
        "erosion_per_head_day = nan",
        "erosion_per_head_day = 0.02\nannual_failure = 0.1",
    ] {
        let broken = land.replace("erosion_per_head_day = 0.02", replacement);
        assert_ne!(land, broken);
        let report = load_fixture(&[
            ("worldgen/river_valley.toml", &real_preset()),
            ("land/temperate_valley.toml", &broken),
        ]);
        assert!(!report.diagnostics.is_empty(), "{replacement}");
    }
}

/// A handcart's file (M8b slice CP), for the vehicle tests: no technique, skill or tool, so it
/// loads beside the real goods alone.
const HANDCART: &str = r#"
kind = "vehicle"
id = "core:vehicle/test_handcart"
name = "Handcart"
mode = "cart"
technique = ""
skill = ""
tool = ""
good = "core:good/timber"
material_kg = 60.0
labour_h = 40.0
crew = 2
payload_kg = 150.0
width_m = 0.9
life_years = 8.0
handling_kg_min = 10.0
tare_kg = 40.0
way_resistance = 0.02
trail_resistance = 0.05
pull_n = 200.0
power_w = 75.0
brake_grade = 0.15
"#;

#[test]
fn a_cart_names_its_mass_resistances_and_puller_and_no_boat_fields() {
    let preset = real_preset();
    let dugout = real("vehicle/dugout.toml");
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("vehicle/dugout.toml", &dugout),
        ("vehicle/test_handcart.toml", HANDCART),
    ]);
    assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
    let catalog = &report.registry.expect("loads").catalog;
    let cart = catalog
        .vehicles
        .iter()
        .find(|v| v.id == "core:vehicle/test_handcart")
        .expect("the handcart");
    assert_eq!(cart.mode, civ_agents::params::VehicleMode::Cart);
    let w = cart.wheels(150.0, 1.3);
    assert_eq!((w.mass_kg, w.width_m, w.pull_n), (190.0, 0.9, 200.0));
    assert_eq!((w.way_c, w.trail_c, w.brake_grade), (0.02, 0.05, 0.15));
    let boat = catalog
        .vehicles
        .iter()
        .find(|v| v.id == "core:vehicle/dugout")
        .expect("the dugout");
    assert_eq!(
        (boat.mode, boat.tare_kg),
        (civ_agents::params::VehicleMode::Boat, 0.0)
    );
    // Each mode's fields are its own: a cart with a draft, a boat with a puller, or a cart
    // without one, is refused and says why.
    for (file, from, to, says) in [
        (
            HANDCART,
            "brake_grade = 0.15",
            "brake_grade = 0.15\ndraft_m = 0.3",
            "`draft_m` is a boat's",
        ),
        (HANDCART, "pull_n = 200.0\n", "", "`pull_n` must be between"),
        (
            dugout.as_str(),
            "slack_share = 0.4",
            "slack_share = 0.4\npull_n = 200.0",
            "`pull_n` is a cart's",
        ),
        (
            dugout.as_str(),
            "mode = \"boat\"",
            "mode = \"sledge\"",
            "`boat`, `cart` or `rail`",
        ),
    ] {
        let broken = file.replacen(from, to, 1);
        assert_ne!(broken, file, "the edit applies");
        let (path, other) = if file == HANDCART {
            (
                "vehicle/test_handcart.toml",
                ("vehicle/dugout.toml", dugout.as_str()),
            )
        } else {
            (
                "vehicle/dugout.toml",
                ("vehicle/test_handcart.toml", HANDCART),
            )
        };
        let report = load_fixture(&[
            ("worldgen/river_valley.toml", &preset),
            (path, &broken),
            other,
        ]);
        assert!(
            report.diagnostics.iter().any(|d| d.message.contains(says)),
            "{says}: {:?}",
            report.diagnostics
        );
    }
}

#[test]
fn a_wagon_runs_on_rails_of_its_gauge_and_names_no_road_or_boat_fields() {
    // M10b slice DV (content API 168): a vehicle of mode `rail` names its rolling resistance on
    // track and its gauge, with a cart's mass and puller; never a cart's road resistances or a
    // boat's draft.
    let preset = real_preset();
    let wagon = real("vehicle/wagon.toml");
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("vehicle/wagon.toml", &wagon),
    ]);
    assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
    let catalog = &report.registry.expect("loads").catalog;
    let w = catalog
        .vehicles
        .iter()
        .find(|v| v.id == "core:vehicle/wagon")
        .expect("the wagon");
    assert_eq!(w.mode, civ_agents::params::VehicleMode::Rail);
    assert_eq!((w.rail_resistance, w.gauge_m), (0.005, 1.0));
    let wheels = w.rail_wheels(2000.0, 1.4);
    assert_eq!(
        (wheels.mass_kg, wheels.way_c, wheels.pull_n),
        (2500.0, 0.005, 200.0)
    );
    assert!(w.technique.is_some(), "made only under wooden railways");
    for (from, to, says) in [
        (
            "gauge_m = 1.0",
            "gauge_m = 1.0\nway_resistance = 0.02",
            "`way_resistance` is a cart's",
        ),
        (
            "gauge_m = 1.0",
            "gauge_m = 1.0\ndraft_m = 0.3",
            "`draft_m` is a boat's",
        ),
        ("gauge_m = 1.0\n", "", "`gauge_m` must be between"),
        (
            "rail_resistance = 0.005",
            "rail_resistance = 0.5",
            "`rail_resistance` must be",
        ),
    ] {
        let broken = wagon.replacen(from, to, 1);
        assert_ne!(broken, wagon, "the edit applies");
        let report = load_fixture(&[
            ("worldgen/river_valley.toml", &preset),
            ("vehicle/wagon.toml", &broken),
        ]);
        assert!(
            report.diagnostics.iter().any(|d| d.message.contains(says)),
            "{says}: {:?}",
            report.diagnostics
        );
    }
    // A cart with a gauge is refused.
    let cart = HANDCART.replacen("brake_grade = 0.15", "brake_grade = 0.15\ngauge_m = 1.0", 1);
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("vehicle/test_handcart.toml", &cart),
    ]);
    assert!(
        report
            .diagnostics
            .iter()
            .any(|d| d.message.contains("`gauge_m` is a wagon's")),
        "{:?}",
        report.diagnostics
    );
}

#[test]
fn a_locomotive_is_a_rail_vehicle_with_an_engine_burning_a_fuel() {
    // M10b slice DW (content API 170): a rail vehicle may name an `[engine]`: a good it burns
    // with `[fuel]`, the share of its heat turned to work and its top speed, in range. A wagon
    // has none; a cart with one is refused.
    let preset = real_preset();
    let engine = real("vehicle/locomotive.toml");
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("vehicle/locomotive.toml", &engine),
        ("vehicle/wagon.toml", &real("vehicle/wagon.toml")),
    ]);
    assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
    let catalog = &report.registry.expect("loads").catalog;
    let find = |id: &str| {
        catalog
            .vehicles
            .iter()
            .find(|v| v.id == id)
            .expect("the vehicle")
    };
    let l = find("core:vehicle/locomotive");
    assert_eq!(l.mode, civ_agents::params::VehicleMode::Rail);
    let e = l.engine.expect("it has an engine");
    let coal = catalog.goods.iter().position(|g| g.id == "core:good/coal");
    assert_eq!(Some(e.fuel), coal);
    assert_eq!((e.efficiency, e.top_speed_m_s), (0.03, 2.2));
    assert_eq!(
        (l.pull_n, l.power_w, l.tare_kg, l.gauge_m),
        (9810.0, 7500.0, 5000.0, 1.0)
    );
    assert!(!l.is_wagon() && find("core:vehicle/wagon").is_wagon());
    assert!(
        l.technique.is_some(),
        "made only by those who know the locomotive"
    );
    for (from, to, says) in [
        (
            "efficiency = 0.03",
            "efficiency = 0.9",
            "`engine.efficiency` must be between",
        ),
        (
            "top_speed_m_s = 2.2",
            "top_speed_m_s = 0.0",
            "`engine.top_speed_m_s` must be between",
        ),
        (
            "fuel = \"core:good/coal\"",
            "fuel = \"core:good/iron\"",
            "`engine.fuel` must name a good with `[fuel]`",
        ),
    ] {
        let broken = engine.replacen(from, to, 1);
        assert_ne!(broken, engine, "the edit applies");
        let report = load_fixture(&[
            ("worldgen/river_valley.toml", &preset),
            ("vehicle/locomotive.toml", &broken),
        ]);
        assert!(
            report.diagnostics.iter().any(|d| d.message.contains(says)),
            "{says}: {:?}",
            report.diagnostics
        );
    }
    // A cart with an engine is a motor vehicle since content API 205 (M11b, second part): it
    // loads, its engine kept (a boat's is refused: see the road engine's test).
    let cart = format!(
        "{HANDCART}\n[engine]\nfuel = \"core:good/coal\"\nefficiency = 0.03\ntop_speed_m_s = 2.2\n"
    );
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("vehicle/test_handcart.toml", &cart),
    ]);
    assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
    let catalog = &report.registry.as_ref().expect("content").catalog;
    let motor = catalog
        .vehicles
        .iter()
        .find(|v| v.id.ends_with("test_handcart"))
        .expect("the cart");
    assert!(motor.engine.is_some_and(|e| e.top_speed_m_s == 2.2));
}

#[test]
fn a_lamp_names_the_fuel_it_burns() {
    // M10b slice DU (content API 165): a tool may carry a `[light]` table naming a good it burns
    // and how much an hour, in range; only a tool gives light, and its fuel must be a good.
    let lamp = real("good/fat_lamp.toml");
    let fine = load_fixture(&[
        ("worldgen/river_valley.toml", &real_preset()),
        ("good/fat_lamp.toml", &lamp),
    ]);
    assert!(fine.diagnostics.is_empty(), "{:?}", fine.diagnostics);
    let catalog = &fine.registry.as_ref().expect("content").catalog;
    let index = |id: &str| catalog.goods.iter().position(|g| g.id == id);
    let light = catalog.goods[index("core:good/fat_lamp").expect("a lamp")]
        .light
        .expect("it gives light");
    assert_eq!(light.fuel, index("core:good/tallow"));
    assert!((light.kg_per_hour - 0.008).abs() < 1e-12);
    for (body, needle) in [
        (
            lamp.replace("kg_per_hour = 0.008", "kg_per_hour = 0.0"),
            "light.kg_per_hour",
        ),
        (
            lamp.replace("kg_per_hour = 0.008", "kg_per_hour = 2.0"),
            "light.kg_per_hour",
        ),
    ] {
        let report = load_fixture(&[
            ("worldgen/river_valley.toml", &real_preset()),
            ("good/fat_lamp.toml", &body),
        ]);
        assert_eq!(codes(&report), vec!["E3001"], "{needle}");
        assert!(report.diagnostics[0].message.contains(needle));
    }
    // Light from a good that is not a tool.
    let tallow = format!(
        "{}\n[light]\nfuel = \"core:good/tallow\"\nkg_per_hour = 0.01\n",
        real("good/tallow.toml")
    );
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &real_preset()),
        ("good/tallow.toml", &tallow),
    ]);
    assert_eq!(codes(&report), vec!["E3001"]);
    assert!(
        report.diagnostics[0]
            .message
            .contains("only a tool gives light")
    );
    // A fuel that is no good.
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &real_preset()),
        (
            "good/fat_lamp.toml",
            &lamp.replace("\"core:good/tallow\"", "\"core:good/whale_oil\""),
        ),
    ]);
    assert_eq!(codes(&report), vec!["E2006"]);
    assert!(
        report.diagnostics[0]
            .message
            .contains("core:good/whale_oil")
    );
}

#[test]
fn a_holder_names_the_gas_it_keeps_and_a_burner_its_piped_gas() {
    // M10b slice DY (content API 172): a fixed tool may carry a `[holder]` table naming a good it
    // keeps and how many kilograms, in range; a light may be `piped`, its fuel coming by a main.
    let holder = real("good/gas_holder.toml");
    let burner = real("good/gas_burner.toml");
    let fine = load_fixture(&[
        ("worldgen/river_valley.toml", &real_preset()),
        ("good/gas_holder.toml", &holder),
        ("good/gas_burner.toml", &burner),
    ]);
    assert!(fine.diagnostics.is_empty(), "{:?}", fine.diagnostics);
    let catalog = &fine.registry.as_ref().expect("content").catalog;
    let index = |id: &str| catalog.goods.iter().position(|g| g.id == id);
    let gas = index("core:good/coal_gas");
    let held = catalog.goods[index("core:good/gas_holder").expect("a holder")]
        .holder
        .expect("it holds");
    assert_eq!(held.good, gas);
    assert!((held.kg - 150.0).abs() < 1e-12);
    let light = catalog.goods[index("core:good/gas_burner").expect("a burner")]
        .light
        .expect("it gives light");
    assert_eq!(light.fuel, gas);
    assert!(light.piped && (light.kg_per_hour - 0.071).abs() < 1e-12);
    // The fat lamp's light is not piped.
    let lamp = catalog.goods[index("core:good/fat_lamp").expect("a lamp")]
        .light
        .expect("it gives light");
    assert!(!lamp.piped);
    // Gas burns at 40 MJ a kilogram; the core makes it from coal with coke left over.
    let gas_def = &catalog.goods[gas.expect("coal gas")];
    assert!((gas_def.fuel.expect("a fuel").mj_per_kg - 40.0).abs() < 1e-12);
    let coal = index("core:good/coal").expect("coal");
    let coke = index("core:good/coke").expect("coke");
    let make = catalog
        .recipes
        .iter()
        .find(|r| r.outputs.iter().any(|&(o, _)| Some(o) == gas))
        .expect("a recipe makes gas");
    assert!(make.inputs.iter().any(|&(i, _)| i == coal));
    assert!(make.outputs.iter().any(|&(o, _)| o == coke));
    for (body, needle) in [
        (holder.replace("kg = 150.0", "kg = 0.0"), "holder.kg"),
        (holder.replace("kg = 150.0", "kg = 200000.0"), "holder.kg"),
        (
            holder.replace("fixed = true", "fixed = false"),
            "only a fixed tool holds apart",
        ),
    ] {
        let report = load_fixture(&[
            ("worldgen/river_valley.toml", &real_preset()),
            ("good/gas_holder.toml", &body),
        ]);
        assert_eq!(codes(&report), vec!["E3001"], "{needle}");
        assert!(report.diagnostics[0].message.contains(needle));
    }
    // A held good that is no good.
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &real_preset()),
        (
            "good/gas_holder.toml",
            &holder.replace(
                "good = \"core:good/coal_gas\"",
                "good = \"core:good/marsh_gas\"",
            ),
        ),
    ]);
    assert_eq!(codes(&report), vec!["E2006"]);
    assert!(
        report.diagnostics[0]
            .message
            .contains("core:good/marsh_gas")
    );
}

#[test]
fn a_land_profile_says_what_a_line_of_current_takes_and_its_good_must_exist() {
    // M11a, third part (content API 202; ADR-0036 §3): the core strings copper lines at 110 V,
    // 0.62 kg and half an hour a metre, 0.001 ohms a metre out and back, passing 6 kW for forty
    // years.
    let reg = registry(load(&repo_content()));
    let w = reg.land.params.wire.expect("the core can lay lines");
    let copper = reg
        .catalog
        .goods
        .iter()
        .position(|g| g.id == "core:good/copper")
        .expect("copper");
    assert_eq!(w.good, copper);
    assert_eq!(
        (
            w.good_kg_m,
            w.lay_h_m,
            w.rating_kw,
            w.voltage_v,
            w.ohm_per_m,
            w.life_years
        ),
        (0.62, 0.5, 6.0, 110.0, 0.001, 40.0)
    );
    let preset = real_preset();
    let land = real("land/temperate_valley.toml").replace(
        "[wire]\ngood = \"core:good/copper\"",
        "[wire]\ngood = \"core:good/silver\"",
    );
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("land/temperate_valley.toml", &land),
    ]);
    assert_eq!(codes(&report), vec!["E2006"]);
    assert!(report.diagnostics[0].message.contains("core:good/silver"));
    let land = real("land/temperate_valley.toml").replace("voltage_v = 110.0", "voltage_v = 0.0");
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("land/temperate_valley.toml", &land),
    ]);
    assert!(
        report
            .diagnostics
            .iter()
            .any(|d| d.message.contains("wire.voltage_v")),
        "{:?}",
        report.diagnostics
    );
}

#[test]
fn a_land_profile_says_what_laying_a_gas_main_takes_and_its_good_must_exist() {
    // M10b slice DY, third part (content API 173): the core lays cast-iron mains at 25 kg and 3
    // hours a metre, carrying 6 kg of gas an hour.
    let reg = registry(load(&repo_content()));
    let g = reg.land.params.gas_main.expect("the core lays mains");
    let iron = reg
        .catalog
        .goods
        .iter()
        .position(|g| g.id == "core:good/iron")
        .expect("iron");
    assert_eq!(g.good, iron);
    assert_eq!((g.good_kg_m, g.lay_h_m, g.capacity_kg_h), (25.0, 3.0, 6.0));
    // And serves fifty years once laid (content API 174).
    assert_eq!(g.life_years, 50.0);
    let preset = real_preset();
    let land = real("land/temperate_valley.toml").replace(
        "[gas_main]\ngood = \"core:good/iron\"",
        "[gas_main]\ngood = \"core:good/lead_pipe\"",
    );
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("land/temperate_valley.toml", &land),
    ]);
    assert_eq!(codes(&report), vec!["E2006"]);
    assert!(
        report.diagnostics[0]
            .message
            .contains("core:good/lead_pipe")
    );
    let land =
        real("land/temperate_valley.toml").replace("capacity_kg_h = 6.0", "capacity_kg_h = 0.0");
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("land/temperate_valley.toml", &land),
    ]);
    assert!(
        report
            .diagnostics
            .iter()
            .any(|d| d.message.contains("gas_main.capacity_kg_h")),
        "{:?}",
        report.diagnostics
    );
}

#[test]
fn a_land_profile_says_what_laying_track_takes_and_its_good_must_exist() {
    // M10b slice DV, second part (content API 169): the core lays timber track at 50 kg and 1.5
    // hours a metre, grading at 2.3 hours a cubic metre over a bed 0.5 m wider than the gauge
    // each side, cut across ground up to 40 % (M10b slice DV, third part).
    let reg = registry(load(&repo_content()));
    let t = reg.land.params.track.expect("the core lays track");
    let timber = reg
        .catalog
        .goods
        .iter()
        .position(|g| g.id == "core:good/timber")
        .expect("timber");
    assert_eq!(t.good, timber);
    assert_eq!(
        (
            t.good_kg_m,
            t.lay_h_m,
            t.earth_h_m3,
            t.shoulder_m,
            t.search_grade
        ),
        (50.0, 1.5, 2.3, 0.5, 0.4)
    );
    let preset = real_preset();
    let land = real("land/temperate_valley.toml").replace(
        "[track]\ngood = \"core:good/timber\"",
        "[track]\ngood = \"core:good/iron_rail\"",
    );
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("land/temperate_valley.toml", &land),
    ]);
    assert_eq!(codes(&report), vec!["E2006"]);
    assert!(
        report.diagnostics[0]
            .message
            .contains("core:good/iron_rail")
    );
    let land = real("land/temperate_valley.toml").replace("lay_h_m = 1.5", "lay_h_m = 0.0");
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("land/temperate_valley.toml", &land),
    ]);
    assert!(
        report
            .diagnostics
            .iter()
            .any(|d| d.message.contains("`track.lay_h_m` must be above 0")),
        "{:?}",
        report
            .diagnostics
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
    );
}

#[test]
fn the_core_lets_a_polity_light_its_streets_by_a_lamplighter_against_dark_takings() {
    // M10b slice DY, fourth part (content API 175): the template answers takings after dark and
    // names an office; a household weighs it by `lit_guard`.
    use civ_agents::polity::{IssueKind, PolicyKind};
    let reg = registry(load(&repo_content()));
    let def = reg
        .catalog
        .policies
        .iter()
        .find(|p| p.id == "core:policy/yourselves_work_the_street_lamps")
        .expect("the street lamps template");
    assert_eq!(def.kind, PolicyKind::LightStreets);
    assert_eq!(def.answers, vec![IssueKind::DarkTakings]);
    // Its id sorts after every older template's (the school's, M10c slice EB, is newer).
    let newer = [
        "core:policy/yourselves_work_with_a_teacher",
        "core:policy/yourselves_work_with_carers_who_know",
        "core:policy/yourselves_work_without_meeting_the_sick",
        "core:policy/yourselves_write_down_the_sick",
        "core:policy/yourselves_yonder_with_middens",
        "core:policy/yourselves_zone_a_sickhouse",
        "core:policy/zealously_hear_the_bearer",
        "core:policy/zealously_issue_notes",
        "core:policy/zealously_pay_work_in_notes",
        "core:policy/zealously_tender_notes",
        "core:policy/zealously_withhold_redemption",
        "core:policy/zealously_write_against_forgery",
        "core:policy/zealously_yoke_the_homes_to_the_wire",
        "core:policy/zealously_zone_a_refuse_tip",
        "core:policy/zealously_zone_a_round_for_refuse",
        "core:policy/zealously_zone_a_sewer_to_the_river",
        "core:policy/zealously_zone_cased_steel",
        "core:policy/zestfully_draw_a_hearer_by_lot",
        "core:policy/zestfully_name_a_hearer_for_a_year",
        "core:policy/zestfully_take_the_watch_by_turns",
        "core:policy/zestfully_zone_a_covered_tip",
        "core:policy/zestfully_zone_the_stubble",
    ];
    assert!(
        reg.catalog
            .policies
            .iter()
            .all(|p| p.id <= def.id || newer.contains(&p.id.as_str()))
    );
    assert_eq!(reg.people.params.crime.lit_guard, 0.3);
}

#[test]
fn the_core_lets_a_polity_keep_a_school_for_households_untaught() {
    // M10c slice EB, third part (content API 181): the template answers households that could not
    // hold a fee to send a child to learn, and names an office.
    use civ_agents::polity::{IssueKind, PolicyKind};
    let reg = registry(load(&repo_content()));
    let def = reg
        .catalog
        .policies
        .iter()
        .find(|p| p.id == "core:policy/yourselves_work_with_a_teacher")
        .expect("the school template");
    assert_eq!(def.kind, PolicyKind::KeepSchool);
    assert_eq!(def.answers, vec![IssueKind::Untaught]);
    // Its id sorts after every older template's (the licence's, M10c slice EC, and keeping the
    // sick apart, EE, are newer).
    let newer = [
        "core:policy/yourselves_work_with_carers_who_know",
        "core:policy/yourselves_work_without_meeting_the_sick",
        "core:policy/yourselves_write_down_the_sick",
        "core:policy/yourselves_yonder_with_middens",
        "core:policy/yourselves_zone_a_sickhouse",
        "core:policy/zealously_hear_the_bearer",
        "core:policy/zealously_issue_notes",
        "core:policy/zealously_pay_work_in_notes",
        "core:policy/zealously_tender_notes",
        "core:policy/zealously_withhold_redemption",
        "core:policy/zealously_write_against_forgery",
        "core:policy/zealously_yoke_the_homes_to_the_wire",
        "core:policy/zealously_zone_a_refuse_tip",
        "core:policy/zealously_zone_a_round_for_refuse",
        "core:policy/zealously_zone_a_sewer_to_the_river",
        "core:policy/zealously_zone_cased_steel",
        "core:policy/zestfully_draw_a_hearer_by_lot",
        "core:policy/zestfully_name_a_hearer_for_a_year",
        "core:policy/zestfully_take_the_watch_by_turns",
        "core:policy/zestfully_zone_a_covered_tip",
        "core:policy/zestfully_zone_the_stubble",
    ];
    assert!(
        reg.catalog
            .policies
            .iter()
            .all(|p| p.id <= def.id || newer.contains(&p.id.as_str()))
    );
}

#[test]
fn letters_and_reckoning_are_techniques_nobody_brings_found_rarely_by_those_who_trade() {
    // M10c slice EC, first part (ADR-0035 §6): reckoning, then reading, then writing, each found
    // only by those who know the one before it, at trade; taught in groups, never in upbringing.
    let reg = registry(load(&repo_content()));
    let c = &reg.catalog;
    let index = |id: &str| c.technique_index(id).expect(id);
    let (reckoning, reading, writing) = (
        index("core:technique/reckoning"),
        index("core:technique/reading"),
        index("core:technique/writing"),
    );
    let trade = c
        .activities
        .iter()
        .position(|a| a.id == "core:activity/trade")
        .expect("trade");
    assert!(c.techniques[reckoning].requires.is_empty());
    assert_eq!(c.techniques[reading].requires, vec![vec![reckoning]]);
    assert_eq!(c.techniques[writing].requires, vec![vec![reading]]);
    for t in [reckoning, reading, writing] {
        let d = &c.techniques[t];
        assert_eq!(d.tried_in, vec![trade], "{}", d.id);
        assert!(!d.upbringing && d.group == 15, "{}", d.id);
        assert!(
            !reg.people
                .params
                .knowledge
                .founders
                .iter()
                .any(|&(f, _)| f == t),
            "founders do not bring {}",
            d.id
        );
    }
}

#[test]
fn the_core_lets_a_polity_licence_paid_carers_who_know_fluid_replacement() {
    // M10c slice EC, third part (content API 183): the template answers deaths in unknowing paid
    // care and asks fluid replacement of those paid to tend the sick.
    use civ_agents::polity::{IssueKind, PolicyKind};
    let reg = registry(load(&repo_content()));
    let def = reg
        .catalog
        .policies
        .iter()
        .find(|p| p.id == "core:policy/yourselves_work_with_carers_who_know")
        .expect("the licence template");
    assert_eq!(def.kind, PolicyKind::Licence);
    assert_eq!(def.answers, vec![IssueKind::UnknowingCare]);
    let licence = def.licence.as_ref().expect("its licence");
    assert_eq!(
        reg.catalog.techniques[licence.technique].id,
        "core:technique/fluid_replacement"
    );
    assert_eq!(licence.what, "fluid replacement");
    // Its id sorts after every older template's (keeping the sick apart, M10c slice EE, is
    // newer).
    let newer = [
        "core:policy/yourselves_work_without_meeting_the_sick",
        "core:policy/yourselves_write_down_the_sick",
        "core:policy/yourselves_yonder_with_middens",
        "core:policy/yourselves_zone_a_sickhouse",
        "core:policy/zealously_hear_the_bearer",
        "core:policy/zealously_issue_notes",
        "core:policy/zealously_pay_work_in_notes",
        "core:policy/zealously_tender_notes",
        "core:policy/zealously_withhold_redemption",
        "core:policy/zealously_write_against_forgery",
        "core:policy/zealously_yoke_the_homes_to_the_wire",
        "core:policy/zealously_zone_a_refuse_tip",
        "core:policy/zealously_zone_a_round_for_refuse",
        "core:policy/zealously_zone_a_sewer_to_the_river",
        "core:policy/zealously_zone_cased_steel",
        "core:policy/zestfully_draw_a_hearer_by_lot",
        "core:policy/zestfully_name_a_hearer_for_a_year",
        "core:policy/zestfully_take_the_watch_by_turns",
        "core:policy/zestfully_zone_a_covered_tip",
        "core:policy/zestfully_zone_the_stubble",
    ];
    assert!(
        reg.catalog
            .policies
            .iter()
            .all(|p| p.id <= def.id || newer.contains(&p.id.as_str()))
    );
}

#[test]
fn the_core_lets_a_polity_keep_the_sick_apart_after_a_death_of_contagion() {
    // M10c slice EE, first part (content API 187): the template answers deaths of a sickness
    // passing at home or in company, keeping a household apart two weeks past its last illness.
    use civ_agents::polity::{IssueKind, PolicyKind};
    let reg = registry(load(&repo_content()));
    let def = reg
        .catalog
        .policies
        .iter()
        .find(|p| p.id == "core:policy/yourselves_work_without_meeting_the_sick")
        .expect("the keep-apart template");
    assert_eq!(def.kind, PolicyKind::KeepApart);
    assert_eq!(def.answers, vec![IssueKind::Contagion]);
    let k = def.keep_apart.expect("its terms");
    assert_eq!(k.days_after, 14);
    assert!(k.cost_share > 0.0 && k.cost_share < 1.0);
    // Its id sorts after every older template's (the register's, M10c slice EE, is newer).
    let newer = [
        "core:policy/yourselves_write_down_the_sick",
        "core:policy/yourselves_yonder_with_middens",
        "core:policy/yourselves_zone_a_sickhouse",
        "core:policy/zealously_hear_the_bearer",
        "core:policy/zealously_issue_notes",
        "core:policy/zealously_pay_work_in_notes",
        "core:policy/zealously_tender_notes",
        "core:policy/zealously_withhold_redemption",
        "core:policy/zealously_write_against_forgery",
        "core:policy/zealously_yoke_the_homes_to_the_wire",
        "core:policy/zealously_zone_a_refuse_tip",
        "core:policy/zealously_zone_a_round_for_refuse",
        "core:policy/zealously_zone_a_sewer_to_the_river",
        "core:policy/zealously_zone_cased_steel",
        "core:policy/zestfully_draw_a_hearer_by_lot",
        "core:policy/zestfully_name_a_hearer_for_a_year",
        "core:policy/zestfully_take_the_watch_by_turns",
        "core:policy/zestfully_zone_a_covered_tip",
        "core:policy/zestfully_zone_the_stubble",
    ];
    assert!(
        reg.catalog
            .policies
            .iter()
            .all(|p| p.id <= def.id || newer.contains(&p.id.as_str()))
    );
}

#[test]
fn the_core_lets_a_polity_name_a_health_officer_who_can_write() {
    // M10c slice EE, second part (content API 188): an office for sickness at home, which only
    // one who knows how to write may hold.
    use civ_agents::polity::{IssueKind, PolicyKind};
    let reg = registry(load(&repo_content()));
    let def = reg
        .catalog
        .policies
        .iter()
        .find(|p| p.id == "core:policy/yourselves_write_down_the_sick")
        .expect("the register template");
    assert_eq!(def.kind, PolicyKind::KeepRegister);
    assert_eq!(def.answers, vec![IssueKind::Sickness]);
    let writing = reg
        .catalog
        .technique_index("core:technique/writing")
        .expect("writing");
    assert_eq!(def.holder_needs, Some(writing));
    let r = def.register.expect("its register");
    assert!(r.avoided_share > 0.0 && r.avoided_share < 1.0);
    // No other template asks a technique of its holder.
    assert!(
        reg.catalog
            .policies
            .iter()
            .filter(|p| p.id != def.id)
            .all(|p| p.holder_needs.is_none())
    );
    // Its id sorts after every older template's (clearing middens, M10c slice EE, is newer).
    let newer = [
        "core:policy/yourselves_yonder_with_middens",
        "core:policy/yourselves_zone_a_sickhouse",
        "core:policy/zealously_hear_the_bearer",
        "core:policy/zealously_issue_notes",
        "core:policy/zealously_pay_work_in_notes",
        "core:policy/zealously_tender_notes",
        "core:policy/zealously_withhold_redemption",
        "core:policy/zealously_write_against_forgery",
        "core:policy/zealously_yoke_the_homes_to_the_wire",
        "core:policy/zealously_zone_a_refuse_tip",
        "core:policy/zealously_zone_a_round_for_refuse",
        "core:policy/zealously_zone_a_sewer_to_the_river",
        "core:policy/zealously_zone_cased_steel",
        "core:policy/zestfully_draw_a_hearer_by_lot",
        "core:policy/zestfully_name_a_hearer_for_a_year",
        "core:policy/zestfully_take_the_watch_by_turns",
        "core:policy/zestfully_zone_a_covered_tip",
        "core:policy/zestfully_zone_the_stubble",
    ];
    assert!(
        reg.catalog
            .policies
            .iter()
            .all(|p| p.id <= def.id || newer.contains(&p.id.as_str()))
    );
}

#[test]
fn the_core_lets_a_polity_clear_middens_from_the_water() {
    // M10c slice EE, third part (content API 190): the template answers a suspected source and
    // asks households near the water to carry their middens 30 m from every source.
    use civ_agents::params::Behavior;
    use civ_agents::polity::{IssueKind, PolicyKind};
    let reg = registry(load(&repo_content()));
    let def = reg
        .catalog
        .policies
        .iter()
        .find(|p| p.id == "core:policy/yourselves_yonder_with_middens")
        .expect("the middens template");
    assert_eq!(def.kind, PolicyKind::ClearMiddens);
    assert_eq!(def.answers, vec![IssueKind::SourceSuspected]);
    let m = def.middens.expect("its terms");
    assert_eq!(m.distance_m, 30.0);
    assert!(m.keep_days >= 1 && m.carry_h > 0.0 && m.avoided_share > 0.0);
    assert!(
        reg.catalog
            .activities
            .iter()
            .any(|a| a.behavior == Behavior::Midden && a.daylight_only)
    );
    // Its id sorts after every older template's (the sickhouse's, M10c slice EE, is newer).
    let newer = [
        "core:policy/yourselves_zone_a_sickhouse",
        "core:policy/zealously_hear_the_bearer",
        "core:policy/zealously_issue_notes",
        "core:policy/zealously_pay_work_in_notes",
        "core:policy/zealously_tender_notes",
        "core:policy/zealously_withhold_redemption",
        "core:policy/zealously_write_against_forgery",
        "core:policy/zealously_yoke_the_homes_to_the_wire",
        "core:policy/zealously_zone_a_refuse_tip",
        "core:policy/zealously_zone_a_round_for_refuse",
        "core:policy/zealously_zone_a_sewer_to_the_river",
        "core:policy/zealously_zone_cased_steel",
        "core:policy/zestfully_draw_a_hearer_by_lot",
        "core:policy/zestfully_name_a_hearer_for_a_year",
        "core:policy/zestfully_take_the_watch_by_turns",
        "core:policy/zestfully_zone_a_covered_tip",
        "core:policy/zestfully_zone_the_stubble",
    ];
    assert!(
        reg.catalog
            .policies
            .iter()
            .all(|p| p.id <= def.id || newer.contains(&p.id.as_str()))
    );
}

#[test]
fn the_core_lets_a_polity_raise_a_sickhouse_where_the_sick_lay_untended() {
    // M10c slice EE, fourth part (content API 191): a building of its own use, raised together
    // against severe days untended.
    use civ_agents::polity::{IssueKind, PolicyKind};
    let reg = registry(load(&repo_content()));
    let def = reg
        .catalog
        .policies
        .iter()
        .find(|p| p.id == "core:policy/yourselves_zone_a_sickhouse")
        .expect("the sickhouse template");
    assert_eq!(def.kind, PolicyKind::RaiseBuilding);
    assert_eq!(def.answers, vec![IssueKind::Untended]);
    let program = def.raise.expect("what it raises").program;
    assert_eq!(reg.catalog.buildings[program].id, "core:building/sickhouse");
    assert_eq!(
        reg.catalog.buildings[program].use_,
        civ_land::PlotUse::Sickhouse
    );
    let newer = [
        "core:policy/zealously_hear_the_bearer",
        "core:policy/zealously_issue_notes",
        "core:policy/zealously_pay_work_in_notes",
        "core:policy/zealously_tender_notes",
        "core:policy/zealously_withhold_redemption",
        "core:policy/zealously_write_against_forgery",
        "core:policy/zealously_yoke_the_homes_to_the_wire",
        "core:policy/zealously_zone_a_refuse_tip",
        "core:policy/zealously_zone_a_round_for_refuse",
        "core:policy/zealously_zone_a_sewer_to_the_river",
        "core:policy/zealously_zone_cased_steel",
        "core:policy/zestfully_draw_a_hearer_by_lot",
        "core:policy/zestfully_name_a_hearer_for_a_year",
        "core:policy/zestfully_take_the_watch_by_turns",
        "core:policy/zestfully_zone_a_covered_tip",
        "core:policy/zestfully_zone_the_stubble",
    ];
    assert!(
        reg.catalog
            .policies
            .iter()
            .all(|p| p.id <= def.id || newer.contains(&p.id.as_str()))
    );
}

#[test]
fn the_core_has_smallpox_passing_at_home_and_in_company() {
    // M10c slice ED, first part (content API 184): the company route and its hazard.
    use civ_agents::params::DiseaseRoute;
    let reg = registry(load(&repo_content()));
    let i = reg
        .catalog
        .disease_index("core:disease/smallpox")
        .expect("smallpox");
    let d = &reg.catalog.diseases[i];
    assert_eq!(
        d.routes,
        vec![DiseaseRoute::Household, DiseaseRoute::Company]
    );
    assert!(d.company_hazard > 0.0 && d.household_hazard > 0.0);
    assert_eq!(d.symptomatic, 1.0);
    // Every other disease passes by no company.
    assert!(
        reg.catalog
            .diseases
            .iter()
            .filter(|x| x.id != d.id)
            .all(|x| !x.passes_by(DiseaseRoute::Company) && x.company_hazard == 0.0)
    );
}

#[test]
fn smallpox_may_be_given_by_variolation_which_nobody_brings() {
    // M10c slice ED, second part (content API 185): Jurin's 2.1/16.6, a technique tending finds.
    let reg = registry(load(&repo_content()));
    let c = &reg.catalog;
    let d = &c.diseases[c.disease_index("core:disease/smallpox").expect("smallpox")];
    let i = d.inoculation.expect("its inoculation");
    assert_eq!(c.techniques[i.technique].id, "core:technique/variolation");
    assert!((i.deaths - 2.1 / 16.6).abs() < 0.001, "{}", i.deaths);
    assert!(i.deaths < i.believed_take);
    assert!(
        !reg.people
            .params
            .knowledge
            .founders
            .iter()
            .any(|&(t, _)| t == i.technique)
    );
    // No other disease may be given on purpose.
    assert!(
        c.diseases
            .iter()
            .filter(|x| x.id != d.id)
            .all(|x| x.inoculation.is_none())
    );
}

#[test]
fn smallpox_may_be_vaccinated_against_with_matter_only_its_knowers_make() {
    // M10c slice ED, third part (content API 186): about 95%, whole 3-5 years (05-05 §2.1).
    let reg = registry(load(&repo_content()));
    let c = &reg.catalog;
    let d = &c.diseases[c.disease_index("core:disease/smallpox").expect("smallpox")];
    let v = d.vaccination.expect("its vaccination");
    assert_eq!(c.techniques[v.technique].id, "core:technique/vaccination");
    assert_eq!(c.goods[v.good].id, "core:good/vaccine_matter");
    assert!((v.efficacy - 0.95).abs() < 1e-9);
    assert_eq!(v.full_years, [3.0, 5.0]);
    // Found only by one who knows variolation, and brought by nobody.
    let variolation = c
        .technique_index("core:technique/variolation")
        .expect("variolation");
    assert_eq!(c.techniques[v.technique].requires, vec![vec![variolation]]);
    assert!(
        !reg.people
            .params
            .knowledge
            .founders
            .iter()
            .any(|&(t, _)| t == v.technique)
    );
    // Its matter is made by one recipe, which its knowers alone work, and spoils in days.
    let makes: Vec<_> = c
        .recipes
        .iter()
        .filter(|r| r.outputs.iter().any(|&(g, _)| g == v.good))
        .collect();
    assert_eq!(makes.len(), 1);
    assert_eq!(makes[0].technique, Some(v.technique));
    assert!(c.goods[v.good].half_life_days > 0.0 && c.goods[v.good].half_life_days < 30.0);
    // No other disease may be vaccinated against.
    assert!(
        c.diseases
            .iter()
            .filter(|x| x.id != d.id)
            .all(|x| x.vaccination.is_none())
    );
}

#[test]
fn policy_templates_keep_their_places() {
    // A saved law and hearth talk about a question name a template by its place in id order, so
    // a new template's id must sort after every older one's: this list is only ever appended to.
    let reg = registry(load(&repo_content()));
    let ids: Vec<&str> = reg.catalog.policies.iter().map(|p| p.id.as_str()).collect();
    let kept = [
        "core:policy/against_raiding",
        "core:policy/against_taking",
        "core:policy/amend_custom",
        "core:policy/close_the_custom",
        "core:policy/common_store",
        "core:policy/curfew",
        "core:policy/debts_heard",
        "core:policy/debts_heard_time",
        "core:policy/duty_on_tools",
        "core:policy/duty_on_tools_collected",
        "core:policy/embargo",
        "core:policy/enclose",
        "core:policy/hear_by_elders",
        "core:policy/hear_by_panel",
        "core:policy/hearer_by_precedent",
        "core:policy/keep_store",
        "core:policy/keep_watch",
        "core:policy/lend_from_store",
        "core:policy/licence_tools",
        "core:policy/limit_daylight_work",
        "core:policy/limit_levy",
        "core:policy/mint",
        "core:policy/mint_light",
        "core:policy/name_a_hearer",
        "core:policy/pay_work",
        "core:policy/recognize_organization",
        "core:policy/repeal",
        "core:policy/seat_a_council",
        "core:policy/send_band",
        "core:policy/staple_tools",
        "core:policy/wild_ground",
        "core:policy/word_given",
        "core:policy/works_crossing",
        "core:policy/works_source_closed",
        "core:policy/works_well",
        "core:policy/works_wet_bank",
        "core:policy/works_wet_bank_kept",
        "core:policy/works_wrought_roofs",
        "core:policy/works_wrought_spacing",
        "core:policy/works_wrought_walls",
        "core:policy/works_wrought_wells",
        "core:policy/works_wrought_worked_fires",
        "core:policy/year_of_peace",
        "core:policy/yoke_of_a_held_village",
        "core:policy/your_turn_keeping_the_store",
        "core:policy/your_year_keeping_the_store",
        "core:policy/yours_to_clear_a_passing_place",
        "core:policy/yours_to_plan_the_ground",
        "core:policy/yours_to_stay_low",
        "core:policy/yours_to_tie_the_walls",
        "core:policy/yourselves_raise_a_storehouse",
        "core:policy/yourselves_roof_a_hall",
        "core:policy/yourselves_watch_from_a_tower",
        "core:policy/yourselves_work_a_line_to_the_pit",
        "core:policy/yourselves_work_the_street_lamps",
        "core:policy/yourselves_work_with_a_teacher",
        "core:policy/yourselves_work_with_carers_who_know",
        "core:policy/yourselves_work_without_meeting_the_sick",
        "core:policy/yourselves_write_down_the_sick",
        "core:policy/yourselves_yonder_with_middens",
        "core:policy/yourselves_zone_a_sickhouse",
        "core:policy/zealously_hear_the_bearer",
        "core:policy/zealously_issue_notes",
        "core:policy/zealously_pay_work_in_notes",
        "core:policy/zealously_tender_notes",
        "core:policy/zealously_withhold_redemption",
        "core:policy/zealously_write_against_forgery",
        "core:policy/zealously_yoke_the_homes_to_the_wire",
        "core:policy/zealously_zone_a_refuse_tip",
        "core:policy/zealously_zone_a_round_for_refuse",
        "core:policy/zealously_zone_a_sewer_to_the_river",
    ];
    assert!(
        ids.starts_with(&kept),
        "a template's id sorts before an older one's: {ids:?}"
    );
}

#[test]
fn the_core_lets_a_polity_carry_refuse_to_a_tip() {
    // M11f, second part (content API 210; ADR-0038 §3): the template answers a suspected source
    // and heaps grown large beside others' homes, and names a tip 30 m from every source and home
    // that households carry their heaps to at most every 30 days.
    use civ_agents::polity::{IssueKind, PolicyKind};
    let reg = registry(load(&repo_content()));
    let def = reg
        .catalog
        .policies
        .iter()
        .find(|p| p.id == "core:policy/zealously_zone_a_refuse_tip")
        .expect("the tip template");
    assert_eq!(def.kind, PolicyKind::RefuseToTip);
    // And a full tip (content API 242; ADR-0038's amendment of 2026-11-30): its ground raised
    // 2 m holds it, refuse reckoned loose at 220 kg a cubic metre.
    assert_eq!(
        def.answers,
        vec![
            IssueKind::SourceSuspected,
            IssueKind::HeapsNear,
            IssueKind::TipFull
        ]
    );
    assert!(def.middens.is_none());
    let t = def.tip.expect("its terms");
    assert_eq!((t.from_m, t.every_days), (30.0, 30));
    assert_eq!((t.heap_kg, t.heap_near_m), (500.0, 30.0));
    assert_eq!((t.fill_m, t.loose_kg_m3), (2.0, 220.0));
    assert!(t.carry_h > 0.0 && t.avoided_share > 0.0);
    // Its id sorts after every older template's (the refuse round's, M11f third part, is newer).
    let newer = [
        "core:policy/zealously_zone_a_round_for_refuse",
        "core:policy/zealously_zone_a_sewer_to_the_river",
        "core:policy/zealously_zone_cased_steel",
        "core:policy/zestfully_draw_a_hearer_by_lot",
        "core:policy/zestfully_name_a_hearer_for_a_year",
        "core:policy/zestfully_take_the_watch_by_turns",
        "core:policy/zestfully_zone_a_covered_tip",
        "core:policy/zestfully_zone_the_stubble",
    ];
    assert!(
        reg.catalog
            .policies
            .iter()
            .all(|p| p.id <= def.id || newer.contains(&p.id.as_str()))
    );
}

#[test]
fn a_tip_template_needs_its_terms_and_only_it_has_them() {
    // ADR-0038 §3: `tip` only for `refuse_to_tip`, which must have it, within its bounds.
    let base = |does: &str, tip: &str| {
        format!(
            "kind = \"policy\"\nid = \"core:policy/t\"\nname = \"T\"\ndescription = \"T.\"\n\
             does = \"{does}\"\nanswers = [\"heaps_near\"]\n{tip}"
        )
    };
    let terms = "[tip]\nfrom_m = 30.0\nevery_days = 30\ncarry_h = 1.0\navoided_share = 0.2\n\
                 heap_kg = 500.0\nheap_near_m = 30.0\nfill_m = 2.0\nloose_kg_m3 = 220.0\n";
    let preset = real_preset();
    let ok = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("policy/t.toml", &base("refuse_to_tip", terms)),
    ]);
    assert!(ok.diagnostics.is_empty(), "{:?}", ok.diagnostics);
    for (does, tip) in [
        ("refuse_to_tip", String::new()),
        ("clear_middens", terms.to_owned()),
        (
            "refuse_to_tip",
            terms.replace("every_days = 30", "every_days = 0"),
        ),
        (
            "refuse_to_tip",
            terms.replace("from_m = 30.0", "from_m = 0.0"),
        ),
        // Content API 242: a fill and a loose density within their bounds, both required.
        (
            "refuse_to_tip",
            terms.replace("fill_m = 2.0", "fill_m = 0.0"),
        ),
        (
            "refuse_to_tip",
            terms.replace("loose_kg_m3 = 220.0", "loose_kg_m3 = 5000.0"),
        ),
    ] {
        let bad = load_fixture(&[
            ("worldgen/river_valley.toml", &preset),
            ("policy/t.toml", &base(does, &tip)),
        ]);
        assert!(
            bad.diagnostics.iter().any(|d| d.message.contains("tip")),
            "{does} with {tip:?}: {:?}",
            bad.diagnostics
        );
    }
    // Content API 242: the fill is required.
    let bad = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        (
            "policy/t.toml",
            &base("refuse_to_tip", &terms.replace("fill_m = 2.0\n", "")),
        ),
    ]);
    assert!(
        bad.diagnostics
            .iter()
            .any(|d| d.message.contains("missing field `fill_m`")),
        "{:?}",
        bad.diagnostics
    );
}

#[test]
fn the_core_lets_a_polity_run_a_refuse_round_by_law() {
    // M11f, third part (content API 211; ADR-0038 §4): the template answers a suspected source
    // and heaps grown large beside others' homes, and runs a round every 7 days.
    use civ_agents::polity::{IssueKind, PolicyKind};
    let reg = registry(load(&repo_content()));
    let def = reg
        .catalog
        .policies
        .iter()
        .find(|p| p.id == "core:policy/zealously_zone_a_round_for_refuse")
        .expect("the round template");
    assert_eq!(def.kind, PolicyKind::CollectRefuse);
    assert_eq!(
        def.answers,
        vec![IssueKind::SourceSuspected, IssueKind::HeapsNear]
    );
    assert!(def.tip.is_none());
    let r = def.round.expect("its terms");
    assert_eq!(r.every_days, 7);
    assert!(r.round_h > 0.0);
    // Its id sorts after every older template's (the sewer's, ADR-0041, is newer).
    let newer = [
        "core:policy/zealously_zone_a_sewer_to_the_river",
        "core:policy/zealously_zone_cased_steel",
        "core:policy/zestfully_draw_a_hearer_by_lot",
        "core:policy/zestfully_name_a_hearer_for_a_year",
        "core:policy/zestfully_take_the_watch_by_turns",
        "core:policy/zestfully_zone_a_covered_tip",
        "core:policy/zestfully_zone_the_stubble",
    ];
    assert!(
        reg.catalog
            .policies
            .iter()
            .all(|p| p.id <= def.id || newer.contains(&p.id.as_str()))
    );
}

#[test]
fn a_round_template_needs_its_terms_and_only_it_has_them() {
    // ADR-0038 §4: `round` only for `collect_refuse`, which must have it, within its bounds.
    let base = |does: &str, round: &str| {
        format!(
            "kind = \"policy\"\nid = \"core:policy/t\"\nname = \"T\"\ndescription = \"T.\"\n\
             does = \"{does}\"\nanswers = [\"heaps_near\"]\n{round}"
        )
    };
    let terms = "[round]\nevery_days = 7\nround_h = 4.0\n";
    let preset = real_preset();
    let ok = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("policy/t.toml", &base("collect_refuse", terms)),
    ]);
    assert!(ok.diagnostics.is_empty(), "{:?}", ok.diagnostics);
    for (does, round) in [
        ("collect_refuse", String::new()),
        ("clear_middens", terms.to_owned()),
        (
            "collect_refuse",
            terms.replace("every_days = 7", "every_days = 0"),
        ),
        (
            "collect_refuse",
            terms.replace("round_h = 4.0", "round_h = 25.0"),
        ),
    ] {
        let bad = load_fixture(&[
            ("worldgen/river_valley.toml", &preset),
            ("policy/t.toml", &base(does, &round)),
        ]);
        assert!(
            bad.diagnostics.iter().any(|d| d.message.contains("round")),
            "{does} with {round:?}: {:?}",
            bad.diagnostics
        );
    }
}

#[test]
fn bearer_heard_hears_notes_refused_and_imposes_what_is_owed() {
    // M10d slice EI, third part (content API 195): the template answers notes refused at their
    // keeper's door, and a finding imposes what is still owed, as debts heard does for loans.
    use civ_agents::polity::{DebtRemedy, IssueKind, PolicyKind};
    let reg = registry(load(&repo_content()));
    let def = reg
        .catalog
        .policies
        .iter()
        .find(|p| p.id == "core:policy/zealously_hear_the_bearer")
        .expect("the bearer heard template");
    assert_eq!(def.kind, PolicyKind::BearerHeard);
    assert_eq!(def.answers, vec![IssueKind::NotesRefused]);
    let d = def.debts.expect("its remedy");
    assert_eq!(d.remedy, DebtRemedy::Imposed);
    assert_eq!(d.share, 1.0);
}

#[test]
fn a_store_issues_notes_redeemable_for_grain_and_pays_work_in_them() {
    // M10d slice EJ (content API 196): notes issued answer work unpaid, up to a ceiling of pieces
    // out, each redeemed for a kilogram of grain less Sichuan's 3 % fee; a law of pay for common
    // work pays in notes.
    use civ_agents::polity::{IssueKind, PolicyKind};
    let reg = registry(load(&repo_content()));
    let c = &reg.catalog;
    let find = |id: &str| c.policies.iter().find(|p| p.id == id).expect(id);
    let issue = find("core:policy/zealously_issue_notes");
    assert_eq!(issue.kind, PolicyKind::IssueNotes);
    assert_eq!(issue.answers, vec![IssueKind::WorkUnpaid]);
    let n = issue.notes.expect("its terms");
    assert!(n.ceiling > 0.0);
    let (good, kg) = n.redeem.expect("redeemable");
    assert_eq!(c.goods[good].id, "core:good/grain");
    assert_eq!(kg, 1.0);
    assert!((n.fee - 0.03).abs() < 1e-6);
    assert_eq!(n.dues_per_kg, 1.0, "its store takes its own notes for dues");
    let pay = find("core:policy/zealously_pay_work_in_notes");
    assert_eq!(pay.kind, PolicyKind::PayWork);
    assert_eq!(pay.answers, vec![IssueKind::WorkUnpaid]);
    // Third part: legal tender answers loans unpaid; redemption suspended answers the store's
    // refusals.
    let tender = find("core:policy/zealously_tender_notes");
    assert_eq!(tender.kind, PolicyKind::LegalTender);
    assert_eq!(tender.answers, vec![IssueKind::DebtsUnpaid]);
    let suspend = find("core:policy/zealously_withhold_redemption");
    assert_eq!(suspend.kind, PolicyKind::SuspendRedemption);
    assert_eq!(suspend.answers, vec![IssueKind::StoreNotesRefused]);
    assert_eq!(
        c.goods[pay.pay.expect("its rate").good].id,
        "core:good/note"
    );
}

#[test]
fn a_note_is_made_by_writing_and_a_false_one_takes_a_quarter_hour() {
    // M10d slice EK (content API 199): writing makes a note and tells a false one; a false piece
    // takes a quarter of an hour (a design prior).
    let reg = registry(load(&repo_content()));
    let c = &reg.catalog;
    let note = c
        .goods
        .iter()
        .find(|g| g.id == "core:good/note")
        .and_then(|g| g.money.as_ref())
        .expect("the note is money");
    let writing = note.assay.expect("its making technique");
    assert_eq!(c.techniques[writing].id, "core:technique/writing");
    assert!((note.forge_h - 0.25).abs() < 1e-9);
}

#[test]
fn a_law_against_counterfeiting_answers_false_notes_found_and_always_owes_something() {
    // M10d slice EK, third part (content API 200): its bundles are a law against taking's without
    // restitution alone, as nothing was taken from the household that found the false pieces.
    use civ_agents::polity::{IssueKind, PolicyKind};
    let reg = registry(load(&repo_content()));
    let law = reg
        .catalog
        .policies
        .iter()
        .find(|p| p.id == "core:policy/zealously_write_against_forgery")
        .expect("the template");
    assert_eq!(law.kind, PolicyKind::AgainstCounterfeiting);
    assert_eq!(law.answers, vec![IssueKind::FalseNotesFound]);
    assert_eq!(law.bundles.len(), 3);
    assert!(law.bundles.iter().all(|b| b.compensation_days > 0.0));
    assert!(law.bundles.iter().any(|b| b.exile));
}

#[test]
fn an_engine_may_name_the_one_fuel_it_burns_and_the_core_gas_engine_burns_coal_gas() {
    // M11b, first part (content API 204; ADR-0036 §7): `[power] fuel` names the good an engine
    // burns; only an engine names one, and the good must exist. The core's gas engine burns coal
    // gas at 12 %, 3 kW; the atmospheric engine names none, burning any fuel by its heat.
    let reg = registry(load(&repo_content()));
    let index = |id: &str| reg.catalog.goods.iter().position(|g| g.id == id);
    let engine = reg.catalog.goods[index("core:good/gas_engine").expect("a gas engine")]
        .power
        .expect("it delivers power");
    assert_eq!(engine.fuel, index("core:good/coal_gas"));
    assert_eq!((engine.rated_kw, engine.efficiency), (3.0, 0.12));
    let old = reg.catalog.goods[index("core:good/atmospheric_engine").expect("an engine")]
        .power
        .expect("it delivers power");
    assert_eq!(old.fuel, None);
    let body = real("good/gas_engine.toml");
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &real_preset()),
        (
            "good/gas_engine.toml",
            &body.replace("core:good/coal_gas", "core:good/marsh_gas"),
        ),
    ]);
    assert_eq!(codes(&report), vec!["E2006"]);
    assert!(
        report.diagnostics[0]
            .message
            .contains("core:good/marsh_gas")
    );
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &real_preset()),
        (
            "good/gas_engine.toml",
            &body.replace("source = \"fuel\"", "source = \"water\""),
        ),
    ]);
    assert_eq!(codes(&report), vec!["E3001"]);
    assert!(report.diagnostics[0].message.contains("power.fuel"));
}

#[test]
fn a_cart_may_carry_an_engine_and_the_core_road_engine_burns_coal() {
    // M11b, second part (content API 205; ADR-0036 §7): an `[engine]` is a rail vehicle's or a
    // cart's, never a boat's.
    let reg = registry(load(&repo_content()));
    let v = reg
        .catalog
        .vehicle_index("core:vehicle/road_engine")
        .map(|i| reg.catalog.vehicles[i].clone())
        .expect("a road engine");
    let coal = reg
        .catalog
        .goods
        .iter()
        .position(|g| g.id == "core:good/coal")
        .expect("coal");
    let e = v.engine.expect("an engine");
    assert_eq!(v.mode, civ_agents::params::VehicleMode::Cart);
    assert_eq!((e.fuel, e.efficiency, e.top_speed_m_s), (coal, 0.05, 2.2));
    let dugout = real("vehicle/dugout.toml");
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &real_preset()),
        (
            "vehicle/dugout.toml",
            &format!(
                "{dugout}\n[engine]\nfuel = \"core:good/coal\"\nefficiency = 0.05\ntop_speed_m_s = 2.0\n"
            ),
        ),
    ]);
    assert!(
        report
            .diagnostics
            .iter()
            .any(|d| d.message.contains("not a boat's")),
        "{:?}",
        report.diagnostics
    );
}

#[test]
fn the_core_lets_a_polity_lay_a_sewer_to_the_river() {
    // ADR-0041 §1-§4 (content API 213): the template answers a suspected source and heaps near
    // homes, with its terms and goods resolved.
    use civ_agents::polity::{IssueKind, PolicyKind};
    let reg = registry(load(&repo_content()));
    let def = reg
        .catalog
        .policies
        .iter()
        .find(|p| p.id == "core:policy/zealously_zone_a_sewer_to_the_river")
        .expect("the sewer template");
    assert_eq!(def.kind, PolicyKind::LaySewer);
    assert_eq!(
        def.answers,
        vec![IssueKind::SourceSuspected, IssueKind::HeapsNear]
    );
    let s = def.sewer.as_ref().expect("its terms");
    let good = |id: &str| reg.catalog.goods.iter().position(|g| g.id == id);
    assert_eq!(
        s.walls,
        vec![
            good("core:good/brick").expect("brick"),
            good("core:good/stone").expect("stone")
        ]
    );
    assert_eq!(s.binders.len(), 2);
    assert_eq!((s.fall, s.settle_share, s.connect_h), (0.002, 0.5, 0.0));
    // Its farm takes 100 people's discharge a hectare (ADR-0044 §4; content API 222).
    assert_eq!(s.farm_people_ha, 100.0);
    // It silts a fiftieth of what enters, a metre blocks at 20 kg, and clearing a tonne takes 10
    // hours (ADR-0044 §5; content API 223), design priors.
    assert_eq!(
        (s.deposit_share, s.block_kg_m, s.clear_h_t),
        (0.02, 20.0, 10.0)
    );
    // Its worn walls leak a tenth of what passes a kilometre at full wear (content API 231;
    // research 12-11 §4), an estimate.
    assert_eq!(s.leak_per_km, 0.1);
    // Its invert lies 2.8 m down, below which a water table takes groundwater in (content API
    // 232; research 12-11 §2), an estimate.
    assert_eq!(s.depth_m, 2.8);
    assert_eq!(s.tank, good("core:good/settling_tank"));
    assert_eq!(s.sludge, good("core:good/sludge"));
    // Its id sorts after every older template's (the protection rule's, ADR-0037 §5, is newer).
    let newer = [
        "core:policy/zealously_zone_cased_steel",
        "core:policy/zestfully_draw_a_hearer_by_lot",
        "core:policy/zestfully_name_a_hearer_for_a_year",
        "core:policy/zestfully_take_the_watch_by_turns",
        "core:policy/zestfully_zone_a_covered_tip",
        "core:policy/zestfully_zone_the_stubble",
    ];
    assert!(
        reg.catalog
            .policies
            .iter()
            .all(|p| p.id <= def.id || newer.contains(&p.id.as_str()))
    );
}

#[test]
fn a_sewer_template_needs_its_terms_and_only_it_has_them() {
    // ADR-0041 §1: `sewer` only for `lay_sewer`, which must have it, within its bounds.
    let base = |does: &str, sewer: &str| {
        format!(
            "kind = \"policy\"\nid = \"core:policy/t\"\nname = \"T\"\ndescription = \"T.\"\n\
             does = \"{does}\"\nanswers = [\"heaps_near\"]\n{sewer}"
        )
    };
    let terms = "[sewer]\nwalls = [\"core:good/x\"]\nwalls_kg_m = 1000.0\nbinders = \
                 [\"core:good/y\"]\nbinder_kg_m = 50.0\nlay_h_m = 10.0\nfall = 0.002\n\
                 capacity_kg_day = 1000.0\nlife_years = 50.0\nconnect_h = 0.0\n\
                 avoided_share = 0.2\nsettle_share = 0.5\n";
    let preset = real_preset();
    for (does, sewer, says) in [
        ("lay_sewer", String::new(), "needs a `sewer` table"),
        ("clear_middens", terms.to_owned(), "`sewer` is for"),
        (
            "lay_sewer",
            terms.replace("fall = 0.002", "fall = 0.0"),
            "`sewer.fall` must be between",
        ),
        (
            "lay_sewer",
            terms.replace("settle_share = 0.5", "settle_share = 2.0"),
            "`sewer.settle_share` must be between",
        ),
        (
            "lay_sewer",
            format!("{terms}farm_people_ha = -1.0\n"),
            "`sewer.farm_people_ha` must be between",
        ),
        (
            "lay_sewer",
            format!("{terms}deposit_share = 1.5\nblock_kg_m = 20.0\nclear_h_t = 10.0\n"),
            "`sewer.deposit_share` must be between",
        ),
        (
            "lay_sewer",
            format!("{terms}deposit_share = 0.02\nclear_h_t = 10.0\n"),
            "needs `block_kg_m` and `clear_h_t` above 0",
        ),
        (
            "lay_sewer",
            format!("{terms}deposit_share = 0.02\nblock_kg_m = 20.0\nclear_h_t = 5000.0\n"),
            "`sewer.clear_h_t` must be between",
        ),
        (
            "lay_sewer",
            format!("{terms}leak_per_km = 1.5\n"),
            "`sewer.leak_per_km` must be between",
        ),
        (
            "lay_sewer",
            format!("{terms}depth_m = -1.0\n"),
            "`sewer.depth_m` must be between",
        ),
    ] {
        let bad = load_fixture(&[
            ("worldgen/river_valley.toml", &preset),
            ("policy/t.toml", &base(does, &sewer)),
        ]);
        assert!(
            bad.diagnostics.iter().any(|d| d.message.contains(says)),
            "{does} with {sewer:?}: {:?}",
            bad.diagnostics
        );
    }
    // Goods it names must exist.
    let bad = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("policy/t.toml", &base("lay_sewer", terms)),
    ]);
    assert!(
        bad.diagnostics
            .iter()
            .any(|d| d.message.contains("core:good/x")),
        "{:?}",
        bad.diagnostics
    );
}

#[test]
fn a_program_offering_a_steel_skeleton_may_rise_to_twelve_storeys() {
    // ADR-0042 §3: a skeleton of frame version 4 rises to twelve storeys; a program that offers
    // one may allow them, and no program more, nor one without a skeleton more than four.
    let preset = real_preset();
    let storeys_said = |file: &str, from: &str, to: &str| {
        let real = real(file);
        let body = real.replace(from, to);
        assert_ne!(body, real, "the edit applies");
        let report = load_fixture(&[("worldgen/river_valley.toml", &preset), (file, &body)]);
        report
            .diagnostics
            .iter()
            .any(|d| d.message.contains("`frame.storeys`"))
    };
    assert!(!storeys_said(
        "building/workshop.toml",
        "storeys = [1, 1]",
        "storeys = [1, 12]"
    ));
    assert!(storeys_said(
        "building/workshop.toml",
        "storeys = [1, 1]",
        "storeys = [1, 13]"
    ));
    assert!(storeys_said(
        "building/longhouse.toml",
        "storeys = [1, 2]",
        "storeys = [1, 5]"
    ));
}

#[test]
fn a_passenger_lift_is_a_fixed_tool_of_a_far_technique_on_the_skeleton_and_an_engine() {
    // ADR-0042 §2 (content API 215): a lift's figures, its technique and its recipe and activity.
    let root = civ_content::find_content_root(std::path::Path::new(env!("CARGO_MANIFEST_DIR")))
        .expect("content root");
    let catalog = civ_content::load(&root).registry.expect("loads").catalog;
    let g = catalog
        .goods
        .iter()
        .find(|g| g.id == "core:good/lift")
        .expect("the lift");
    let lift = g.lift.expect("a lift's figures");
    assert_eq!(
        (
            lift.rated_kg,
            lift.speed_ms,
            lift.drive_kw,
            lift.stop_s,
            lift.shaft_m2
        ),
        (630.0, 1.0, 7.5, 10.0, 7.0)
    );
    // A fixed tool no work needs and nobody wants: only a household given or making one holds it.
    assert!(
        g.tool
            .as_ref()
            .is_some_and(|t| t.fixed && t.per_worker == 0.0)
    );
    let t = &catalog.techniques[catalog
        .technique_index("core:technique/passenger_lift")
        .expect("the technique")];
    let named = |id: &str| {
        catalog
            .techniques
            .iter()
            .position(|t| t.id == id)
            .expect(id)
    };
    let skeleton = named("core:technique/skeleton_frame");
    assert_eq!(t.requires.len(), 3);
    assert!(
        t.requires
            .iter()
            .all(|r| r.contains(&skeleton) && r.len() == 2)
    );
    assert!(
        t.requires
            .iter()
            .any(|r| r.contains(&named("core:technique/dynamo")))
    );
    assert!(t.e50_h >= 100_000.0, "a far technique");
    let recipe = catalog
        .recipes
        .iter()
        .position(|r| r.id == "core:recipe/build_lift")
        .expect("its recipe");
    assert!(catalog.activities.iter().any(|a| a.recipe == Some(recipe)));
    // Figures out of range, or a lift that is not a fixed tool, are refused.
    let real_lift = real("good/lift.toml");
    for (from, to, needle) in [
        ("speed_ms = 1.0", "speed_ms = 0.0", "`lift.speed_ms`"),
        ("shaft_m2 = 7.0", "shaft_m2 = -7.0", "`lift.shaft_m2`"),
        (
            "fixed = true",
            "fixed = false",
            "`[lift]` needs `[tool] fixed = true`",
        ),
    ] {
        let body = real_lift.replace(from, to);
        assert_ne!(body, real_lift, "{needle}: the edit applies");
        let report = load_fixture(&[
            ("worldgen/river_valley.toml", &real_preset()),
            ("good/lift.toml", &body),
        ]);
        assert!(
            report
                .diagnostics
                .iter()
                .any(|d| d.message.contains(needle)),
            "{needle}: {:?}",
            report.diagnostics
        );
    }
}

/// The core's protection rule (ADR-0037 §5): a new steel frame cased against fire for an hour,
/// answering fires remembered, put forward by one who knows the steel skeleton.
#[test]
fn the_core_lets_a_polity_ask_new_steel_frames_be_cased_against_fire() {
    let reg = registry(load(&repo_content()));
    let def = reg
        .catalog
        .policies
        .iter()
        .find(|p| p.id == "core:policy/zealously_zone_cased_steel")
        .expect("the protection template");
    use civ_agents::polity::{IssueKind, PolicyKind};
    assert_eq!(def.kind, PolicyKind::BuildingRule);
    assert_eq!(def.answers, vec![IssueKind::Burned]);
    let rule = def.rule.as_ref().expect("its rule");
    assert_eq!(
        rule.template,
        civ_agents::polity::RuleTemplate::ProtectedFrame { minutes: 60 }
    );
    assert_eq!(
        rule.needs.map(|t| reg.catalog.techniques[t].id.as_str()),
        Some("core:technique/skeleton_frame")
    );
    // Its id sorts after every older template's (the hearers' for a term, backlog D, are newer).
    let newer = [
        "core:policy/zestfully_draw_a_hearer_by_lot",
        "core:policy/zestfully_name_a_hearer_for_a_year",
        "core:policy/zestfully_take_the_watch_by_turns",
        "core:policy/zestfully_zone_a_covered_tip",
        "core:policy/zestfully_zone_the_stubble",
    ];
    assert!(
        reg.catalog
            .policies
            .iter()
            .all(|p| p.id <= def.id || newer.contains(&p.id.as_str()))
    );
}

#[test]
fn a_worn_tool_names_the_scrap_it_leaves() {
    // ADR-0044 §1 (content API 220): a tool may carry a `[scrap]` table naming a good that is not
    // a tool and the kilograms a whole one leaves; the core's iron tools leave half the bar they
    // took as scrap iron, which a smith welds back into bar.
    let axe = real("good/iron_axe.toml");
    let fine = load_fixture(&[
        ("worldgen/river_valley.toml", &real_preset()),
        ("good/iron_axe.toml", &axe),
    ]);
    assert!(fine.diagnostics.is_empty(), "{:?}", fine.diagnostics);
    let catalog = &fine.registry.as_ref().expect("content").catalog;
    let index = |id: &str| catalog.goods.iter().position(|g| g.id == id);
    let scrap = index("core:good/scrap_iron").expect("scrap iron");
    for (tool, kg) in [
        ("core:good/iron_axe", 0.6),
        ("core:good/iron_hoe", 0.4),
        ("core:good/iron_sickle", 0.2),
    ] {
        let left = catalog.goods[index(tool).expect("the tool")]
            .tool
            .as_ref()
            .and_then(|t| t.scrap)
            .expect("it leaves scrap");
        assert_eq!(left.0, scrap, "{tool}");
        assert!((left.1 - kg).abs() < 1e-12, "{tool}");
    }
    let weld = catalog
        .recipes
        .iter()
        .find(|r| r.id == "core:recipe/forge_scrap")
        .expect("welding scrap");
    assert_eq!(weld.inputs[0].0, scrap);
    // Bar, and the tenth lost to scale left as slag (ADR-0038 §2).
    assert_eq!(
        weld.outputs,
        vec![
            (index("core:good/iron").expect("bar"), 1.0),
            (index("core:good/slag").expect("slag"), 0.1)
        ]
    );
    for (body, needle) in [
        (axe.replace("kg = 0.6", "kg = 0.0"), "scrap.kg"),
        (axe.replace("kg = 0.6", "kg = 2000.0"), "scrap.kg"),
        (
            axe.replace(
                "good = \"core:good/scrap_iron\"",
                "good = \"core:good/iron_hoe\"",
            ),
            "not a tool",
        ),
    ] {
        let report = load_fixture(&[
            ("worldgen/river_valley.toml", &real_preset()),
            ("good/iron_axe.toml", &body),
        ]);
        assert_eq!(codes(&report), vec!["E3001"], "{needle}");
        assert!(report.diagnostics[0].message.contains(needle), "{needle}");
    }
    // Scrap from a good that is not a tool.
    let bar = format!(
        "{}\n[scrap]\ngood = \"core:good/scrap_iron\"\nkg = 0.5\n",
        real("good/iron.toml")
    );
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &real_preset()),
        ("good/iron.toml", &bar),
    ]);
    assert_eq!(codes(&report), vec!["E3001"]);
    assert!(
        report.diagnostics[0]
            .message
            .contains("only a tool wears away")
    );
}

#[test]
fn a_pick_activity_names_what_a_heap_or_a_tip_holds_whole() {
    // ADR-0044 §2 (content API 221): a `pick` activity names the good it `picks`, the ash good or
    // a tool's scrap; the people profile sorts `sort_kg_h` of a heap or a tip an hour; and the
    // core fires bricks with a quarter of their clay replaced by ash.
    let pick = real("activity/pick_scrap_iron.toml");
    let fine = load_fixture(&[
        ("worldgen/river_valley.toml", &real_preset()),
        ("activity/pick_scrap_iron.toml", &pick),
    ]);
    assert!(fine.diagnostics.is_empty(), "{:?}", fine.diagnostics);
    let reg = fine.registry.as_ref().expect("content");
    let catalog = &reg.catalog;
    let index = |id: &str| catalog.goods.iter().position(|g| g.id == id);
    assert!((reg.people.params.midden.sort_kg_h - 100.0).abs() < 1e-12);
    for (activity, good) in [
        ("core:activity/pick_scrap_iron", "core:good/scrap_iron"),
        ("core:activity/pick_ash", "core:good/ash"),
    ] {
        let a = catalog
            .activities
            .iter()
            .find(|a| a.id == activity)
            .expect("the activity");
        assert_eq!(a.behavior, civ_agents::params::Behavior::Pick);
        assert_eq!(a.picks, index(good), "{activity}");
    }
    let bricks = catalog
        .recipes
        .iter()
        .find(|r| r.id == "core:recipe/fire_bricks_with_ash")
        .expect("ash bricks");
    let plain = catalog
        .recipes
        .iter()
        .find(|r| r.id == "core:recipe/fire_bricks")
        .expect("bricks");
    let (clay, ash) = (
        index("core:good/clay").expect("clay"),
        index("core:good/ash").expect("ash"),
    );
    assert_eq!(bricks.inputs, vec![(clay, 3.0), (ash, 1.0)]);
    assert_eq!(plain.inputs, vec![(clay, 4.0)]);
    assert_eq!(
        (bricks.outputs.clone(), bricks.tools.clone(), bricks.unit_h),
        (plain.outputs.clone(), plain.tools.clone(), plain.unit_h)
    );
    // A pick activity that names nothing a heap or a tip holds, or names nothing at all, and
    // `picks` on another behaviour.
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &real_preset()),
        (
            "activity/pick_scrap_iron.toml",
            &pick.replace("core:good/scrap_iron", "core:good/clay"),
        ),
    ]);
    assert_eq!(codes(&report), vec!["E3001"]);
    assert!(
        report.diagnostics[0]
            .message
            .contains("no heap or tip holds")
    );
    for (body, needle) in [
        (
            pick.replace("picks = \"core:good/scrap_iron\"\n", ""),
            "names the good it `picks`",
        ),
        (
            pick.replace("behavior = \"pick\"", "behavior = \"rest\""),
            "only `pick` activities take `picks`",
        ),
    ] {
        let report = load_fixture(&[
            ("worldgen/river_valley.toml", &real_preset()),
            ("activity/pick_scrap_iron.toml", &body),
        ]);
        assert!(
            report
                .diagnostics
                .iter()
                .any(|d| d.message.contains(needle)),
            "{needle}: {:?}",
            report.diagnostics
        );
    }
}

#[test]
fn the_core_lets_a_polity_end_a_closing_nobody_suspects_any_longer() {
    // Backlog D (content API 224; ADR-0021 §7): the repeal answers founding, as before, and a
    // closing of a source in force that nobody of the polity suspects any longer.
    use civ_agents::polity::{IssueKind, PolicyKind};
    let reg = registry(load(&repo_content()));
    let def = reg
        .catalog
        .policies
        .iter()
        .find(|p| p.id == "core:policy/repeal")
        .expect("the repeal");
    assert_eq!(def.kind, PolicyKind::Repeal);
    assert_eq!(
        def.answers,
        vec![IssueKind::Founding, IssueKind::ClosingUnsuspected]
    );
    assert_eq!(
        IssueKind::from_name("closing_unsuspected"),
        Some(IssueKind::ClosingUnsuspected)
    );
}

#[test]
fn the_core_weighs_a_default_heard_of_at_half_one_suffered() {
    // Backlog D (content API 225): word of a default breaks the debtor's word with those who hear
    // it, half as heavily as with the household it failed.
    use civ_agents::ties::{Act, Domain};
    let reg = registry(load(&repo_content()));
    let acts = &reg.people.params.ties.acts;
    let heard = acts[Act::DefaultedOthers as usize];
    let suffered = acts[Act::Defaulted as usize];
    assert_eq!(heard.domain, Some(Domain::Word));
    assert_eq!((heard.good, heard.bad), (0.0, 1.0));
    assert_eq!(heard.bad * 2.0, suffered.bad);
    assert_eq!(
        heard,
        civ_agents::ties::TieParams::core().acts[Act::DefaultedOthers as usize]
    );
}

#[test]
fn a_hearer_may_hold_for_a_term_or_be_drawn_by_lot() {
    // Backlog D (content API 226): a forum of one holder may carry a tenure, as an office keeping
    // the store or the watch does; a panel or the elders may not. The core offers a hearer drawn by
    // lot for a year, not renewable, and one named for a year, who may be named again.
    use civ_agents::forum::ForumSeat;
    use civ_agents::polity::{IssueKind, PolicyKind, Tenure};
    let reg = registry(load(&repo_content()));
    let find = |id: &str| {
        reg.catalog
            .policies
            .iter()
            .find(|p| p.id == id)
            .unwrap_or_else(|| panic!("{id} in core"))
    };
    for (id, tenure) in [
        (
            "core:policy/zestfully_draw_a_hearer_by_lot",
            Tenure {
                term_days: 360,
                renewable: false,
                by_lot: true,
            },
        ),
        (
            "core:policy/zestfully_name_a_hearer_for_a_year",
            Tenure {
                term_days: 360,
                renewable: true,
                by_lot: false,
            },
        ),
    ] {
        let def = find(id);
        assert_eq!(def.kind, PolicyKind::HearCases, "{id}");
        assert_eq!(def.answers, vec![IssueKind::CasesWaiting], "{id}");
        assert_eq!(def.tenure, Some(tenure), "{id}");
        let forum = def.forum.as_ref().expect("its forum");
        assert_eq!(forum.seat, ForumSeat::Holder, "{id}");
        assert_eq!(
            forum.hears,
            find("core:policy/name_a_hearer")
                .forum
                .as_ref()
                .expect("a forum")
                .hears
        );
    }
    // The older forums hold for no term.
    for id in [
        "core:policy/name_a_hearer",
        "core:policy/hearer_by_precedent",
        "core:policy/hear_by_panel",
        "core:policy/hear_by_elders",
    ] {
        assert_eq!(find(id).tenure, None, "{id}");
    }
    let base = |seat: &str, tenure: &str| {
        let panel = if seat == "panel" { "panel = 5\n" } else { "" };
        format!(
            "kind = \"policy\"\nid = \"core:policy/t\"\nname = \"T\"\ndescription = \"T.\"\n\
             does = \"hear_cases\"\nanswers = [\"cases_waiting\"]\n\
             [forum]\nseat = \"{seat}\"\n{panel}hears = [\"against_taking\"]\n{tenure}"
        )
    };
    let lot = "[tenure]\nterm_days = 90\nrenewable = false\nfill = \"lot\"\n";
    let preset = real_preset();
    for (seat, tenure) in [("holder", lot), ("holder", "[tenure]\nterm_days = 360\n")] {
        let ok = load_fixture(&[
            ("worldgen/river_valley.toml", &preset),
            ("policy/t.toml", &base(seat, tenure)),
        ]);
        assert!(ok.diagnostics.is_empty(), "{seat}: {:?}", ok.diagnostics);
    }
    // Without a tenure each loads.
    for seat in ["panel", "elders"] {
        let ok = load_fixture(&[
            ("worldgen/river_valley.toml", &preset),
            ("policy/t.toml", &base(seat, "")),
        ]);
        assert!(ok.diagnostics.is_empty(), "{seat}: {:?}", ok.diagnostics);
    }
    for seat in ["panel", "elders"] {
        let bad = load_fixture(&[
            ("worldgen/river_valley.toml", &preset),
            ("policy/t.toml", &base(seat, lot)),
        ]);
        assert!(
            bad.diagnostics.iter().any(|d| d.message.contains("tenure")),
            "{seat}: {:?}",
            bad.diagnostics
        );
    }
}

#[test]
fn the_core_offers_a_watch_kept_by_turns_drawn_by_lot() {
    // Backlog D: a watch template may carry a tenure (content API 105); the core now offers one,
    // a season's watch drawn by lot, not renewable, answering what the plain watch answers.
    use civ_agents::polity::{PolicyKind, Tenure};
    let reg = registry(load(&repo_content()));
    let find = |id: &str| {
        reg.catalog
            .policies
            .iter()
            .find(|p| p.id == id)
            .unwrap_or_else(|| panic!("{id} in core"))
    };
    let turns = find("core:policy/zestfully_take_the_watch_by_turns");
    let plain = find("core:policy/keep_watch");
    assert_eq!(turns.kind, PolicyKind::KeepWatch);
    assert_eq!(turns.answers, plain.answers);
    assert_eq!(
        turns.tenure,
        Some(Tenure {
            term_days: 90,
            renewable: false,
            by_lot: true,
        })
    );
    assert_eq!(plain.tenure, None, "the plain watch holds for no term");
    // Its id sorts after every older template's (the covered tip's, ADR-0038 §6, and the
    // stubble's, §8 17, are newer).
    let last = reg
        .catalog
        .policies
        .iter()
        .map(|p| p.id.as_str())
        .filter(|&id| {
            id != "core:policy/zestfully_zone_a_covered_tip"
                && id != "core:policy/zestfully_zone_the_stubble"
        })
        .max()
        .expect("templates");
    assert_eq!(last, turns.id);
}

#[test]
fn the_core_lets_a_polity_cover_its_tip() {
    // ADR-0038 §6's covering (content API 230; research 12-10 §2.4, §5.4): the template answers a
    // suspected source; loose refuse 220 kg a cubic metre, 0.15 m³ of earth to a cubic metre of
    // it, a tenth of deaths believed spared; and its id sorts after every other template's.
    use civ_agents::polity::{IssueKind, PolicyKind};
    let reg = registry(load(&repo_content()));
    let def = reg
        .catalog
        .policies
        .iter()
        .find(|p| p.id == "core:policy/zestfully_zone_a_covered_tip")
        .expect("the covered tip");
    assert_eq!(def.kind, PolicyKind::CoverTip);
    assert_eq!(def.answers, vec![IssueKind::SourceSuspected]);
    assert!(def.tip.is_none() && def.round.is_none());
    let c = def.cover.expect("its terms");
    assert_eq!(
        (c.loose_kg_m3, c.cover_share, c.avoided_share),
        (220.0, 0.15, 0.1)
    );
    // At 8 hours a cubic metre of earth, a tonne of refuse takes 0.15 × 1000 / 220 × 8 hours.
    assert!((c.h_per_kg(8.0) * 1000.0 - 0.15 * 1000.0 / 220.0 * 8.0).abs() < 1e-5);
    // Its id sorts after every older template's (the stubble's, §8 17, is newer).
    let last = reg
        .catalog
        .policies
        .iter()
        .map(|p| p.id.as_str())
        .filter(|&id| id != "core:policy/zestfully_zone_the_stubble")
        .max()
        .expect("templates");
    assert_eq!(last, def.id);
}

/// The stubble kept for those who cannot earn the harvest wage (§8 17, fourth, slice 2; research
/// 08-22 §1, §4): a template answering food running short, levying nothing, its id the last.
#[test]
fn the_core_lets_a_polity_keep_the_stubble_for_those_who_cannot_earn() {
    use civ_agents::polity::{IssueKind, PolicyKind};
    let reg = registry(load(&repo_content()));
    let def = reg
        .catalog
        .policies
        .iter()
        .find(|p| p.id == "core:policy/zestfully_zone_the_stubble")
        .expect("the core keeps the stubble");
    assert_eq!(def.kind, PolicyKind::KeepStubble);
    assert_eq!(def.answers, vec![IssueKind::FoodShort]);
    assert!(def.levy_shares.is_empty());
    let last = reg
        .catalog
        .policies
        .iter()
        .map(|p| p.id.as_str())
        .max()
        .expect("templates");
    assert_eq!(last, def.id);
}

#[test]
fn a_cover_template_needs_its_terms_and_only_it_has_them() {
    // ADR-0038 §6's covering: `cover` only for `cover_tip`, which must have it, within its bounds.
    let base = |does: &str, cover: &str| {
        format!(
            "kind = \"policy\"\nid = \"core:policy/t\"\nname = \"T\"\ndescription = \"T.\"\n\
             does = \"{does}\"\nanswers = [\"source_suspected\"]\n{cover}"
        )
    };
    let terms = "[cover]\nloose_kg_m3 = 220.0\ncover_share = 0.15\navoided_share = 0.1\n";
    let preset = real_preset();
    let ok = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("policy/t.toml", &base("cover_tip", terms)),
    ]);
    assert!(ok.diagnostics.is_empty(), "{:?}", ok.diagnostics);
    for (does, cover) in [
        ("cover_tip", String::new()),
        ("clear_middens", terms.to_owned()),
        (
            "cover_tip",
            terms.replace("loose_kg_m3 = 220.0", "loose_kg_m3 = 0.0"),
        ),
        (
            "cover_tip",
            terms.replace("cover_share = 0.15", "cover_share = 1.5"),
        ),
        (
            "cover_tip",
            terms.replace("avoided_share = 0.1", "avoided_share = -0.1"),
        ),
    ] {
        let bad = load_fixture(&[
            ("worldgen/river_valley.toml", &preset),
            ("policy/t.toml", &base(does, &cover)),
        ]);
        assert!(
            bad.diagnostics.iter().any(|d| d.message.contains("cover")),
            "{does} with {cover:?}: {:?}",
            bad.diagnostics
        );
    }
}

#[test]
fn the_core_weighs_a_debt_kept_heard_of_at_half_one_repaid() {
    // Backlog D (content API 227): word of a debt kept keeps the debtor's word with those who
    // hear it, half as well as with the household it repaid.
    use civ_agents::ties::{Act, Domain};
    let reg = registry(load(&repo_content()));
    let acts = &reg.people.params.ties.acts;
    let heard = acts[Act::RepaidOthers as usize];
    let repaid = acts[Act::Repaid as usize];
    assert_eq!(heard.domain, Some(Domain::Word));
    assert_eq!((heard.good, heard.bad), (0.5, 0.0));
    assert_eq!((heard.familiarity, heard.warmth), (0.0, 0.0));
    assert_eq!(heard.good * 2.0, repaid.good);
    assert_eq!(
        heard,
        civ_agents::ties::TieParams::core().acts[Act::RepaidOthers as usize]
    );
}

#[test]
fn the_core_weighs_a_debt_to_the_common_store_as_one_to_another_household() {
    // Backlog D (content API 228): word of a loan from the common store, failed or kept, weighs
    // as word of one between households does, by acts of its own.
    use civ_agents::ties::{Act, Domain};
    let reg = registry(load(&repo_content()));
    let acts = &reg.people.params.ties.acts;
    let core = civ_agents::ties::TieParams::core().acts;
    for (store, others) in [
        (Act::DefaultedStore, Act::DefaultedOthers),
        (Act::RepaidStore, Act::RepaidOthers),
    ] {
        let a = acts[store as usize];
        assert_eq!(a.domain, Some(Domain::Word));
        assert_eq!(a, acts[others as usize], "{}", store.name());
        assert_eq!(a, core[store as usize], "{}", store.name());
    }
    assert_eq!(
        (
            acts[Act::DefaultedStore as usize].bad,
            acts[Act::RepaidStore as usize].good
        ),
        (1.0, 0.5)
    );
}

#[test]
fn the_core_weighs_a_mend_given_at_an_ask_as_food_given() {
    // Content API 229: a building mended for a household whose people may not, at its ask, is
    // seen by the asker as food given is, and by the helper as a gift given.
    use civ_agents::ties::Act;
    let reg = registry(load(&repo_content()));
    let acts = &reg.people.params.ties.acts;
    let core = civ_agents::ties::TieParams::core().acts;
    for (mend, gift) in [
        (Act::HelpedMend, Act::GiftReceived),
        (Act::GaveMend, Act::GiftGiven),
    ] {
        assert_eq!(acts[mend as usize], acts[gift as usize], "{}", mend.name());
        assert_eq!(acts[mend as usize], core[mend as usize], "{}", mend.name());
    }
}

#[test]
fn the_core_carries_sheaves_home_and_bounds_the_loading() {
    // Content API 243 (the owner's choice of 2026-11-30, docs/briefs/carrying-sheaves.md): an
    // activity carries a reaped field's sheaves home, gated by growing emmer as other field work,
    // and the people profile's `farm.carry_load_min` is the minutes a load takes to load and set
    // down, within 0 to 60.
    let reg = registry(load(&repo_content()));
    let c = &reg.catalog;
    let carry = &c.activities[c
        .index_of("core:activity/carry_sheaves")
        .expect("carrying sheaves")];
    assert_eq!(carry.task, Some(civ_land::FieldTask::Carry));
    assert_eq!(
        c.technique_of(carry).map(|t| c.techniques[t].id.as_str()),
        Some("core:technique/emmer_growing")
    );
    assert_eq!(reg.people.params.farm.carry_load_min, 2.0);
    assert_eq!(
        reg.people.params.household.carry_kg, 20.0,
        "the owner's 20 kg"
    );
    let preset = real_preset();
    for bad in ["-1.0", "61.0"] {
        let people = real("people/early_farmers.toml")
            .replace("carry_load_min = 2.0", &format!("carry_load_min = {bad}"));
        let report = load_fixture(&[
            ("worldgen/river_valley.toml", &preset),
            ("people/early_farmers.toml", &people),
        ]);
        assert!(
            report
                .diagnostics
                .iter()
                .any(|d| d.message.contains("farm.carry_load_min")),
            "{bad}: {:?}",
            report.diagnostics
        );
    }
    // It is required.
    let people = real("people/early_farmers.toml").replace("carry_load_min = 2.0\n", "");
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("people/early_farmers.toml", &people),
    ]);
    assert!(
        report
            .diagnostics
            .iter()
            .any(|d| d.message.contains("carry_load_min")),
        "{:?}",
        report.diagnostics
    );
}

#[test]
fn a_start_adds_techniques_and_the_validator_refuses_what_it_may_not_give() {
    // Content API 244 (the owner's decisions of 2026-12-10, item 10; brief
    // `docs/briefs/start-technology.md`): the core start compiles, its techniques and skill by
    // index.
    let preset = real_preset();
    let start = real("start/kilns_and_copper.toml");
    let content = registry(load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("start/kilns_and_copper.toml", &start),
    ]));
    let def = content
        .start("core:start/kilns_and_copper")
        .expect("the core start");
    let technique = |id: &str| content.catalog.technique_index(id).expect(id);
    assert_eq!(
        def.founders,
        vec![
            (technique("core:technique/firing"), 0.1),
            (technique("core:technique/charcoal_burning"), 0.1),
            (technique("core:technique/copper_smelting"), 0.1),
            (technique("core:technique/jointed_frame"), 0.1),
        ]
    );
    let smithing = content
        .catalog
        .skill_index("core:skill/smithing")
        .expect("smithing");
    assert_eq!(def.skills, vec![(smithing, [0.2, 0.6])]);
    // A start is not needed: content without one has none, and the people profile is unchanged.
    let without = registry(load_fixture(&[("worldgen/river_valley.toml", &preset)]));
    assert!(without.starts.is_empty());
    assert_eq!(without.people, content.people);

    for (body, code, needle) in [
        (
            start.replace("core:technique/firing", "core:technique/mystery"),
            "E2006",
            "`founders` refers to `core:technique/mystery`",
        ),
        (
            start.replace("core:skill/smithing", "core:skill/juggling"),
            "E2006",
            "`skills` refers to `core:skill/juggling`",
        ),
        (
            start.replace("core:technique/firing", "core:technique/pottery"),
            "E3001",
            "the people profile already gives founders it",
        ),
        (
            start.replace("core:technique/firing", "core:technique/jointed_frame"),
            "E3001",
            "it is named twice",
        ),
        (
            start.replace(
                "core:technique/copper_smelting\", share = 0.1",
                "core:technique/copper_smelting\", share = 1.5",
            ),
            "E3001",
            "must be above 0 and at most 1",
        ),
        (
            start.replace(
                "core:technique/copper_smelting\", share = 0.1",
                "core:technique/copper_smelting\", share = 0.0",
            ),
            "E3001",
            "must be above 0 and at most 1",
        ),
        (
            start.replace("[0.2, 0.6]", "[0.6, 1.2]"),
            "E3001",
            "founder level of `core:skill/smithing`",
        ),
        (
            start.replace("core:skill/smithing", "core:skill/pottery"),
            "E3001",
            "already bring a level of it",
        ),
        (
            start.replace(
                "  { technique = \"core:technique/copper_smelting\", share = 0.1 },\n",
                "",
            ),
            "E3001",
            "none of the start's techniques is its work",
        ),
        (
            start.replace("kind = \"start\"", "kind = \"start\"\ngoods = []"),
            "E1001",
            "goods",
        ),
    ] {
        assert_ne!(body, start, "the fixture for {needle} changes the start");
        let report = load_fixture(&[
            ("worldgen/river_valley.toml", &preset),
            ("start/kilns_and_copper.toml", &body),
        ]);
        assert!(report.registry.is_none(), "{needle} is refused");
        assert!(
            report
                .diagnostics
                .iter()
                .any(|d| d.code == code && d.message.contains(needle)),
            "{code} {needle}: {:#?}",
            report
                .diagnostics
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
        );
    }
}

#[test]
fn a_start_names_crops_grown_beside_the_grain_and_the_validator_refuses_what_cannot_be() {
    // Content API 255 (slice B20c): the core start compiles, its crop by index; the people profile
    // grows the grain alone, and so does a start that names no crop.
    let preset = real_preset();
    let start = real("start/pulses.toml");
    let load = |body: &str| {
        load_fixture(&[
            ("worldgen/river_valley.toml", &preset),
            ("start/pulses.toml", body),
            (
                "start/kilns_and_copper.toml",
                &real("start/kilns_and_copper.toml"),
            ),
        ])
    };
    let content = registry(load(&start));
    let crop = |id: &str| {
        let at = content.catalog.crops.iter().position(|c| c.id == id);
        at.expect(id)
    };
    let (emmer, lentil) = (crop("core:crop/emmer"), crop("core:crop/lentil"));
    let farm = &content.people.params.farm;
    assert_eq!(farm.crop, emmer);
    assert!(farm.second.is_empty());
    let def = content.start("core:start/pulses").expect("the core start");
    assert!(def.founders.is_empty() && def.skills.is_empty());
    let named: Vec<(usize, f64)> = def.crops.iter().map(|s| (s.crop, s.share)).collect();
    assert_eq!(named, [(lentil, 0.09)]);
    let kilns = content.start("core:start/kilns_and_copper");
    assert!(kilns.expect("the other start").crops.is_empty());
    // The pulse feeds people fewer to the hectare than the grain, seed taken off both, and fixes
    // more than its harvest carries away, which the grain does not (research 08-02 §4.2, 03-04
    // §2.4).
    let of = |c: usize| {
        let c = &content.catalog.crops[c];
        let kcal = content.catalog.goods[c.good].kcal_per_kg;
        (
            (c.yield_kg_per_ha - c.seed_kg_per_ha) * kcal,
            c.crop_n * c.fixed_n - c.grain_n,
        )
    };
    assert!(of(lentil).0 > 0.0 && of(lentil).0 < of(emmer).0);
    assert!(of(lentil).1 > 0.0 && of(emmer).1 < 0.0);
    // 30 to 40 kg of nitrogen fixed for a tonne of shoot, two kilograms of it to one of seed.
    let l = &content.catalog.crops[lentil];
    let per_tonne = l.crop_n * l.fixed_n / 2.0 * 1000.0;
    assert!((30.0..=40.0).contains(&per_tonne), "{per_tonne}");

    let row = "{ crop = \"core:crop/lentil\", share = 0.09 },";
    assert!(start.contains(row), "the row the cases change");
    for (from, to, code, needle) in [
        (
            "core:crop/lentil",
            "core:crop/mystery",
            "E2006",
            "`crops` refers to `core:crop/mystery`",
        ),
        (
            "core:crop/lentil",
            "core:crop/emmer",
            "E3001",
            "it is the grain the people profile's people live by",
        ),
        (
            row,
            "{ crop = \"core:crop/lentil\", share = 0.09 },\n  \
             { crop = \"core:crop/lentil\", share = 0.01 },",
            "E3001",
            "it is named twice",
        ),
        ("share = 0.09", "share = 0.0", "E3001", "must be above 0"),
        ("share = 0.09", "share = 0.6", "E3001", "at most 0.5"),
        (row, "", "E3001", "or `crops` a crop"),
    ] {
        let body = start.replace(from, to);
        assert_ne!(body, start, "the fixture for {needle} changes the start");
        let report = load(&body);
        assert!(report.registry.is_none(), "{needle} is refused");
        let told: Vec<String> = report.diagnostics.iter().map(ToString::to_string).collect();
        assert!(
            report
                .diagnostics
                .iter()
                .any(|d| d.code == code && d.message.contains(needle)),
            "{code} {needle}: {told:#?}"
        );
    }
    // Nor one that would not bring back its seed in the harvest people plan by.
    let poor =
        real("crop/lentil.toml").replace("yield_kg_per_ha = 500.0", "yield_kg_per_ha = 90.0");
    let report = load_fixture(&[
        ("worldgen/river_valley.toml", &preset),
        ("crop/lentil.toml", &poor),
        ("start/pulses.toml", &start),
    ]);
    assert!(
        report
            .diagnostics
            .iter()
            .any(|d| d.code == "E3001" && d.message.contains("does not bring back its seed"))
    );
}

/// The messages of `report`, for a failed assertion to show.
fn told(report: &LoadReport) -> Vec<String> {
    report.diagnostics.iter().map(ToString::to_string).collect()
}

fn refused(report: &LoadReport, code: &str, needle: &str) {
    assert!(report.registry.is_none(), "{needle} is refused");
    assert!(
        report
            .diagnostics
            .iter()
            .any(|d| d.code == code && d.message.contains(needle)),
        "{code} {needle}: {:#?}",
        told(report)
    );
}

#[test]
fn a_start_names_the_beasts_families_bring_and_the_validator_refuses_what_is_none() {
    // Content API 260 (slice B20d): the core start compiles, its beasts by index; the people
    // profile's founders bring none, and neither do those of a start that names none.
    let preset = real_preset();
    let start = real("start/herds.toml");
    let load = |body: &str| {
        load_fixture(&[
            ("worldgen/river_valley.toml", &preset),
            ("start/herds.toml", body),
            ("start/pulses.toml", &real("start/pulses.toml")),
        ])
    };
    let content = registry(load(&start));
    assert!(content.people.params.band.beasts.is_empty());
    assert!(
        content
            .start("core:start/pulses")
            .expect("the other start")
            .beasts
            .is_empty()
    );
    let def = content.start("core:start/herds").expect("the core start");
    assert!(def.founders.is_empty() && def.crops.is_empty());
    let named: Vec<(&str, f64, u32)> = def
        .beasts
        .iter()
        .map(|b| (content.catalog.goods[b.good].id.as_str(), b.share, b.most))
        .collect();
    assert_eq!(
        named,
        [
            ("core:good/sheep_and_goats", 0.5, 4),
            ("core:good/cattle", 0.2, 2)
        ]
    );

    let row = "{ beast = \"core:good/cattle\", share = 0.2, most = 2 },";
    assert!(start.contains(row), "the row the cases change");
    for (from, to, code, needle) in [
        (
            "core:good/cattle",
            "core:good/mystery",
            "E2006",
            "core:good/mystery",
        ),
        (
            "core:good/cattle",
            "core:good/milk",
            "E3001",
            "it is not a beast",
        ),
        (
            "core:good/cattle",
            "core:good/sheep_and_goats",
            "E3001",
            "it is named twice",
        ),
        ("share = 0.2", "share = 0.0", "E3001", "must be above 0"),
        ("share = 0.2", "share = 1.5", "E3001", "at most 1"),
        ("most = 2", "most = 0", "E3001", "must be between 1 and"),
    ] {
        let body = start.replace(from, to);
        assert_ne!(body, start, "the fixture for {needle} changes the start");
        refused(&load(&body), code, needle);
    }
}

#[test]
fn a_beast_says_what_it_eats_and_gives_and_what_it_leaves_killed() {
    let preset = real_preset();
    let cattle = real("good/cattle.toml");
    let load = |body: &str| {
        load_fixture(&[
            ("worldgen/river_valley.toml", &preset),
            ("good/cattle.toml", body),
        ])
    };
    let content = registry(load(&cattle));
    let goods = &content.catalog.goods;
    let id = |y: Option<BeastYield>| y.and_then(|y| y.good).map(|g| goods[g].id.as_str());
    let beasts: Vec<_> = goods.iter().filter(|d| d.beast.is_some()).collect();
    assert_eq!(beasts.len(), 2);
    for d in &beasts {
        assert_eq!(d.purpose, GoodUse::Beast, "{}", d.id);
        let b = d.beast.expect("a beast");
        assert_eq!(id(b.milk), Some("core:good/milk"));
        assert_eq!(id(Some(b.meat)), Some("core:good/meat"));
        assert_eq!(id(b.hide), Some("core:good/hide"));
        // What it gives and leaves in a year, dry or wet, is less than it eats, and a herd that
        // has enough grows.
        let given = b.milk.map_or(0.0, |y| y.kg) + b.wool.map_or(0.0, |y| y.kg);
        assert!(given + b.live_kg * b.births_year < b.feed_kg_day * 365.0);
        assert!(b.births_year > b.deaths_year);
    }
    assert!(
        content
            .catalog
            .activities
            .iter()
            .any(|a| a.behavior == Behavior::Herd)
    );

    for (from, to, code, needle) in [
        ("[beast]", "[mystery]", "E1001", "mystery"),
        (
            "purpose = \"beast\"",
            "purpose = \"material\"",
            "E3001",
            "only a beast takes",
        ),
        (
            "live_kg = 250.0",
            "live_kg = 90.0",
            "E3001",
            "more than the",
        ),
        (
            "starve_days = 90.0",
            "starve_days = 0.0",
            "E3001",
            "`beast.starve_days` must be above 0",
        ),
        (
            "milk = { good = \"core:good/milk\"",
            "milk = { good = \"core:good/hide\"",
            "E3001",
            "`beast.milk.good` must be a food",
        ),
        (
            "hide = { good = \"core:good/hide\"",
            "hide = { good = \"core:good/milk\"",
            "E3001",
            "`beast.hide.good` must be a material",
        ),
        (
            "meat = { good = \"core:good/meat\"",
            "meat = { good = \"core:good/mystery\"",
            "E2006",
            "core:good/mystery",
        ),
        ("shared = false", "shared = true", "E3001", "`shared` must"),
    ] {
        let body = cattle.replace(from, to);
        assert_ne!(body, cattle, "the fixture for {needle} changes the beast");
        refused(&load(&body), code, needle);
    }
}

#[test]
fn a_culture_shifts_founders_priors_and_the_validator_keeps_groups_overlapping() {
    // Content API 245 (the owner's decisions of 2026-12-10, item 10; brief
    // `docs/briefs/culture-priors.md`): the core culture compiles, by catalog index.
    let preset = real_preset();
    let culture = real("culture/households_first.toml");
    let with = |body: &str| -> Vec<(&'static str, String)> {
        vec![
            ("worldgen/river_valley.toml", preset.clone()),
            ("value/security.toml", real("value/security.toml")),
            ("value/autonomy.toml", real("value/autonomy.toml")),
            ("value/reciprocity.toml", real("value/reciprocity.toml")),
            (
                "norm/gathering_binds.toml",
                real("norm/gathering_binds.toml"),
            ),
            ("ideology/own_say.toml", real("ideology/own_say.toml")),
            ("culture/households_first.toml", body.to_owned()),
        ]
    };
    let load = |files: &[(&'static str, String)]| {
        let refs: Vec<(&str, &str)> = files.iter().map(|(p, b)| (*p, b.as_str())).collect();
        load_fixture(&refs)
    };
    let content = registry(load(&with(&culture)));
    let def = content
        .culture("core:culture/households_first")
        .expect("the core culture");
    let index = |ids: Vec<&str>, id: &str| ids.iter().position(|x| *x == id).expect(id) as u16;
    let values: Vec<&str> = content
        .catalog
        .values
        .iter()
        .map(|v| v.id.as_str())
        .collect();
    let norms: Vec<&str> = content
        .catalog
        .norms
        .iter()
        .map(|n| n.id.as_str())
        .collect();
    let ideas: Vec<&str> = content
        .catalog
        .ideologies
        .iter()
        .map(|i| i.id.as_str())
        .collect();
    assert_eq!(
        def.prior.values,
        vec![(index(values, "core:value/autonomy"), 0.4)]
    );
    assert_eq!(
        def.prior.norms,
        vec![(index(norms, "core:norm/gathering_binds"), -0.5)]
    );
    assert_eq!(
        def.prior.ideologies,
        vec![(index(ideas, "core:ideology/own_say"), 0.25)]
    );
    // A culture is not needed: content without one has none, and the catalog is unchanged.
    let mut without = with(&culture);
    without.pop();
    let without = registry(load(&without));
    assert!(without.cultures.is_empty());
    assert_eq!(without.catalog.values, content.catalog.values);
    assert_eq!(without.people, content.people);

    for (body, code, needle) in [
        (
            culture.replace("core:value/autonomy", "core:value/valour"),
            "E2006",
            "`values` refers to `core:value/valour`",
        ),
        (
            culture.replace("core:norm/gathering_binds", "core:norm/obedience"),
            "E2006",
            "`norms` refers to `core:norm/obedience`",
        ),
        (
            culture.replace("core:ideology/own_say", "core:ideology/destiny"),
            "E2006",
            "`ideologies` refers to `core:ideology/destiny`",
        ),
        // Beyond half a spread: groups would differ more than people within one.
        (
            culture.replace(
                "\"core:value/autonomy\" = 0.4",
                "\"core:value/autonomy\" = 0.41",
            ),
            "E3001",
            "beyond half its spread",
        ),
        (
            culture.replace(
                "\"core:norm/gathering_binds\" = -0.5",
                "\"core:norm/gathering_binds\" = -0.6",
            ),
            "E3001",
            "beyond half its endorsement's spread",
        ),
        (
            culture.replace(
                "\"core:ideology/own_say\" = 0.25",
                "\"core:ideology/own_say\" = 0.3",
            ),
            "E3001",
            "half the spread of holding it",
        ),
        (
            culture.replace(
                "\"core:ideology/own_say\" = 0.25",
                "\"core:ideology/own_say\" = 0.1",
            ),
            "E3001",
            "shifts nothing",
        ),
        // Every group's founders may both bring an ideology and not.
        (
            culture.replace(
                "\"core:ideology/own_say\" = 0.25",
                "\"core:ideology/own_say\" = 0.0",
            ),
            "E3001",
            "must be above 0 and below 1",
        ),
        (
            culture.replace(
                "\"core:value/autonomy\" = 0.4",
                "\"core:value/autonomy\" = 0.0",
            ),
            "E3001",
            "must be a number other than 0",
        ),
        // A culture names priors on drawing, never goods, skills or abilities.
        (
            culture.replace("kind = \"culture\"", "kind = \"culture\"\nskills = []"),
            "E1001",
            "skills",
        ),
        (
            culture.replace("kind = \"culture\"", "kind = \"culture\"\npersonality = {}"),
            "E1001",
            "personality",
        ),
    ] {
        assert_ne!(
            body, culture,
            "the fixture for {needle} changes the culture"
        );
        let report = load(&with(&body));
        assert!(report.registry.is_none(), "{needle} is refused");
        assert!(
            report
                .diagnostics
                .iter()
                .any(|d| d.code == code && d.message.contains(needle)),
            "{code} {needle}: {:#?}",
            report
                .diagnostics
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
        );
    }
    // Naming nothing is refused too.
    let empty = culture
        .split("\n[values]")
        .next()
        .expect("the header")
        .to_owned();
    let report = load(&with(&empty));
    assert!(report.registry.is_none());
    assert!(
        report
            .diagnostics
            .iter()
            .any(|d| d.code == "E3001" && d.message.contains("at least one")),
        "{:?}",
        report.diagnostics
    );
}

/// Techniques people cannot find, on purpose, each with why. None now: anything added here must
/// say why only the observer should bring it, for it and all that stands on it is then closed to
/// a world left to itself.
const ONLY_THE_OBSERVER_BRINGS: [(&str, &str); 0] = [];

#[test]
fn every_technique_is_a_founders_craft_or_can_be_found_from_them() {
    let c = load(&repo_content()).registry.expect("the core loads");
    let founders: Vec<usize> = c
        .people
        .params
        .knowledge
        .founders
        .iter()
        .filter(|(_, share)| *share > 0.0)
        .map(|&(t, _)| t)
        .collect();
    let exempt: Vec<&str> = ONLY_THE_OBSERVER_BRINGS.iter().map(|e| e.0).collect();
    let cut: Vec<String> = beyond_finding(&c.catalog, &c.land.params, &founders)
        .into_iter()
        .filter(|id| !exempt.contains(&id.as_str()))
        .collect();
    assert!(
        cut.is_empty(),
        "neither a founders' craft nor findable from them by work people do: {}",
        cut.join(", ")
    );

    // The walk names what a cut closes, and all that stands on it alone.
    let at = |id: &str| c.catalog.technique_index(id).expect(id);
    let mut broken = c.catalog.clone();
    broken.techniques[at("core:technique/telegraphy")]
        .tried_in
        .clear();
    assert_eq!(
        beyond_finding(&broken, &c.land.params, &founders),
        ["core:technique/telegraphy"]
    );
    let mut broken = c.catalog.clone();
    broken.techniques[at("core:technique/atmospheric_engine")]
        .tried_in
        .clear();
    let closed = beyond_finding(&broken, &c.land.params, &founders);
    for id in [
        "atmospheric_engine",
        "gas_engine",
        "road_engine",
        "locomotive",
    ] {
        assert!(
            closed.contains(&format!("core:technique/{id}")),
            "{id} stands on the engine: {closed:?}"
        );
    }
    assert!(
        !closed.contains(&"core:technique/dynamo".to_owned()),
        "a wheel turns a dynamo without an engine: {closed:?}"
    );
}

/// The electric and motor age is found by work, from what practice led to each (research 07-13
/// §5.2, §5.3, §5.6; the M11 briefs): every route of each technique asks what it is built on, and
/// its median find lies among the industrial ones'.
#[test]
fn the_dynamo_the_engines_and_the_telegraph_stand_on_the_crafts_that_led_to_them() {
    let c = load(&repo_content())
        .registry
        .expect("the core loads")
        .catalog;
    let id = |t: usize| {
        c.techniques[t]
            .id
            .strip_prefix("core:technique/")
            .expect("core")
            .to_owned()
    };
    for (name, asks) in [
        ("dynamo", vec!["forging", "copper_smelting"]),
        (
            "gas_engine",
            vec!["forging", "gas_making", "atmospheric_engine"],
        ),
        ("road_engine", vec!["wheel_and_axle"]),
        ("telegraphy", vec!["writing", "forging", "copper_smelting"]),
    ] {
        let t = &c.techniques[c
            .technique_index(&format!("core:technique/{name}"))
            .expect(name)];
        assert!(!t.requires.is_empty(), "{name}");
        for route in &t.requires {
            let route: Vec<String> = route.iter().map(|&u| id(u)).collect();
            for a in &asks {
                assert!(route.iter().any(|r| r == a), "{name} by {route:?}");
            }
        }
        assert!(
            (300_000.0..=600_000.0).contains(&t.e50_h),
            "{name}: {} h",
            t.e50_h
        );
        assert!(!t.needs.is_empty(), "{name} takes goods to try at");
    }
}

/// A file of the real later pack, with LF line endings.
fn later(path: &str) -> String {
    std::fs::read_to_string(repo_content().join("later").join(path))
        .unwrap_or_else(|e| panic!("{path}: {e}"))
        .replace("\r\n", "\n")
}

/// Loads two packs: the core's real files, as [`load_fixture`] has them, with the `core` files
/// given over them; and `later`, holding its real skills and exactly the `later` files given.
fn load_both_as_if_live(
    core: &[(&str, &str)],
    later_files: &[(&str, &str)],
    live: &[Verb],
) -> LoadReport {
    let dir = tempfile::tempdir().expect("tempdir");
    let write = |pack: &str, path: &str, body: &str| {
        let full = dir.path().join(pack).join(path);
        std::fs::create_dir_all(full.parent().expect("parent")).expect("mkdir");
        std::fs::write(full, body).expect("write");
    };
    write("core", "pack.toml", &pack());
    write("core", "worldgen/river_valley.toml", &real_preset());
    for (path, body) in people_files() {
        write("core", &path, &body);
    }
    for (path, body) in core {
        write("core", path, body);
    }
    write("later", "pack.toml", &later("pack.toml"));
    write(
        "later",
        "skill/textiles.toml",
        &later("skill/textiles.toml"),
    );
    for (path, body) in later_files {
        write("later", path, body);
    }
    civ_content::load_as_if_live(dir.path(), live)
}

fn load_both(later_files: &[(&str, &str)]) -> LoadReport {
    load_both_as_if_live(&[], later_files, &[])
}

const SACK: &str = "invention/plaited_sack.toml";

#[test]
fn an_invention_file_compiles_to_exactly_what_its_hand_written_entries_give() {
    let one = registry(load_both(&[(SACK, &later(SACK))]));
    // The same four definitions, each in a file of its own, with every field written.
    let many = registry(load_both(&[
        (
            "technique/plaiting.toml",
            r#"kind = "technique"
id = "later:technique/plaiting"
name = "Plaiting reeds"
can = "split reeds and grass and plait them into sacks that keep grain"
domain = "later:skill/textiles"
requires = []
tried_in = ["core:activity/cut_reeds"]
needs = ["core:good/thatch"]
e50_h = 2000.0
learn_h = 20.0
upbringing = true
[answers]
spoilage = ["core:good/grain"]
"#,
        ),
        (
            "good/plaited_sack.toml",
            r#"kind = "good"
id = "later:good/plaited_sack"
name = "Plaited sack"
purpose = "store"
kcal_per_kg = 0.0
half_life_days = 365.0
sheltered_half_life_days = 0.0
eaten = "never"
shared = false
reserve_for = ""
look = "sack"
[store]
keeps_kg = 30.0
"#,
        ),
        (
            "recipe/plait_sack.toml",
            r#"kind = "recipe"
id = "later:recipe/plait_sack"
name = "Plait a sack"
skill = "later:skill/textiles"
technique = "later:technique/plaiting"
unit_h = 3.0
session_h = 0.0
max_units = 2.0
tools = []
inputs = [{ good = "core:good/thatch", amount = 3.0 }]
outputs = [{ good = "later:good/plaited_sack", amount = 1.0 }]
session_inputs = []
"#,
        ),
        (
            "activity/plait_sack.toml",
            r#"kind = "activity"
id = "later:activity/plait_sack"
name = "Plait a sack"
doing = "plaiting a sack"
behavior = "make"
recipe = "later:recipe/plait_sack"
par = 1.8
min_age_years = 10.0
max_age_years = 75.0
min_minutes = 60
max_minutes = 300
daylight_only = true
max_walk_minutes = 0
technique = ""
tools = []
rate = 1.0
"#,
        ),
    ]));
    assert_eq!(one.catalog, many.catalog);
    assert_eq!(one.reach, many.reach);
    assert_eq!(one.fingerprint, many.fingerprint, "saves cannot tell them");
    // One path holds all four: each id is its own place no longer (E2004 is not asked of them).
    let sack = one
        .catalog
        .good_index("later:good/plaited_sack")
        .expect("the sack");
    assert_eq!(one.catalog.effects.looks, [(sack, "sack".to_owned())]);
}

#[test]
fn the_core_is_whole_without_the_later_pack_and_no_index_of_its_own_moves_beside_it() {
    let alone = registry(load_fixture(&[(
        "worldgen/river_valley.toml",
        &real_preset(),
    )]));
    let both = registry(load_both(&[(SACK, &later(SACK))]));
    let (a, b) = (&alone.catalog, &both.catalog);
    // Ids are sorted by pack first, so the core's come before the later pack's.
    assert_eq!(a.goods, b.goods[..a.goods.len()]);
    assert_eq!(a.recipes, b.recipes[..a.recipes.len()]);
    assert_eq!(a.techniques, b.techniques[..a.techniques.len()]);
    assert_eq!(a.activities, b.activities[..a.activities.len()]);
    assert_eq!(a.skills, b.skills[..a.skills.len()]);
    assert!(
        b.goods[a.goods.len()..]
            .iter()
            .all(|g| g.id.starts_with("later:"))
    );
}

/// An invention that is sound, for one fault at a time: a tool with an effect, dug and gathered
/// for from the core's own ground.
const CHARM: &str = r#"kind = "invention"
id = "later:invention/charm"

[technique]
id = "later:technique/charm"
name = "Charms"
can = "shape a charm"
domain = "later:skill/textiles"
requires = [["core:technique/pottery"]]
tried_in = ["core:activity/make_pots"]
needs = ["core:good/clay"]
e50_h = 1000.0
learn_h = 10.0
upbringing = true

[[good]]
id = "later:good/charm"
name = "Charm"
purpose = "tool"
half_life_days = 0.0

[good.tool]
life_h = 1000.0
per_worker = 0.0
fixed = false

[[good.effect]]
verb = "serve"
target = "later:want/luck"
amount = 1.0

[[recipe]]
id = "later:recipe/shape_charm"
name = "Shape a charm"
doing = "shaping a charm"
unit_h = 1.0
inputs = [{ good = "core:good/clay", amount = 1.0 }]
outputs = [{ good = "later:good/charm", amount = 1.0 }]

[[dig]]
id = "later:activity/dig_fine_clay"
name = "Dig fine clay"
doing = "digging fine clay"
digs = "core:good/clay"

[[gather]]
id = "later:activity/pick_rushes"
name = "Pick rushes"
doing = "picking rushes"
resource = "reeds"
"#;

const LUCK: &str = r#"kind = "want"
id = "later:want/luck"
name = "Luck"
hours_per_year = 10.0
per = "person"
needs = ["core:technique/pottery"]
"#;

const CHARM_AT: &str = "invention/charm.toml";
const LUCK_AT: &str = "want/luck.toml";

#[test]
fn an_effect_and_a_want_compile_to_side_tables_once_the_kernel_reads_the_verb() {
    let files = [(CHARM_AT, CHARM), (LUCK_AT, LUCK)];
    let c = registry(load_both_as_if_live(&[], &files, &[Verb::Serve])).catalog;
    let charm = c.good_index("later:good/charm").expect("the charm");
    let luck = c.effects.want_index("later:want/luck").expect("the want");
    let does: Vec<_> = c.effects.of(charm).collect();
    assert_eq!(does.len(), 1);
    assert_eq!(
        (
            does[0].verb,
            &does[0].target,
            does[0].amount,
            does[0].quality
        ),
        (Verb::Serve, &Target::Want(luck), 1.0, 1.0)
    );
    let want = &c.effects.wants[luck];
    assert_eq!((want.hours_per_year, want.per), (10.0, Per::Person));
    assert_eq!(
        want.needs,
        [c.technique_index("core:technique/pottery")
            .expect("pottery")]
    );
    // The digging and gathering it opens are its knowers' work alone.
    let t = c.technique_index("later:technique/charm");
    for (id, behavior) in [
        ("later:activity/dig_fine_clay", Behavior::Dig),
        ("later:activity/pick_rushes", Behavior::Gather),
    ] {
        let a = &c.activities[c.index_of(id).expect(id)];
        assert_eq!((a.behavior, a.technique), (behavior, t), "{id}");
    }
}

#[test]
fn faults_in_an_invention_are_refused_by_file_table_and_code() {
    let edit = |from: &str, to: &str| {
        let out = CHARM.replacen(from, to, 1);
        assert_ne!(out, CHARM, "the edit {from:?} applies");
        out
    };
    // What is wrong, the code, the table it is laid to, and words of the message.
    let cases: Vec<(String, &str, &str, &str)> = vec![
        // The shape of the file.
        (
            edit("[[dig]]", "[[mine]]"),
            "E1001",
            "",
            "unknown table or field `mine`",
        ),
        (
            edit("[technique]", "[[technique]]"),
            "E1001",
            "",
            "an invention has one [technique]",
        ),
        (
            edit("doing = \"shaping a charm\"\n", ""),
            "E1001",
            "[[recipe]] 1",
            "missing field `doing`",
        ),
        (
            edit("[[dig]]", "[recipe.work]\nbehavior = \"rest\"\n\n[[dig]]"),
            "E1001",
            "[[recipe]] 1",
            "unknown field `behavior` in `work`",
        ),
        (
            edit("purpose = \"tool\"", "purpose = \"tool\"\nkind = \"good\""),
            "E1001",
            "[[good]] 1",
            "has no `kind`",
        ),
        (
            edit("purpose = \"tool\"", "purpose = \"tool\"\ncolour = \"red\""),
            "E1001",
            "[[good]] 1",
            "unknown field `colour`",
        ),
        // Its ids and references.
        (
            edit("id = \"later:good/charm\"", "id = \"core:good/charm\""),
            "E2002",
            "[[good]] 1",
            "names pack `core`",
        ),
        (
            edit(
                "id = \"later:recipe/shape_charm\"",
                "id = \"later:good/shape_charm\"",
            ),
            "E2003",
            "[[recipe]] 1",
            "has kind segment `good`",
        ),
        (
            edit(
                "id = \"later:activity/pick_rushes\"",
                "id = \"later:activity/shape_charm\"",
            ),
            "E2005",
            "[[gather]] 1",
            "is defined twice",
        ),
        (
            edit(
                "good = \"core:good/clay\"",
                "good = \"core:good/porcelain\"",
            ),
            "E2006",
            "[[recipe]] 1",
            "`core:good/porcelain`, which is not defined",
        ),
        (
            edit(
                "target = \"later:want/luck\"",
                "target = \"later:want/fame\"",
            ),
            "E2006",
            "[[good]] 1",
            "`effect.target` refers to `later:want/fame`",
        ),
        // What its goods do.
        (
            edit("verb = \"serve\"", "verb = \"charm\""),
            "E3001",
            "[[good]] 1",
            "unknown verb `charm`",
        ),
        (
            edit("per_worker = 0.0", "per_worker = 1.0"),
            "E3001",
            "[[good]] 1",
            "with `per_worker = 0`",
        ),
        (
            edit("half_life_days = 0.0", "half_life_days = 0.0\nfield = 5.0"),
            "E3001",
            "[[good]] 1",
            "`field` must be between 10 and 1000 m",
        ),
        (
            edit(
                "half_life_days = 0.0",
                "half_life_days = 0.0\nlook = \"A Charm\"",
            ),
            "E3001",
            "[[good]] 1",
            "`look` is one lowercase word",
        ),
        (
            edit(
                "verb = \"serve\"\ntarget = \"later:want/luck\"",
                "verb = \"know\"",
            ),
            "E3012",
            "[[good]] 1",
            "does not read the effect `know` yet",
        ),
        // Whether anyone could come to it.
        (
            edit("domain = \"later:skill/textiles\"", "domain = \"\""),
            "E3001",
            "[technique]",
            "`domain` must name the skill",
        ),
        (
            edit("e50_h = 1000.0", "e50_h = 600001.0"),
            "E3001",
            "[technique]",
            "`e50_h` must be at most 600000",
        ),
        (
            // Tried only at its own recipe.
            edit("core:activity/make_pots", "later:activity/shape_charm"),
            "E3008",
            "[technique]",
            "neither a founders' craft nor findable",
        ),
        (
            // Slag is left by smelting, and wanted by nobody.
            edit(
                "needs = [\"core:good/clay\"]",
                "needs = [\"core:good/slag\"]",
            ),
            "E3009",
            "[technique]",
            "needs `core:good/slag` at home, which nobody would want",
        ),
        (
            // Lime is burnt for mortar and concrete, which no household asks for by itself.
            edit(
                "requires = [[\"core:technique/pottery\"]]\ntried_in = [\"core:activity/make_pots\"]",
                "requires = [[\"core:technique/lime_burning\"]]\ntried_in = [\"core:activity/burn_lime\"]",
            ),
            "E3009",
            "[technique]",
            "only work nobody would do before knowing it",
        ),
        (
            edit(
                "purpose = \"tool\"\nhalf_life_days = 0.0\n\n[good.tool]\nlife_h = 1000.0\nper_worker = 0.0\nfixed = false\n\n[[good.effect]]\nverb = \"serve\"\ntarget = \"later:want/luck\"\namount = 1.0\n",
                "purpose = \"material\"\nhalf_life_days = 0.0\n",
            ),
            "E3010",
            "[[good]] 1",
            "has no use",
        ),
        (
            // Kept in, but got by no recipe, gathering or digging.
            edit(
                "[[recipe]]",
                "[[good]]\nid = \"later:good/jar\"\nname = \"Jar\"\npurpose = \"store\"\nhalf_life_days = 0.0\n\n[good.store]\nkeeps_kg = 1.0\n\n[[recipe]]",
            ),
            "E3011",
            "[[good]] 2",
            "nobody could put a cost to good `later:good/jar`",
        ),
    ];
    let sound = load_both_as_if_live(&[], &[(CHARM_AT, CHARM), (LUCK_AT, LUCK)], &[Verb::Serve]);
    assert!(sound.diagnostics.is_empty(), "{:#?}", sound.diagnostics);
    for (body, code, table, needle) in cases {
        let report = load_both_as_if_live(
            &[],
            &[(CHARM_AT, body.as_str()), (LUCK_AT, LUCK)],
            &[Verb::Serve],
        );
        assert!(report.registry.is_none(), "{needle} is refused");
        let d = report
            .diagnostics
            .iter()
            .find(|d| d.code == code && d.message.contains(needle))
            .unwrap_or_else(|| panic!("{code} {needle}: {:#?}", report.diagnostics));
        assert_eq!(d.file, format!("later/{CHARM_AT}"), "{needle}");
        assert!(d.message.starts_with(table), "{needle}: {}", d.message);
        // A fault in a table is laid to the line its header stands on.
        if !table.is_empty() {
            let header = table.split(' ').next().unwrap_or(table);
            let line = d.line.unwrap_or_else(|| panic!("{needle}: no line"));
            assert_eq!(
                body.lines().nth(line - 1).map(str::trim),
                Some(header),
                "{needle}"
            );
        }
    }
    // The invention's own id keeps to its path, as every file's does.
    let report = load_both(&[("invention/amulet.toml", CHARM)]);
    assert!(codes(&report).contains(&"E2004"), "{:?}", codes(&report));
}

#[test]
fn wants_check_their_numbers_and_the_verb_that_meets_them_is_read() {
    for (from, to, code, needle) in [
        (
            "hours_per_year = 10.0",
            "hours_per_year = 0.0",
            "E3001",
            "`hours_per_year` must be",
        ),
        (
            "per = \"person\"",
            "per = \"village\"",
            "E3001",
            "unknown `per` `village`",
        ),
        (
            "core:technique/pottery",
            "core:technique/luck",
            "E2006",
            "`needs` refers to",
        ),
    ] {
        let body = LUCK.replace(from, to);
        assert_ne!(body, LUCK);
        let report = load_both(&[(LUCK_AT, &body)]);
        assert!(
            report
                .diagnostics
                .iter()
                .any(|d| d.code == code && d.message.contains(needle)),
            "{needle}: {:#?}",
            report.diagnostics
        );
    }
    // What people know may be come upon by those whose want goes unmet, of the wants there are.
    let spoils = "spoilage = [\"core:good/grain\"]";
    let answering = |want: &str| {
        let sack = later(SACK).replace(spoils, &format!("{spoils}\nwants = [\"{want}\"]"));
        assert_ne!(sack, later(SACK));
        load_both(&[(SACK, &sack), (LUCK_AT, LUCK)])
    };
    assert_eq!(codes(&answering("later:want/fame")), ["E2006"]);
    let c = registry(answering("later:want/luck")).catalog;
    let plaiting = c.technique_index("later:technique/plaiting");
    let answers = &c.techniques[plaiting.expect("plaiting")].answers;
    assert_eq!(
        answers.wants,
        [c.effects.want_index("later:want/luck").expect("luck")]
    );
    // Where nothing is read the charm is refused; by the verbs the kernel reads it is not.
    let report = load_both(&[(CHARM_AT, CHARM), (LUCK_AT, LUCK)]);
    assert_eq!(codes(&report), ["E3012"]);
    let live = civ_agents::effects::LIVE;
    let report = load_both_as_if_live(&[], &[(CHARM_AT, CHARM), (LUCK_AT, LUCK)], live);
    assert!(report.diagnostics.is_empty(), "{:#?}", report.diagnostics);
    // And a good that uses a verb nothing reads yet still is.
    let telling = CHARM.replace(
        "verb = \"serve\"\ntarget = \"later:want/luck\"",
        "verb = \"tell\"",
    );
    assert_ne!(telling, CHARM);
    assert!(!live.contains(&Verb::Tell));
    let report = load_both_as_if_live(&[], &[(CHARM_AT, &telling), (LUCK_AT, LUCK)], live);
    assert!(codes(&report).contains(&"E3012"), "{:?}", codes(&report));
}

#[test]
fn the_core_names_nothing_of_another_pack() {
    let knapping =
        real("technique/knapping.toml").replace("core:skill/knapping", "later:skill/textiles");
    let report = load_both_as_if_live(
        &[("technique/knapping.toml", &knapping)],
        &[(SACK, &later(SACK))],
        &[],
    );
    let found: Vec<_> = report
        .diagnostics
        .iter()
        .map(|d| (d.code, d.file.as_str()))
        .collect();
    assert_eq!(found, [("E2007", "core/technique/knapping.toml")]);
}

/// Two inventions, each waiting on the other through digging that only those who know the first can
/// do: tin ore is dug by those who can find it, who needed a tin axe at home, which is made of it.
#[test]
fn an_ore_that_only_its_own_invention_digs_opens_nothing_that_waits_on_it() {
    let ore = real("good/copper_ore.toml").replace("copper_ore", "tin_ore");
    let land = format!(
        "{}\n{}",
        real("land/temperate_valley.toml"),
        r#"
[[deposit]]
good = "core:good/tin_ore"
slope = [0.0, 10.0]
hand_m = [0.0, 1000.0]
per_km2 = 0.1
radius_m = [10.0, 30.0]
top_m = [0.0, 2.0]
thickness_m = [1.0, 2.0]
quality = [0.5, 1.0]
exposed_share = 0.5
density_kg_m3 = 2000.0
"#
    );
    let core = [
        ("good/tin_ore.toml", ore.as_str()),
        ("land/temperate_valley.toml", land.as_str()),
    ];
    let finding = r#"kind = "invention"
id = "later:invention/tin_finding"

[technique]
id = "later:technique/tin_finding"
name = "Finding tin"
can = "tell tin stone and dig it"
domain = "later:skill/textiles"
requires = []
tried_in = ["core:activity/dig_clay"]
needs = ["later:good/tin_axe"]
e50_h = 1000.0
learn_h = 10.0
upbringing = true

[[dig]]
id = "later:activity/dig_tin"
name = "Dig tin stone"
doing = "digging tin stone"
digs = "core:good/tin_ore"
"#;
    let smelting = r#"kind = "invention"
id = "later:invention/tin_smelting"

[technique]
id = "later:technique/tin_smelting"
name = "Smelting tin"
can = "smelt tin stone and cast an axe"
domain = "later:skill/textiles"
requires = []
tried_in = ["core:activity/make_pots"]
needs = ["core:good/tin_ore"]
e50_h = 1000.0
learn_h = 10.0
upbringing = true

[[good]]
id = "later:good/tin_axe"
name = "Tin axe"
purpose = "tool"
half_life_days = 0.0

[good.tool]
life_h = 1000.0
per_worker = 0.0
fixed = false
serves = "core:good/axe"

[[recipe]]
id = "later:recipe/cast_tin_axe"
name = "Cast a tin axe"
doing = "casting a tin axe"
unit_h = 1.0
inputs = [{ good = "core:good/tin_ore", amount = 1.0 }]
outputs = [{ good = "later:good/tin_axe", amount = 1.0 }]
"#;
    let shut = |finding: &str| -> Vec<String> {
        let report = load_both_as_if_live(
            &core,
            &[
                ("invention/tin_finding.toml", finding),
                ("invention/tin_smelting.toml", smelting),
            ],
            &[],
        );
        // Nobody wants the ore before they can smelt it either (E3009); nothing else is wrong.
        for d in &report.diagnostics {
            assert!(["E3008", "E3009"].contains(&d.code), "{d}");
        }
        report
            .diagnostics
            .into_iter()
            .filter(|d| d.code == "E3008")
            .map(|d| d.file)
            .collect()
    };
    assert_eq!(
        shut(finding),
        [
            "later/invention/tin_finding.toml",
            "later/invention/tin_smelting.toml"
        ]
    );
    // Found with clay at home instead, it is open, and the smelting after it.
    let open = finding.replace("later:good/tin_axe", "core:good/clay");
    let none: [&str; 0] = [];
    assert_eq!(shut(&open), none);
}

/// Coal is brought home only by those who know how to burn it, so what needs coal waits on that.
#[test]
fn a_route_counts_the_find_that_digging_what_it_needs_takes() {
    let charm = CHARM.replace(
        "needs = [\"core:good/clay\"]",
        "needs = [\"core:good/coal\"]",
    );
    let files = [(CHARM_AT, charm.as_str()), (LUCK_AT, LUCK)];
    let c = registry(load_both_as_if_live(&[], &files, &[Verb::Serve]));
    let at = |id: &str| c.catalog.technique_index(id).expect(id);
    let finds = |id: &str| &c.reach.techniques[at(id)].route.as_ref().expect(id).finds;
    let coal = at("core:technique/coal_burning");
    assert_eq!(
        finds("later:technique/charm"),
        &[coal, at("later:technique/charm")]
    );
    // It is found where coal shows, before anyone can dig it.
    assert_eq!(finds("core:technique/coal_burning"), &[coal]);
    assert!(finds("core:technique/portland_cement").contains(&coal));
}

/// What finding takes, by hand (docs/briefs/breadth-first.md §3): a craft of 100,000 h is some
/// 144,000 h of trying on average, so 41 years for 150 people of whom 35 try 100 hours each.
#[test]
fn the_reach_report_adds_up_a_route_and_says_what_nobody_would_want() {
    let c = load(&repo_content()).registry.expect("the content loads");
    let at = |id: &str| c.catalog.technique_index(id).expect(id);
    let of = |id: &str| &c.reach.techniques[at(id)];
    assert!(of("core:technique/pottery").founders);
    let firing = of("core:technique/firing").route.as_ref().expect("a route");
    assert_eq!(firing.finds, [at("core:technique/firing")]);
    let mean = 100_000.0 / std::f64::consts::LN_2;
    assert!((firing.hours - mean).abs() < 1e-6, "{}", firing.hours);
    // The dynamo stands on finds of its own, each counted once.
    let dynamo = of("core:technique/dynamo").route.as_ref().expect("a route");
    let sum: f64 = dynamo
        .finds
        .iter()
        .map(|&t| c.catalog.techniques[t].e50_h / std::f64::consts::LN_2)
        .sum();
    assert!((dynamo.hours - sum).abs() < 1e-6);
    for id in ["core:technique/firing", "core:technique/copper_smelting"] {
        assert!(dynamo.finds.contains(&at(id)), "{id}");
    }
    // One takes 120 kg of copper and 200 of iron: at least the ore those hold.
    assert!(dynamo.ore_to_make[0] > 200.0 && dynamo.ore_to_make[1] > 120.0);
    // Blooms are wanted by nobody who cannot forge them, nor charcoal by anybody before iron, but
    // those who know how they are made could make a handful to try with (slice B30). Copper ore is
    // wanted by nobody who cannot smelt it either, but those who know where it lies fetch some to
    // try (slice B06); clay is wanted by everyone who makes pots.
    let goods = |id: &str| -> Vec<&str> {
        of(id)
            .unwanted
            .iter()
            .map(|&g| c.catalog.goods[g].id.as_str())
            .collect()
    };
    for id in ["firing", "copper_smelting", "bloomery", "forging"] {
        let id = format!("core:technique/{id}");
        assert!(goods(&id).is_empty(), "{id}: {:?}", goods(&id));
    }
    // Each step from fire to current is tried at some work people do before they know it, and the
    // first engine by a way that asks for no coal, which many places have none of (slice B30).
    for id in [
        "firing",
        "charcoal_burning",
        "copper_smelting",
        "bloomery",
        "forging",
        "atmospheric_engine",
        "gas_engine",
        "dynamo",
        "telegraphy",
    ] {
        assert!(!of(&format!("core:technique/{id}")).idle_work, "{id}");
    }
    let engine = of("core:technique/atmospheric_engine").route.as_ref();
    let finds = &engine.expect("a route").finds;
    assert!(finds.contains(&at("core:technique/forging")));
    assert!(!finds.contains(&at("core:technique/coal_burning")));
    let sack = of("later:technique/plaiting");
    assert!(
        sack.unwanted.is_empty() && !sack.idle_work,
        "reeds roof homes"
    );
    // Spacing births is no founders' craft, and is come to by itself from work anyone does, with
    // nothing in hand (slice B13a).
    let spacing = of("later:technique/sparing_births");
    let route = spacing.route.as_ref().expect("a route");
    assert_eq!(route.finds, [at("later:technique/sparing_births")]);
    assert!((route.hours - 10_000.0 / std::f64::consts::LN_2).abs() < 1e-6);
    assert!(!spacing.founders && !spacing.idle_work && spacing.unwanted.is_empty());
    let text = c.reach.report(&c.catalog, 1.0, None);
    for line in [
        "nor could make a handful of (0):",
        "later:technique/plaiting",
        "later:technique/sparing_births",
        "No route (0):",
    ] {
        assert!(text.contains(line), "{line} in\n{text}");
    }
    println!("{text}");
}
