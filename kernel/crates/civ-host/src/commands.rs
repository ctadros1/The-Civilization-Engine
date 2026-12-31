//! The command line's one-shot commands: create a world, inspect and verify saves, validate
//! content.

use std::path::Path;
use std::process::ExitCode;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use anyhow::{Context, anyhow};
use civ_content::ContentRegistry;
use civ_core::SimTime;
use civ_schema::SAVE_EXTENSION;
use civ_sim::{NewWorld, Sim, persist};
use commons_persist::{Limits, SaveDir, SaveKind, SnapshotReader, hex};

/// Loads content, printing every diagnostic. Fails when there are errors.
pub fn load_content(root: &Path) -> anyhow::Result<ContentRegistry> {
    let report = civ_content::load(root);
    for diagnostic in &report.diagnostics {
        eprintln!("{diagnostic}");
    }
    let errors = report.error_count();
    report.registry.ok_or_else(|| {
        anyhow!(
            "the content in {} has {errors} error(s); run `civ-host content validate`",
            root.display()
        )
    })
}

/// `civ-host content validate`: prints diagnostics (or the JSON report) and fails on errors.
pub fn content_validate(root: &Path, json: bool) -> ExitCode {
    let report = civ_content::load(root);
    if json {
        println!("{}", report.to_json());
    } else {
        for diagnostic in &report.diagnostics {
            println!("{diagnostic}");
        }
        match &report.registry {
            Some(registry) => println!(
                "content OK: {} pack(s), {} world preset(s), {} regime(s), people `{}`, land \
                 `{}`, {} activities, {} goods, {} techniques, fingerprint {}",
                registry.packs.len(),
                registry.presets.len(),
                registry.catalog.regimes.len(),
                registry.people.id,
                registry.land.id,
                registry.catalog.activities.len(),
                registry.catalog.goods.len(),
                registry.catalog.techniques.len(),
                registry.fingerprint_hex()
            ),
            None => println!("content has {} error(s)", report.error_count()),
        }
    }
    if report.registry.is_some() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// What `civ-host new` makes.
#[derive(Clone, Debug)]
pub struct NewOptions {
    /// World-generation seed.
    pub seed: u64,
    /// Preset id; the content's default when absent.
    pub preset: Option<String>,
    /// Cells per side.
    pub size: u32,
    /// World name.
    pub name: String,
    /// Days the founding band lives before the world is saved.
    pub days: u32,
    /// Property regime id; the content's default when absent.
    pub regime: Option<String>,
    /// Start id: techniques founders bring besides the people profile's; none when absent.
    pub start: Option<String>,
    /// Culture id of each founding group, the first band's first; empty entries and none past
    /// the end are groups drawn as the content does.
    pub cultures: Vec<String>,
    /// Founding band size (0: the content's default).
    pub band: u32,
    /// Families the observer sends to the village as it is founded.
    pub families: u32,
    /// Techniques the observer introduces to the band's eldest grown founder as the world
    /// begins (the god tool, ADR-0008 §6), by id.
    pub introduce: Vec<String>,
    /// Neighbouring founding groups' sizes (ADR-0018 §1), and whether the groups know where the
    /// others camped.
    pub neighbours: Vec<u32>,
    pub neighbours_known: bool,
    /// The world's identity, which orders the events of an instant (a world made twice with
    /// the same seed and identity lives the same life); a fresh one when absent.
    pub identity: Option<[u8; 16]>,
}

/// The observer introduces technique `technique` (an id) to the eldest grown founder of the
/// world's first household, as from elsewhere (the god tool, ADR-0008 §6); returns their name.
pub fn introduce(sim: &mut Sim, technique: &str) -> anyhow::Result<String> {
    let now = sim.now();
    let people = sim.people();
    let first = people
        .households
        .iter()
        .map(|(_, h)| h)
        .min_by_key(|h| h.id)
        .ok_or_else(|| anyhow!("nobody lives in the world"))?;
    let eldest = first
        .members
        .iter()
        .filter_map(|m| people.person(*m))
        .filter(|p| p.age_years(now) >= 15.0)
        .max_by(|a, b| a.age_years(now).total_cmp(&b.age_years(now)))
        .ok_or_else(|| anyhow!("the first household has nobody grown"))?;
    let (id, name) = (eldest.id, people.name_of(eldest.id));
    sim.introduce_technique(id, technique, false)
        .map_err(|e| anyhow!(e))?;
    Ok(name)
}

/// `civ-host new`: generates a world, lets it live `days` days, saves it and prints a summary.
pub fn new_world(
    content: &ContentRegistry,
    saves: &Path,
    options: &NewOptions,
) -> anyhow::Result<()> {
    let preset_id = options
        .preset
        .clone()
        .unwrap_or_else(|| content.default_preset().id.clone());
    let started = Instant::now();
    let mut last_stage = "";
    let request = NewWorld {
        name: options.name.clone(),
        seed: options.seed,
        preset_id,
        size_cells: options.size,
        band_size: options.band,
        neighbours: options.neighbours.clone(),
        neighbours_known: options.neighbours_known,
        start_id: options.start.clone().unwrap_or_default(),
        cultures: options.cultures.clone(),
        regime_id: options.regime.clone().unwrap_or_default(),
    };
    let mut sim = match options.identity {
        Some(id) => Sim::create_for_tests(&request, content, id)?,
        None => Sim::create(
            &request,
            content,
            &mut |p| {
                if p.stage != last_stage {
                    eprintln!("{:>4.0}%  {}", p.fraction * 100.0, p.stage);
                    last_stage = p.stage;
                }
            },
            &AtomicBool::new(false),
        )?,
    };
    // Printed so that this world can be made again exactly (`--identity`).
    println!("identity {}", sim.meta().world_id_hex());
    let generated = started.elapsed();
    if let Some(mark) = sim.scenario_mark() {
        println!("{mark}");
        for told in sim.told_in_place() {
            println!("in place: {told}");
        }
    }
    if options.families > 0 {
        let people = sim.send_families_to_hearth(options.families);
        println!("{} families sent: {people} people came", options.families);
    }
    for technique in &options.introduce {
        let who = introduce(&mut sim, technique)?;
        println!("the observer introduced {technique} to {who}");
    }
    if options.days > 0 {
        let lived = Instant::now();
        sim.advance_minutes(i64::from(options.days) * civ_core::time::MINUTES_PER_DAY)?;
        let fields = &sim.land().fields;
        let ha: f64 = fields.iter().map(|f| f.area_ha()).sum();
        let huts = &sim.land().buildings;
        let records = &sim.people().records;
        let born = records
            .values()
            .filter(|r| r.origin == civ_agents::Origin::Born)
            .count();
        let died = records.values().filter(|r| r.died.is_some()).count();
        let left = records.values().filter(|r| r.left.is_some()).count();
        let trails = sim.land().wear.trails();
        let trail_km = trails.iter().fold(0.0f32, |m, t| m + t.length_m()) / 1000.0;
        println!(
            "lived {} days in {:.1} s: {} people ({born} born, {died} died, {left} left), {} \
             fields ({ha:.2} ha), {} huts ({} roofed), {} trails ({trail_km:.1} km), {} \
             chronicle entries",
            options.days,
            lived.elapsed().as_secs_f64(),
            sim.people().living(),
            fields.len(),
            huts.len(),
            huts.iter().filter(|b| b.roofed()).count(),
            trails.len(),
            sim.people().chronicle.len()
        );
    }
    let published = save_world(&mut sim, saves, "Created from the command line")?;
    let (meta, stats, map) = (sim.meta(), sim.stats(), sim.map());
    let (x, y) = map.extent_m();
    println!(
        "“{}”: seed {}, {}, {}×{} cells ({:.1} × {:.1} km), generated in {:.1} s",
        meta.name,
        meta.seed,
        meta.preset_id,
        map.width,
        map.height,
        x / 1000.0,
        y / 1000.0,
        generated.as_secs_f64()
    );
    println!(
        "  elevation {:.0} to {:.0} m; land {:.0}%, ocean {:.0}%, gentle land {:.0}%",
        stats.min_elevation_m,
        stats.max_elevation_m,
        stats.land_fraction * 100.0,
        stats.ocean_fraction * 100.0,
        stats.gentle_land_fraction * 100.0
    );
    println!(
        "  {} river reaches ({:.1} km, largest {:.1} m³/s, order {}), {} lakes ({} closed)",
        stats.reaches,
        stats.river_length_km,
        stats.max_discharge_m3s,
        stats.max_order,
        stats.lakes,
        stats.closed_lakes
    );
    println!(
        "saved {} ({} bytes)",
        published.path.display(),
        published.file_len
    );
    Ok(())
}

/// Saves `sim` as a new manual save in its own world folder in `saves` (the folder's name from
/// the world's name and identity, made if need be), as `civ-host new` and `civ-host run
/// --save-at` do.
pub fn save_world(
    sim: &mut Sim,
    saves: &Path,
    label: &str,
) -> anyhow::Result<commons_persist::Published> {
    let dir = SaveDir::create(
        saves.join(persist::world_dir_name(sim.meta())),
        SAVE_EXTENSION,
    )
    .with_context(|| format!("could not create a save folder in {}", saves.display()))?;
    Ok(persist::save(sim, &dir, SaveKind::Manual, label)?)
}

/// Civil date and time of Unix milliseconds, UTC (proleptic Gregorian).
pub fn format_unix_ms(ms: i64) -> String {
    let secs = ms.div_euclid(1000);
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    // Howard Hinnant's days-to-civil algorithm.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02} UTC",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

/// `civ-host save info`: prints a save's header, manifest and compatibility.
pub fn save_info(path: &Path, content: &ContentRegistry) -> anyhow::Result<()> {
    let reader = SnapshotReader::open_file(path, Limits::default())
        .with_context(|| format!("{} is not a readable save", path.display()))?;
    let info = reader.info();
    let engine = String::from_utf8_lossy(&info.engine_tag)
        .trim_end_matches('\0')
        .to_owned();
    let summary = persist::describe(path, content);
    println!("file        {}", path.display());
    println!("size        {} bytes", reader.file_len());
    println!("engine      {engine}, world schema {}", info.schema_version);
    println!(
        "world       “{}” ({})",
        summary.world_name,
        hex(&info.world_id)
    );
    if let Some(mark) = summary.scenario_mark {
        println!("scenario    {mark}");
    }
    println!("snapshot    {}", hex(&info.snapshot_id));
    println!(
        "parent      {}",
        info.parent_id
            .map_or_else(|| "none".to_owned(), |p| hex(&p))
    );
    println!("generation  {}", info.generation);
    println!("written     {}", format_unix_ms(info.created_unix_ms));
    println!(
        "sim time    {} (minute {})",
        SimTime::from_minutes(info.sim_time),
        info.sim_time
    );
    println!("label       {}", info.label);
    println!(
        "content     {}{}",
        hex(&info.content_fingerprint),
        if summary.content_changed {
            " (differs from the loaded content)"
        } else {
            ""
        }
    );
    println!(
        "loadable    {}{}",
        if summary.compatible { "yes" } else { "no" },
        if summary.note.is_empty() {
            String::new()
        } else {
            format!(": {}", summary.note)
        }
    );
    println!();
    println!(
        "{:<8} {:>5} {:>3} {:>5} {:>12} {:>12}",
        "section", "chunk", "ver", "codec", "stored", "raw"
    );
    for chunk in reader.chunks() {
        println!(
            "{:<8} {:>5} {:>3} {:>5} {:>12} {:>12}",
            chunk.tag.as_str(),
            chunk.index,
            chunk.version,
            format!("{:?}", chunk.codec).to_lowercase(),
            chunk.stored_len,
            chunk.raw_len
        );
    }
    Ok(())
}

/// `civ-host save verify`: checks every byte and loads the world. Fails if anything is wrong.
pub fn save_verify(path: &Path, content: &ContentRegistry) -> ExitCode {
    let checked = SnapshotReader::open_file(path, Limits::default()).and_then(|mut reader| {
        reader.verify_all()?;
        Ok(reader.chunks().len())
    });
    let chunks = match checked {
        Ok(chunks) => chunks,
        Err(e) => {
            println!("FAILED: {e}");
            return ExitCode::FAILURE;
        }
    };
    match persist::load(path, content) {
        Ok(sim) => {
            println!(
                "OK: {chunks} chunks verified; “{}” ({}×{} cells, {}) loads",
                sim.meta().name,
                sim.map().width,
                sim.map().height,
                sim.date()
            );
            if sim.content_changed() {
                println!("note: it was saved with different content than is loaded now");
            }
            if sim.banks_mended() > 0 {
                println!(
                    "note: an older version's records of {} flood bank(s) were out by a rounding; \
                     they are set right as it loads",
                    sim.banks_mended()
                );
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            println!("FAILED: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unix_times_format_as_utc() {
        assert_eq!(format_unix_ms(0), "1970-01-01 00:00:00 UTC");
        assert_eq!(format_unix_ms(951_782_400_000), "2000-02-29 00:00:00 UTC");
        assert_eq!(format_unix_ms(1_790_000_000_123), "2026-09-21 14:13:20 UTC");
        assert_eq!(format_unix_ms(-1000), "1969-12-31 23:59:59 UTC");
    }
}
