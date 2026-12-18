//! Gate C's harvest, field by field (ADR-0032 §5; PROJECT_PLAN §9, "Gate C's valley harvest moved
//! with its fixture"): one of the gate's fixtures lived its compared year both ways, Detailed and
//! household-resolved, a day at a time, and each field's season told: when it was broken,
//! prepared, sown, reaped, carried and threshed, the person-hours each stage took, and what its
//! harvest lost to late sowing, to weeds and to standing ripe. Nothing here changes what anyone
//! does; it reads each midnight and prints.
//!
//! ```sh
//! cargo run --release -p civ-host --example gatec_harvest -- [fixture 1|2] [stream] [save dir]
//! ```
//!
//! The fixture is made as `consistency` makes it (founded with the gate's identity and lived by
//! the minute to 1 January of year 3) and kept in the save folder, so that a second probe of it
//! starts from the same save.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use civ_content::ContentRegistry;
use civ_core::SimTime;
use civ_core::time::MINUTES_PER_DAY;
use civ_host::consistency::{FIXTURES, RUN_YEAR, SIZE};
use civ_land::fields::{Field, FieldStage};
use civ_schema::SAVE_EXTENSION;
use civ_sim::{Approximations, NewWorld, SPEED_1X, SPEED_MAX, Sim, persist};
use commons_persist::{SaveDir, SaveKind};

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let fixture: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(1);
    let stream: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(1);
    let dir = PathBuf::from(args.next().unwrap_or_else(|| "gatec-fixtures".to_owned()));
    match probe(fixture.clamp(1, FIXTURES.len()) - 1, stream, &dir) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("gatec_harvest: {e}");
            ExitCode::FAILURE
        }
    }
}

fn probe(index: usize, stream: u64, dir: &Path) -> Result<(), String> {
    let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
        .ok_or("content/ is not above the crate")?;
    let content = civ_content::load(&root)
        .registry
        .ok_or("the content does not load")?;
    let save = fixture_save(&content, dir, index)?;
    let which = std::env::var("GATEC_SIDES").unwrap_or_else(|_| "detailed,household".to_owned());
    let mut seasons = Vec::new();
    for side in which.split(',') {
        let household = side == "household";
        let s = live(&content, &save, stream, household)?;
        seasons.push((side.to_owned(), s));
    }
    for (side, s) in &seasons {
        s.print(side);
    }
    if seasons.len() == 2 {
        compare(&seasons[0].1, &seasons[1].1);
    }
    Ok(())
}

/// The fixture's save, made as `consistency::fixture` makes it, or kept from an earlier probe.
fn fixture_save(content: &ContentRegistry, dir: &Path, index: usize) -> Result<PathBuf, String> {
    let sub = dir.join(format!("fixture-{}", index + 1));
    let kept = sub.join(format!("kept.{SAVE_EXTENSION}"));
    if kept.exists() {
        return Ok(kept);
    }
    let (preset, seed) = FIXTURES[index];
    let mut identity = [0u8; 16];
    identity[..8].copy_from_slice(&0x6761_7465_625f_6230u64.to_le_bytes());
    identity[8..].copy_from_slice(&seed.to_le_bytes());
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: format!("Gate B {}", index + 1),
            seed,
            preset_id: preset.to_owned(),
            size_cells: SIZE,
            band_size: 0,
            neighbours: Vec::new(),
            neighbours_known: false,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content,
        identity,
    )
    .map_err(|e| e.to_string())?;
    let start = SimTime::from_date(RUN_YEAR, 1, 1, 0, 0)
        .ok_or("no first of January")?
        .minutes();
    sim.advance_minutes(start - sim.now().minutes())
        .map_err(|e| e.to_string())?;
    let saves = SaveDir::create(&sub, SAVE_EXTENSION).map_err(|e| e.to_string())?;
    let saved =
        persist::save(&mut sim, &saves, SaveKind::Manual, "gate b").map_err(|e| e.to_string())?;
    std::fs::copy(&saved.path, &kept).map_err(|e| e.to_string())?;
    eprintln!(
        "fixture {} made: {} people",
        index + 1,
        sim.people().living()
    );
    Ok(kept)
}

/// One field's year, as each midnight found it (days of the year, from 0).
#[derive(Clone, Debug, Default)]
struct Season {
    household: u64,
    area: f64,
    ground: f64,
    /// The day it was first seen, and whether it was broken then.
    seen: i64,
    broken0: bool,
    broken: Option<i64>,
    prepared: Option<i64>,
    /// The day it lay prepared past the window and went back to fallow, unsown.
    lapsed: Option<i64>,
    sown: Option<i64>,
    ripe: Option<i64>,
    reaped: Option<i64>,
    carried: Option<i64>,
    threshed: Option<i64>,
    /// Person-hours put into each stage's work in the year: break/prepare, sow, tend, reap.
    hours: [f64; 4],
    /// Days on which its stage's work was done (any hours): prepare, sow, reap.
    work_days: [u32; 3],
    /// Days within the window it lay prepared and unsown.
    prepared_idle: u32,
    tended: f64,
    tend_need: f64,
    taken: f64,
    timeliness: f64,
    tending: f64,
    kept: f64,
    limit: String,
    /// At reaping: the ground, the water factor, the water needed and had, days submerged.
    water: (f64, f64, f64, f64, u16),
}

#[derive(Default)]
struct Year {
    fields: BTreeMap<u64, Season>,
    /// By day of the year in the spring: hectares prepared (not yet sown) and sown that day.
    spring: Vec<(i64, f64, f64, f64)>,
    living: usize,
    farm_h: f64,
    /// Each day's weather: precipitation and mean temperature.
    wx: Vec<(i64, f64, f64)>,
    /// Each day's hours of field work, all told, and walking, by the time-use counts.
    farm_days: Vec<(i64, f64, f64)>,
    /// Hours by behaviour over the spring's work (days 59 to 125 of the year).
    spring_hours: Vec<(String, f64)>,
}

impl Year {
    fn print(&self, side: &str) {
        println!("== {side}: {} living at the year's end", self.living);
        for (id, s) in &self.fields {
            println!(
                "field {side} id={id} hh={} area={:.3} ground={:.2} seen={} broken0={} broken={} \
                 prepared={} lapsed={} sown={} ripe={} reaped={} carried={} threshed={} \
                 h_prep={:.1} h_sow={:.1} h_tend={:.1} h_reap={:.1} days_prep={} days_sow={} \
                 days_reap={} idle={} tended={:.0}/{:.0} taken={:.1} timely={:.3} tending={:.3} \
                 kept={:.3} limit={} water={:?}",
                s.household,
                s.area,
                s.ground,
                s.seen,
                s.broken0,
                d(s.broken),
                d(s.prepared),
                d(s.lapsed),
                d(s.sown),
                d(s.ripe),
                d(s.reaped),
                d(s.carried),
                d(s.threshed),
                s.hours[0],
                s.hours[1],
                s.hours[2],
                s.hours[3],
                s.work_days[0],
                s.work_days[1],
                s.work_days[2],
                s.prepared_idle,
                s.tended,
                s.tend_need,
                s.taken,
                s.timeliness,
                s.tending,
                s.kept,
                s.limit,
                s.water,
            );
        }
        for (day, prepared, sown, fallow_broken) in &self.spring {
            println!(
                "spring {side} day={day} prepared_ha={prepared:.3} sown_ha={sown:.3} \
                 fallow_broken_ha={fallow_broken:.3}"
            );
        }
        let wx: f64 = self
            .wx
            .iter()
            .map(|(d, p, t)| (*d as f64 + 1.0) * (p + 0.1 * t))
            .sum();
        println!("weather {side} days={} digest={wx:.6}", self.wx.len());
        for (day, farm, walk) in &self.farm_days {
            if (55..=130).contains(day) {
                println!("farmday {side} day={day} farm_h={farm:.1} walk_h={walk:.1}");
            }
        }
        let mut line = format!("springhours {side}");
        for (b, h) in &self.spring_hours {
            line.push_str(&format!(" {b}={h:.0}"));
        }
        println!("{line}");
        let sown: Vec<&Season> = self.fields.values().filter(|s| s.sown.is_some()).collect();
        let area: f64 = sown.iter().map(|s| s.area).sum();
        let taken: f64 = self.fields.values().map(|s| s.taken).sum();
        let mean_sow = sown
            .iter()
            .filter_map(|s| s.sown.map(|d| d as f64 * s.area))
            .sum::<f64>()
            / area.max(1e-9);
        // Each loss against what the field would have given without any of the three (the soil's
        // limit aside).
        let whole = |s: &Season| s.taken / (s.kept * s.tending * s.timeliness).max(1e-9);
        let loss = |f: &dyn Fn(&Season) -> f64| {
            sown.iter()
                .filter(|s| s.reaped.is_some())
                .map(|s| f(s))
                .sum::<f64>()
        };
        let late = loss(&|s| whole(s) * (1.0 - s.timeliness));
        let weeds = loss(&|s| whole(s) * s.timeliness * (1.0 - s.tending));
        let standing = loss(&|s| whole(s) * s.timeliness * s.tending * (1.0 - s.kept));
        println!(
            "summary {side} fields_sown={} area_sown={area:.3} taken={taken:.0} \
             kg_per_ha={:.1} mean_sow_day={mean_sow:.2} late_loss={late:.0} weed_loss={weeds:.0} \
             standing_loss={standing:.0} per_person={:.2} farm_h={:.0}",
            sown.len(),
            taken / area.max(1e-9),
            taken / self.living.max(1) as f64,
            self.farm_h,
        );
    }
}

fn d(x: Option<i64>) -> i64 {
    x.unwrap_or(-1)
}

/// Lives the fixture's year from `save`: Detailed, or (as Gate C's household runs) its first day
/// Accelerated and every later day household-resolved.
fn live(
    content: &ContentRegistry,
    save: &Path,
    stream: u64,
    household: bool,
) -> Result<Year, String> {
    let mut sim = persist::load(save, content).map_err(|e| e.to_string())?;
    sim.redraw_tiebreak_for_tests(stream);
    if household {
        sim.set_approximations(Approximations {
            leisure_blocks: true,
            household_view: true,
            views_by_party: true,
        });
        sim.set_speed(SPEED_MAX).map_err(|e| e.to_string())?;
        if std::env::var_os("GATEC_FROM_MIDNIGHT").is_none() {
            sim.advance_minutes(1).map_err(|e| e.to_string())?;
        }
        let all: Vec<_> = sim.land().settlements.iter().map(|s| s.id).collect();
        sim.set_household_resolved(all);
    } else {
        sim.set_approximations(Approximations::NONE);
        sim.set_speed(SPEED_1X).map_err(|e| e.to_string())?;
    }
    let day0 = SimTime::from_date(RUN_YEAR, 1, 1, 0, 0).map_or(0, |t| t.day_index());
    let end = SimTime::from_date(RUN_YEAR + 1, 1, 1, 0, 0).map_or(0, |t| t.minutes());
    let year = i32::try_from(RUN_YEAR).unwrap_or(3);
    let mut out = Year::default();
    let mut before: BTreeMap<u64, Field> = sim
        .land()
        .fields
        .iter()
        .map(|f| (f.id.get(), f.clone()))
        .collect();
    let farm = civ_agents::Behavior::ALL
        .iter()
        .position(|&b| b == civ_agents::Behavior::Farm);
    let work_of = |sim: &Sim| -> (Vec<f64>, f64) {
        let t = &sim.people().time_use;
        (t.work.to_vec(), t.walking)
    };
    let (mut last_work, mut last_walk) = work_of(&sim);
    let mut spring_from: Option<Vec<f64>> = None;
    // `GATEC_SAMPLE`: Detailed, the spring's work days lived ten minutes at a time, each living
    // person's activity tallied by behaviour, by whether the sun is up, and by the minute from
    // sunrise.
    let sample = std::env::var_os("GATEC_SAMPLE").is_some() && !household;
    let mut tally: BTreeMap<(String, &'static str), f64> = BTreeMap::new();
    let mut by_hour: BTreeMap<(String, i64), f64> = BTreeMap::new();
    while sim.now().minutes() < end {
        let doy_now = sim.now().day_index() - day0;
        let step = if sample && (59..=125).contains(&doy_now) {
            10
        } else {
            (end - sim.now().minutes()).min(MINUTES_PER_DAY - sim.now().minute_of_day())
        };
        sim.advance_minutes(step).map_err(|e| e.to_string())?;
        if step == 10 {
            let rules = sim.rules().clone();
            let (rise, set) = civ_agents::needs::daylight(
                rules.people.latitude_deg,
                civ_land::day_of_year(sim.now().day_index()),
            );
            let m = sim.now().minute_of_day();
            let up = if m >= rise && m < set { "day" } else { "dark" };
            for (_, p) in sim.people().people.iter() {
                let b = if p.asleep {
                    "Asleep".to_owned()
                } else {
                    rules
                        .catalog
                        .activities
                        .get(usize::from(p.act.def))
                        .map_or("none".to_owned(), |a| format!("{:?}", a.behavior))
                };
                *tally.entry((b.clone(), up)).or_default() += 10.0 / 60.0;
                *by_hour.entry((b, (m - rise).div_euclid(60))).or_default() += 10.0 / 60.0;
            }
        }
        if sim.now().minute_of_day() != 0 {
            continue;
        }
        // The day the changes seen were made: a household-resolved day is lived at the midnight
        // that begins it, a Detailed one by the midnight that ends it.
        let lived = sim.now().day_index() - i64::from(!household);
        let day = lived - day0;
        let rules = sim.rules().clone();
        let crops = &rules.catalog.crops;
        let (mut prepared_ha, mut sown_ha, mut fallow_ha) = (0.0, 0.0, 0.0);
        for f in &sim.land().fields {
            let Some(crop) = crops.get(usize::from(f.crop)) else {
                continue;
            };
            let s = out.fields.entry(f.id.get()).or_insert_with(|| Season {
                household: f.household.get(),
                area: f.area_ha(),
                ground: f64::from(f.ground),
                seen: day,
                broken0: f.broken,
                ..Season::default()
            });
            s.household = f.household.get();
            s.area = f.area_ha();
            match f.stage {
                FieldStage::Prepared => prepared_ha += s.area,
                FieldStage::Sown if f.sown_day - day0 == day => sown_ha += s.area,
                FieldStage::Fallow if f.broken => fallow_ha += s.area,
                _ => {}
            }
            let prev = before.get(&f.id.get());
            // Hours done since the last midnight: within one stage, the rise in its work; across
            // a stage's end, what the old stage still wanted and the new one's work.
            if let Some(p) = prev {
                let slot = |stage: FieldStage| match stage {
                    FieldStage::Fallow => Some(0),
                    FieldStage::Prepared => Some(1),
                    FieldStage::Sown => Some(3),
                    _ => None,
                };
                let mut add = |stage: FieldStage, h: f64| {
                    if h > 1e-6
                        && let Some(i) = slot(stage)
                    {
                        s.hours[i] += h;
                        s.work_days[i.min(2)] += 1;
                    }
                };
                let lapsed = p.stage == FieldStage::Prepared && f.stage == FieldStage::Fallow;
                if lapsed {
                    s.lapsed = Some(day);
                } else if p.stage == f.stage && p.broken == f.broken {
                    add(f.stage, f64::from(f.work_h - p.work_h));
                } else {
                    add(
                        p.stage,
                        (p.stage_work_h(crop) - f64::from(p.work_h)).max(0.0),
                    );
                    if f.stage != FieldStage::Sown {
                        add(f.stage, f64::from(f.work_h));
                    }
                }
                s.hours[2] += f64::from(f.tended_h - p.tended_h).max(0.0)
                    * f64::from(f.stage == FieldStage::Sown && p.stage == FieldStage::Sown);
                if f.broken && !p.broken {
                    s.broken.get_or_insert(day);
                }
                if f.stage == FieldStage::Prepared && p.stage != FieldStage::Prepared {
                    s.prepared = Some(day);
                }
                if f.stage == FieldStage::Prepared && crop.can_sow(lived) {
                    s.prepared_idle += 1;
                }
                if f.stage == FieldStage::Sown && p.stage != FieldStage::Sown {
                    s.sown = Some(f.sown_day - day0);
                    s.ripe = Some(f.ripe_day(crop) - day0);
                    s.tend_need = crop.tend_h_per_ha * f.area_ha();
                }
                if f.stage == FieldStage::Reaped && p.stage == FieldStage::Sown {
                    s.reaped = Some(day);
                    s.tended = f64::from(p.tended_h);
                    let done = (s.tended / s.tend_need.max(1e-9)).clamp(0.0, 1.0);
                    s.tending = 1.0 - crop.untended_loss * (1.0 - done);
                    s.timeliness = crop.timeliness(p.sown_day);
                    let standing = (lived - p.ripe_day(crop)).max(0) as f64;
                    s.kept = (1.0 - crop.standing_loss_per_day * standing).clamp(0.0, 1.0);
                    s.water = (
                        f64::from(p.ground),
                        sim.land().water_factor(p),
                        f64::from(p.need_mm),
                        f64::from(p.got_mm),
                        p.submerged_days,
                    );
                }
                if f.stage == FieldStage::Reaped && f.sheaves_kg <= 0.0 && p.sheaves_kg > 0.0 {
                    s.carried = Some(day);
                }
                if p.stage == FieldStage::Reaped && f.stage != FieldStage::Reaped {
                    s.threshed = Some(day);
                }
            } else if f.stage == FieldStage::Sown {
                s.sown = Some(f.sown_day - day0);
                s.ripe = Some(f.ripe_day(crop) - day0);
            }
        }
        let (now_work, now_walk) = work_of(&sim);
        let f_h = farm.map_or(0.0, |i| {
            now_work.get(i).copied().unwrap_or(0.0) - last_work.get(i).copied().unwrap_or(0.0)
        }) / 60.0;
        out.farm_days
            .push((day, f_h, (now_walk - last_walk) / 60.0));
        if day == 58 {
            spring_from = Some(now_work.clone());
        }
        if day == 125
            && let Some(from) = &spring_from
        {
            out.spring_hours = civ_agents::Behavior::ALL
                .iter()
                .enumerate()
                .map(|(i, b)| {
                    (
                        format!("{b:?}"),
                        (now_work.get(i).copied().unwrap_or(0.0)
                            - from.get(i).copied().unwrap_or(0.0))
                            / 60.0,
                    )
                })
                .filter(|(_, h)| h.abs() > 0.5)
                .collect();
        }
        (last_work, last_walk) = (now_work, now_walk);
        let w = &sim.land().weather.today;
        out.wx
            .push((w.day - day0, f64::from(w.precip_mm), f64::from(w.mean_c)));
        if (55..=130).contains(&day) {
            out.spring.push((day, prepared_ha, sown_ha, fallow_ha));
        }
        before = sim
            .land()
            .fields
            .iter()
            .map(|f| (f.id.get(), f.clone()))
            .collect();
    }
    for f in &sim.land().fields {
        let taken: f64 = f
            .soil
            .record
            .iter()
            .filter(|r| r.year == year)
            .map(|r| f64::from(r.kg_per_ha) * f.area_ha())
            .sum();
        if let Some(s) = out.fields.get_mut(&f.id.get()) {
            s.taken = taken;
            s.limit = f
                .soil
                .record
                .iter()
                .rfind(|r| r.year == year)
                .map_or("-".to_owned(), |r| format!("{:?}", r.limit));
        }
    }
    for ((b, up), h) in &tally {
        println!("sample {b} {up} {h:.0}");
    }
    for ((b, hr), h) in &by_hour {
        println!("samplehour {b} {hr} {h:.0}");
    }
    out.living = sim.people().living();
    let t = &sim.people().time_use;
    out.farm_h = farm.and_then(|i| t.work.get(i)).copied().unwrap_or(0.0) / 60.0;
    Ok(out)
}

/// The two sides' fields side by side, where they differ.
fn compare(a: &Year, b: &Year) {
    let ids: std::collections::BTreeSet<u64> =
        a.fields.keys().chain(b.fields.keys()).copied().collect();
    let mut gap = 0.0;
    for id in ids {
        let (x, y) = (a.fields.get(&id), b.fields.get(&id));
        let tx = x.map_or(0.0, |s| s.taken);
        let ty = y.map_or(0.0, |s| s.taken);
        gap += ty - tx;
        if (tx - ty).abs() < 1.0 {
            continue;
        }
        let f = |s: Option<&Season>| {
            s.map_or("none".to_owned(), |s| {
                format!(
                    "hh={} area={:.3} prep={} sown={} reaped={} timely={:.3} tending={:.3} \
                     kept={:.3} taken={:.0}",
                    s.household,
                    s.area,
                    d(s.prepared),
                    d(s.sown),
                    d(s.reaped),
                    s.timeliness,
                    s.tending,
                    s.kept,
                    s.taken
                )
            })
        };
        println!(
            "diff id={id} delta={:.0} | detailed {} | household {}",
            ty - tx,
            f(x),
            f(y)
        );
    }
    println!("diff total={gap:.0}");
}
