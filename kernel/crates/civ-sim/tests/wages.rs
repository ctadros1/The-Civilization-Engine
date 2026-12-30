//! Wages agreed at the offer, the fixed-wage candidate (the owner's decisions on the designs of
//! 2026-12-16, item 1; `docs/briefs/deferred-mechanisms.md` part B; ADR-0006 §5 as amended;
//! research 08-10 §1.1, §2.4, §5.6): a hand who takes up work for hire is paid the offer they
//! weighed, in its good, for that session, whatever the field or the workshop offers by the time
//! the work is done. The harvest bid, ground worked since and a workshop's review reach the next
//! session's offer, never a bargain already struck; an employer short of the agreed pay has the
//! work stop where it can pay, owing nothing for field work and a claim at the agreed rate for a
//! workshop. A save keeps the agreement mid-session; a save from before schema 226 pays a session
//! under way as read at the work, as the build that saved it would.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use civ_agents::ledger::{Channel, WageKind};
use civ_agents::person::{Agreed, Flow, Step, Target};
use civ_agents::{Behavior, population};
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_land::{FieldStage, FieldTask};
use civ_sim::{NewWorld, Sim, persist};
use commons_persist::{DEFAULT_ZSTD_LEVEL, SaveDir, SaveKind};

/// A way to spoil a saved activity for the refusal scenes.
type Spoil<'a> = Box<dyn Fn(&mut civ_agents::person::Activity) + 'a>;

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

fn new_world(seed: u64) -> Sim {
    Sim::create_for_tests(
        &NewWorld {
            name: "Wages".to_owned(),
            seed,
            preset_id: PRESET.to_owned(),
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
    .expect("generates")
}

fn temp_saves(name: &str) -> (tempfile::TempDir, SaveDir) {
    let dir = tempfile::Builder::new()
        .prefix(name)
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("temp dir");
    let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("save dir");
    (dir, saves)
}

/// A world saved once and loaded by each scene that starts from it, with its households.
struct Fixture {
    _dir: tempfile::TempDir,
    path: PathBuf,
    employer: PermanentId,
    neighbours: Vec<PermanentId>,
    fields: Vec<PermanentId>,
}

impl Fixture {
    fn saved(mut sim: Sim, employer: PermanentId, neighbours: Vec<PermanentId>) -> Fixture {
        let fields = sim
            .land()
            .fields
            .iter()
            .filter(|f| f.household == employer)
            .map(|f| f.id)
            .collect();
        let (dir, saves) = temp_saves("wages-fixture-");
        let path = persist::save(&mut sim, &saves, SaveKind::Manual, "fixture")
            .expect("saves")
            .path;
        Fixture {
            _dir: dir,
            path,
            employer,
            neighbours,
            fields,
        }
    }

    fn load(&self) -> Sim {
        persist::load(&self.path, content()).expect("loads")
    }
}

/// The hired reapers' scene (as `people.rs` sets it): world 3 lived until a crop is ripe, its
/// household's crop standing ripe all but a day and a half of its grace, holding 400 kg of grain
/// to pay with, among neighbours whose harvest is in and whose food is gone.
fn harvest() -> &'static Fixture {
    static HARVEST: OnceLock<Fixture> = OnceLock::new();
    HARVEST.get_or_init(|| {
        let mut sim = new_world(3);
        let rules = sim.rules().clone();
        let crop = rules.catalog.crops[rules.people.farm.crop].clone();
        let ripe = |sim: &Sim| {
            let day = sim.now().day_index();
            sim.land()
                .fields
                .iter()
                .find(|f| f.task(&crop, day) == Some(FieldTask::Reap))
                .map(|f| f.household)
        };
        let mut employer = None;
        for _ in 0..300 {
            sim.advance_minutes(DAY).expect("advances");
            employer = ripe(&sim);
            if employer.is_some() {
                break;
            }
        }
        let employer = employer.expect("a crop ripens in the first season");
        let settlement = sim
            .people()
            .household(employer)
            .and_then(|x| x.settlement)
            .expect("settled");
        let day = sim.now().day_index();
        let grace = 0.25 / crop.standing_loss_per_day;
        let sown = day - i64::from(crop.grow_days) - (grace - 1.5).floor() as i64;
        let food = food_goods(&sim);
        let mut neighbours = Vec::new();
        for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
            if x.id == employer {
                x.stores[crop.good] = 400.0;
            } else if x.settlement == Some(settlement) {
                for &g in &food {
                    x.stores[g] = 0.0;
                }
                neighbours.push(x.id);
            }
        }
        for f in sim.land_mut_for_tests().fields.iter_mut() {
            if f.household == employer {
                if f.stage == FieldStage::Sown {
                    f.sown_day = sown;
                    f.work_h = 0.0;
                }
            } else if neighbours.contains(&f.household) {
                f.stage = FieldStage::Fallow;
                f.work_h = 0.0;
                f.sheaves_kg = 0.0;
            }
        }
        assert!(!neighbours.is_empty(), "the household has neighbours");
        sim.people_mut_for_tests().forget_views();
        Fixture::saved(sim, employer, neighbours)
    })
}

/// The hired sowing's scene (as `people.rs` sets it): world 3 in the last week of the window for
/// preparing ground, a household whose fields lie fallow and broken, holding 600 kg of grain and
/// the seed to sow them, among neighbours whose fields are sown and whose food is gone.
fn window() -> &'static Fixture {
    static WINDOW: OnceLock<Fixture> = OnceLock::new();
    WINDOW.get_or_init(|| {
        let mut sim = new_world(3);
        let rules = sim.rules().clone();
        let crop = rules.catalog.crops[rules.people.farm.crop].clone();
        let left = |day: i64| {
            i64::from(crop.sow_until_day) - day.rem_euclid(civ_core::time::DAYS_PER_YEAR) + 1
        };
        for _ in 0..400 {
            sim.advance_minutes(DAY).expect("advances");
            let day = sim.now().day_index();
            if crop.can_prepare(day) && (3..=8).contains(&left(day)) {
                break;
            }
        }
        let day = sim.now().day_index();
        assert!(crop.can_prepare(day), "the window is open");
        let employer = sim
            .land()
            .fields
            .iter()
            .filter(|f| usize::from(f.crop) == rules.people.farm.crop)
            .map(|f| f.household)
            .min()
            .expect("a household with a field");
        let settlement = sim
            .people()
            .household(employer)
            .and_then(|x| x.settlement)
            .expect("settled");
        let food = food_goods(&sim);
        let mut neighbours = Vec::new();
        for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
            if x.id == employer {
                x.stores[crop.good] = 600.0;
            } else if x.settlement == Some(settlement) {
                for &g in &food {
                    x.stores[g] = 0.0;
                }
                neighbours.push(x.id);
            }
        }
        let mut area = 0.0;
        for f in sim.land_mut_for_tests().fields.iter_mut() {
            if f.household == employer {
                f.stage = FieldStage::Fallow;
                f.broken = true;
                f.work_h = 0.0;
                f.sheaves_kg = 0.0;
                area += f.area_ha();
            } else if neighbours.contains(&f.household) {
                f.stage = FieldStage::Sown;
                f.sown_day = day;
                f.work_h = 0.0;
                f.sheaves_kg = 0.0;
            }
        }
        for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
            if x.id == employer {
                x.stores[crop.seed_good] = x.stores[crop.seed_good].max(area * crop.seed_kg_per_ha);
            }
        }
        assert!(!neighbours.is_empty(), "the household has neighbours");
        sim.people_mut_for_tests().forget_views();
        Fixture::saved(sim, employer, neighbours)
    })
}

fn food_goods(sim: &Sim) -> Vec<usize> {
    sim.rules()
        .catalog
        .goods
        .iter()
        .enumerate()
        .filter(|(_, g)| g.kcal_per_kg > 0.0)
        .map(|(i, _)| i)
        .collect()
}

fn grain(sim: &Sim) -> usize {
    let rules = sim.rules();
    rules.catalog.crops[rules.people.farm.crop].good
}

fn hire(sim: &Sim) -> usize {
    sim.rules()
        .catalog
        .index_of("core:activity/hired_work")
        .expect("working for hire is an activity")
}

fn wages(sim: &Sim, good: usize) -> f64 {
    sim.people().transfers.get(Channel::Wage, good)
}

fn flow(sim: &Sim, household: PermanentId, f: Flow, good: usize) -> f64 {
    sim.people()
        .household(household)
        .expect("the household")
        .flows
        .get(f, good)
}

fn work_h(sim: &Sim, field: PermanentId) -> f64 {
    sim.land()
        .fields
        .iter()
        .find(|f| f.id == field)
        .map(|f| f64::from(f.work_h))
        .expect("the field")
}

/// The pay for an hour field work for hire on `employer`'s fields is offered at now, and the
/// work: what someone weighing it would weigh.
fn offer(sim: &mut Sim, employer: PermanentId) -> Option<(FieldTask, PermanentId, f64)> {
    sim.people_mut_for_tests().forget_views();
    sim.with_ctx_for_tests(|pop, ctx| pop.field_hire(ctx, employer))
        .map(|o| (o.task, o.field, o.kg_per_hour))
}

/// A grown neighbour, of `neighbours`, not out for hire on a field.
fn grown(sim: &Sim, neighbours: &[PermanentId]) -> PermanentId {
    let now = sim.now();
    sim.people()
        .people
        .iter()
        .filter(|(_, p)| neighbours.contains(&p.household))
        .filter(|(_, p)| (20.0..=50.0).contains(&p.age_years(now)))
        .filter(|(_, p)| !matches!(p.act.target, Target::Field(_) | Target::Firm(_)))
        .map(|(_, p)| p.id)
        .min()
        .expect("a grown neighbour")
}

/// Person `who` taken up work for hire at `target` on `agreed`, its work step under way: as a
/// decision would leave them, set by hand (the derived lists are let go so they see it).
fn put_on(sim: &mut Sim, who: PermanentId, target: Target, agreed: Option<Agreed>) {
    let (now, def) = (sim.now(), hire(sim) as u16);
    let pop = sim.people_mut_for_tests();
    for (_, p) in pop.people.iter_mut() {
        if p.id == who {
            p.act.def = def;
            p.act.target = target;
            p.act.steps = vec![Step::Work { minutes: 240 }];
            p.act.step = 0;
            p.act.started = now;
            p.act.step_started = now;
            p.act.agreed = agreed;
        }
    }
    pop.forget_derived();
}

/// The pay for an hour field work for hire on `field` is read at now, by the work it needs.
fn rate_of(sim: &mut Sim, field: PermanentId) -> f64 {
    sim.with_ctx_for_tests(|pop, ctx| pop.hire_rate_for_tests(ctx, field))
}

/// Hours a field's work moved, read from its `f32` record, against `hours` paid for.
fn worked_as_paid(worked: f64, hours: f64) {
    assert!(
        (worked - hours).abs() <= 1e-5 * hours.max(1.0),
        "worked {worked} h, paid for {hours} h"
    );
}

/// Ends `who`'s work step of `minutes` as their activity's step ends.
fn session(sim: &mut Sim, who: PermanentId, minutes: u32) {
    sim.with_ctx_for_tests(|pop, ctx| pop.hired_session_for_tests(ctx, who, minutes));
}

/// The hand of `neighbours` first to take up work for hire on one of `fields`, lived a minute at
/// a time (at most `days` days): who, the field, their agreement, and the offer's pay for an hour
/// read just before and just after the minute they chose in.
fn first_taken(
    sim: &mut Sim,
    employer: PermanentId,
    neighbours: &[PermanentId],
    fields: &[PermanentId],
    days: i64,
) -> (PermanentId, PermanentId, Agreed, [Option<f64>; 2]) {
    let hire = hire(sim);
    for _ in 0..days * DAY {
        let before = offer(sim, employer).map(|o| o.2);
        sim.advance_minutes(1).expect("advances");
        let taken = sim.people().people.iter().find_map(|(_, p)| {
            let Target::Field(f) = p.act.target else {
                return None;
            };
            (neighbours.contains(&p.household)
                && usize::from(p.act.def) == hire
                && fields.contains(&f))
            .then_some((p.id, f, p.act.agreed))
        });
        if let Some((who, field, agreed)) = taken {
            let after = offer(sim, employer).map(|o| o.2);
            let agreed = agreed.expect("work for hire is taken up on an agreement");
            return (who, field, agreed, [before, after]);
        }
    }
    panic!("nobody took up work for hire in {days} days");
}

/// `sim` saved and loaded: a copy of it.
fn copy(sim: &mut Sim) -> Sim {
    let (_dir, saves) = temp_saves("wages-copy-");
    let path = persist::save(sim, &saves, SaveKind::Manual, "copy")
        .expect("saves")
        .path;
    persist::load(&path, content()).expect("loads")
}

/// `sim`'s sections published as a save of schema `version`, in a directory kept with it.
fn published(sim: &mut Sim, version: u32) -> (tempfile::TempDir, PathBuf) {
    let (dir, saves) = temp_saves("wages-published-");
    let saved = persist::save(sim, &saves, SaveKind::Manual, "x").expect("saves");
    let mut info =
        commons_persist::SnapshotReader::open_file(&saved.path, commons_persist::Limits::default())
            .expect("opens")
            .info()
            .clone();
    info.schema_version = version;
    let (out, _) = temp_saves("wages-version-");
    let path = commons_persist::publish_file(
        out.path(),
        "g0000000009-manual.tcesave",
        &info,
        &persist::encode_sections(sim),
        DEFAULT_ZSTD_LEVEL,
    )
    .expect("publishes")
    .path;
    drop(dir);
    (out, path)
}

fn same(a: &Sim, b: &Sim) {
    let (a, b) = (persist::encode_sections(a), persist::encode_sections(b));
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(&b) {
        assert!(x.bytes == y.bytes, "section `{}` differs", x.tag);
    }
}

/// Every field of `employer` ripe one day longer: the harvest bid a day on (§8 21, twelfth).
fn a_day_on(sim: &mut Sim, employer: PermanentId) {
    for f in sim.land_mut_for_tests().fields.iter_mut() {
        if f.household == employer && f.stage == FieldStage::Sown {
            f.sown_day -= 1;
        }
    }
    sim.people_mut_for_tests().forget_views();
}

/// B5.2, B5.7, B5.8: a neighbour weighing the harvest's offer takes it up on the offer as weighed,
/// in the crop's grain, and the session's hours and pay are promised for the report. A save made
/// with the session under way keeps the agreement: it loads equal in every section, saves again
/// exactly, and lives on alike as the world lived straight through, the harvest bid a day on in
/// both, so nothing is paid twice or lost.
#[test]
fn a_hand_takes_up_reaping_on_the_offer_weighed_and_a_save_keeps_it_mid_session() {
    let fx = harvest();
    let mut sim = fx.load();
    let g = grain(&sim);
    let (who, field, agreed, [before, after]) =
        first_taken(&mut sim, fx.employer, &fx.neighbours, &fx.fields, 3);
    assert!(fx.fields.contains(&field));
    assert_eq!(usize::from(agreed.good), g, "paid in the crop's grain");
    assert!(
        [before, after]
            .iter()
            .flatten()
            .any(|&r| (r - agreed.per_hour).abs() <= 1e-9 * r),
        "agreed at {} an hour, the offer {before:?} then {after:?}",
        agreed.per_hour
    );
    let m = sim.people().margins.agreed[WageKind::Reap as usize];
    assert!(m.taken >= 1 && m.promised_h > 0.0, "{m:?}");
    assert!(
        (m.promised - agreed.per_hour * m.promised_h).abs() <= 1e-9 * m.promised || m.taken > 1,
        "promised at the agreed rate: {m:?}"
    );
    // Saved with the session under way.
    let (_dir, saves) = temp_saves("wages-mid-");
    let saved = persist::save(&mut sim, &saves, SaveKind::Manual, "mid").expect("saves");
    let mut loaded = persist::load(&saved.path, content()).expect("loads");
    let kept = loaded.people().person(who).expect("the hand").act.agreed;
    assert_eq!(kept, Some(agreed), "the agreement is kept, to the bit");
    same(&sim, &loaded);
    let again = persist::save(&mut loaded, &saves, SaveKind::Manual, "again").expect("saves");
    let mut twice = persist::load(&again.path, content()).expect("loads");
    same(&loaded, &twice);
    // The bid a day on in all three, then lived on: they go on alike.
    for s in [&mut sim, &mut loaded, &mut twice] {
        a_day_on(s, fx.employer);
        s.advance_minutes(6 * 60).expect("lives");
    }
    same(&sim, &loaded);
    same(&sim, &twice);
    assert!(wages(&sim, g) > 0.0);
}

/// B5.2, the conservation test: a hand took up reaping on a crop ripe so many days; the work
/// step ends with the crop ripe a day longer, the bid up a day. They are paid the agreed rate for
/// the hours reaped, not the day's: what the employer gave is what the hand's household received
/// and what the ledger's wage channel moved, and every good's total balances. The next session's
/// offer is the day's rate.
#[test]
fn reaping_is_paid_as_agreed_though_the_bid_rose_since() {
    let fx = harvest();
    let mut sim = fx.load();
    let g = grain(&sim);
    let (who, field, agreed, _) = first_taken(&mut sim, fx.employer, &fx.neighbours, &fx.fields, 3);
    let worker = sim.people().person(who).expect("the hand").household;
    a_day_on(&mut sim, fx.employer);
    let (task, at, day_rate) = offer(&mut sim, fx.employer).expect("still offered");
    assert_eq!(
        (task, at),
        (FieldTask::Reap, field),
        "the field the hand took up"
    );
    assert!(
        day_rate > agreed.per_hour * 1.01,
        "the bid rose: {day_rate} against {}",
        agreed.per_hour
    );
    let read = |sim: &Sim| {
        (
            work_h(sim, field),
            wages(sim, g),
            flow(sim, fx.employer, Flow::Given, g),
            flow(sim, worker, Flow::Received, g),
            sim.people().margins.agreed[WageKind::Reap as usize],
            sim.people().goods_held(),
            sim.people().flows(),
        )
    };
    let (w0, p0, given0, got0, m0, held0, flows0) = read(&sim);
    session(&mut sim, who, 120);
    let (w1, p1, given1, got1, m1, held1, flows1) = read(&sim);
    let (hours, paid) = (m1.paid_h - m0.paid_h, p1 - p0);
    assert!(hours > 0.1, "{hours} hours reaped");
    worked_as_paid(w1 - w0, hours);
    assert!(
        (paid - agreed.per_hour * hours).abs() <= 1e-9 * paid,
        "paid {paid} for {hours} h at the agreed {}",
        agreed.per_hour
    );
    assert!(
        paid < day_rate * hours * 0.995,
        "not the day's rate: {paid} against {}",
        day_rate * hours
    );
    // Goods paid are goods received, through the wage channel, and nothing else moved unbooked.
    assert!(((given1 - given0) - paid).abs() <= 1e-9 * paid, "given");
    assert!(((got1 - got0) - paid).abs() <= 1e-9 * paid, "received");
    let gaps = population::unaccounted(held0.len(), (&held0, &flows0), (&held1, &flows1));
    assert!(gaps.is_empty(), "unaccounted for: {gaps:?}");
    // The report: one session paid, at the agreed rate, beside what the day's rate would pay.
    assert_eq!(m1.paid_sessions, m0.paid_sessions + 1);
    assert_eq!(m1.drifted, m0.drifted + 1);
    assert!(((m1.paid - m0.paid) - paid).abs() <= 1e-9 * paid);
    assert!(((m1.read_at_work - m0.read_at_work) - day_rate * hours).abs() <= 1e-6 * paid);
    assert_eq!(m1.short, m0.short, "the employer could pay");
    // The next session is offered at the field's rate now, the bid a day on.
    let next = offer(&mut sim, fx.employer).expect("still offered");
    assert_eq!(next.1, at);
    assert!(next.2 > agreed.per_hour * 1.01);
}

/// B5.4: an employer whose grain falls below the agreed pay for the session has the hand work
/// only the hours it can pay for at the agreed rate, and stop; nothing is owed, and the report
/// shows the pay short.
#[test]
fn an_employer_short_of_the_agreed_pay_has_the_field_work_stop_where_it_can_pay() {
    let fx = harvest();
    let mut sim = fx.load();
    let g = grain(&sim);
    let (who, field, agreed, _) = first_taken(&mut sim, fx.employer, &fx.neighbours, &fx.fields, 3);
    a_day_on(&mut sim, fx.employer);
    // A quarter of an hour's pay left.
    let left = agreed.per_hour * 0.25;
    for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
        if x.id == fx.employer {
            x.stores[g] = left;
        }
    }
    let claims = sim.people().order.credit.claims.len();
    let (w0, p0, m0) = (
        work_h(&sim, field),
        wages(&sim, g),
        sim.people().margins.agreed[WageKind::Reap as usize],
    );
    session(&mut sim, who, 240);
    let m1 = sim.people().margins.agreed[WageKind::Reap as usize];
    let (hours, paid) = (m1.paid_h - m0.paid_h, wages(&sim, g) - p0);
    worked_as_paid(work_h(&sim, field) - w0, hours);
    assert!(paid > 0.0 && paid <= left + 1e-9, "paid {paid} of {left}");
    assert!(
        (paid - agreed.per_hour * hours).abs() <= 1e-9 * paid,
        "{paid} for {hours} h at the agreed {}",
        agreed.per_hour
    );
    assert!(
        hours <= 0.25 + 1e-9,
        "stopped where it could pay: {hours} h"
    );
    assert_eq!(
        sim.people().order.credit.claims.len(),
        claims,
        "nothing owed"
    );
    assert!(
        m1.short - m0.short > 0.0,
        "the pay short is counted: {m1:?}"
    );
    assert!(m1.promised > m1.paid, "promised above paid: {m1:?}");
}

/// B5.1: a hand takes up preparing ground at the rate offered; before the work step ends the
/// household's own people prepare part of the field, so the field's rate read then is higher.
/// The hand is paid the accepted rate for the hours the field took; the next offer is the field's
/// rate as it stands.
#[test]
fn sowing_is_paid_as_agreed_though_ground_was_prepared_since() {
    let fx = window();
    let mut sim = fx.load();
    let g = grain(&sim);
    let (task, field, rate) = offer(&mut sim, fx.employer).expect("it offers preparing and sowing");
    assert_eq!(task, FieldTask::Sow);
    let who = grown(&sim, &fx.neighbours);
    let agreed = Agreed {
        good: g as u16,
        per_hour: rate,
    };
    put_on(&mut sim, who, Target::Field(field), Some(agreed));
    // Its own people prepare a third of the field meanwhile.
    let crop = sim.rules().catalog.crops[sim.rules().people.farm.crop].clone();
    for f in sim.land_mut_for_tests().fields.iter_mut() {
        if f.id == field {
            f.work_h = (f.stage_work_h(&crop) / 3.0) as f32;
        }
    }
    let now_rate = rate_of(&mut sim, field);
    assert!(now_rate > rate * 1.01, "{now_rate} against {rate}");
    let stage = |sim: &Sim| {
        sim.land()
            .fields
            .iter()
            .find(|f| f.id == field)
            .map(|f| f.stage)
            .expect("the field")
    };
    let (s0, w0, p0) = (stage(&sim), work_h(&sim, field), wages(&sim, g));
    session(&mut sim, who, 60);
    assert_eq!(stage(&sim), s0, "an hour does not finish the stage");
    let m = sim.people().margins.agreed[WageKind::Sow as usize];
    let (done, paid) = (m.paid_h, wages(&sim, g) - p0);
    assert!(done > 0.1, "{done} h");
    worked_as_paid(work_h(&sim, field) - w0, done);
    assert!(
        (paid - rate * done).abs() <= 1e-9 * paid,
        "paid {paid} for {done} h at the accepted {rate}, not {now_rate}"
    );
    assert_eq!((m.paid_sessions, m.drifted), (1, 1));
    assert!((m.read_at_work - now_rate * done).abs() <= 1e-9 * m.read_at_work);
    // A session with no agreement (one under way in an older save) is paid as read at the work.
    let other = grown(&sim, &fx.neighbours);
    put_on(&mut sim, other, Target::Field(field), None);
    let read = rate_of(&mut sim, field);
    assert!(read > rate * 1.01);
    let (w1, p1) = (work_h(&sim, field), wages(&sim, g));
    session(&mut sim, other, 60);
    let (done, paid) = (work_h(&sim, field) - w1, wages(&sim, g) - p1);
    assert!(done > 0.1);
    assert!(
        (paid - read * done).abs() <= 1e-5 * paid,
        "{paid} for {done} h at {read}"
    );
    assert_eq!(
        sim.people().margins.agreed[WageKind::Sow as usize].paid_sessions,
        1,
        "a session with no agreement is not counted as agreed"
    );
}

/// B5.6: carrying and threshing rates do not drift, so a session on an agreement is paid exactly
/// as one read at the work: the same pay, the same work, to the bit.
#[test]
fn carrying_and_threshing_on_an_agreement_are_paid_exactly_as_before() {
    let fx = window();
    for (task, sheaves, home) in [
        (FieldTask::Carry, 20_000.0_f32, 0.0_f32),
        (FieldTask::Thresh, 0.0, 20_000.0),
    ] {
        let set = |sim: &mut Sim| {
            let now = sim.now();
            for f in sim.land_mut_for_tests().fields.iter_mut() {
                if f.household == fx.employer {
                    f.stage = FieldStage::Reaped;
                    f.stage_since = now;
                    f.work_h = 0.0;
                    (f.sheaves_kg, f.home_kg) = (sheaves, home);
                }
            }
            sim.people_mut_for_tests().forget_views();
        };
        let run = |agreed: bool| {
            let mut sim = fx.load();
            // A minute lived, so the walks from home a carrying wage reads are known.
            sim.advance_minutes(1).expect("advances");
            set(&mut sim);
            let field = *fx.fields.iter().min().expect("a field");
            let day = sim.now().day_index();
            let crop = sim.rules().catalog.crops[sim.rules().people.farm.crop].clone();
            let t = sim
                .land()
                .fields
                .iter()
                .find(|f| f.id == field)
                .and_then(|f| f.task(&crop, day));
            assert_eq!(t, Some(task));
            // The rate an offer of it says.
            let rate = rate_of(&mut sim, field);
            assert!(rate > 0.0);
            let g = grain(&sim);
            let who = grown(&sim, &fx.neighbours);
            let terms = agreed.then_some(Agreed {
                good: g as u16,
                per_hour: rate,
            });
            put_on(&mut sim, who, Target::Field(field), terms);
            let p0 = wages(&sim, g);
            session(&mut sim, who, 180);
            let f = sim
                .land()
                .fields
                .iter()
                .find(|f| f.id == field)
                .cloned()
                .expect("the field");
            let m = sim.people().margins.agreed;
            (wages(&sim, g) - p0, f.sheaves_kg, f.home_kg, m)
        };
        let (paid, sheaves_left, home_left, _) = run(false);
        let (paid_agreed, sheaves_agreed, home_agreed, m) = run(true);
        assert!(paid > 0.0, "{task:?}: paid");
        assert_eq!(
            (paid.to_bits(), sheaves_left, home_left),
            (paid_agreed.to_bits(), sheaves_agreed, home_agreed),
            "{task:?}: paid and done exactly as before"
        );
        let kind = WageKind::of_task(task).expect("hired") as usize;
        assert_eq!((m[kind].paid_sessions, m[kind].drifted), (1, 0), "{task:?}");
    }
}

/// B5.3 and B5.5: a hand takes up work at a workshop at its posted wage; its review then raises
/// the wage and changes the good it pays in before the work step ends. The session is paid the
/// accepted rate in the accepted good; the next is weighed at the new. With its owners short of
/// the agreed pay, the workshop pays what they put in and owes the rest as a claim, at the agreed
/// rate in the agreed good.
#[test]
fn a_workshop_pays_as_agreed_though_its_review_changed_the_wage_and_its_good() {
    let mut sim = new_world(3);
    sim.advance_minutes(DAY).expect("advances");
    let rules = sim.rules().clone();
    let good = |id: &str| {
        rules
            .catalog
            .goods
            .iter()
            .position(|d| d.id == id)
            .expect(id)
    };
    let (sickle, g, provisions) = (
        good("core:good/sickle"),
        good("core:good/grain"),
        good("core:good/provisions"),
    );
    let mut households: Vec<PermanentId> =
        sim.people().households.iter().map(|(_, x)| x.id).collect();
    households.sort_unstable();
    let (owner, worker_household) = (households[0], households[1]);
    let founder = sim.people().household(owner).expect("owner").members[0];
    let firm = sim
        .with_ctx_for_tests(|pop, ctx| pop.found_firm_for_tests(ctx, owner, founder, sickle))
        .expect("a workshop");
    let make = rules
        .catalog
        .activities
        .iter()
        .position(|a| {
            a.behavior == Behavior::Make
                && a.recipe
                    .and_then(|r| rules.catalog.recipes.get(r))
                    .is_some_and(|r| r.outputs.iter().any(|&(o, _)| o == sickle))
        })
        .expect("making sickles");
    let day = sim.now().day_index();
    let post = |sim: &mut Sim, pay: usize, per_hour: f32| {
        for f in sim.people_mut_for_tests().firms.iter_mut() {
            if f.id == firm {
                f.wage = Some(civ_agents::firm::WageOffer {
                    activity: make as u16,
                    pay: pay as u16,
                    per_hour,
                    hour_h: 1.0,
                    hours: 20.0,
                    taken: 0.0,
                    reviewed: day,
                    bell_min: 0,
                    shift_min: 0,
                });
            }
        }
    };
    let owner_holds = |sim: &mut Sim, kg: f64| {
        for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
            if x.id == owner {
                x.stores[g] = kg;
                x.stores[provisions] = 50.0;
            }
        }
    };
    let who = sim
        .people()
        .household(worker_household)
        .expect("worker")
        .members[0];
    let claims_of = |sim: &Sim| -> Vec<(u16, f32)> {
        sim.people()
            .order
            .credit
            .claims
            .iter()
            .filter(|c| c.debtor == firm && c.creditor == worker_household)
            .map(|c| (c.good, c.owed))
            .collect()
    };
    // Posted at 2 kg of grain an hour, and taken up so.
    post(&mut sim, g, 2.0);
    owner_holds(&mut sim, 100.0);
    let posted = sim
        .people()
        .firm(firm)
        .and_then(|f| f.wage)
        .expect("posted");
    let agreed = Agreed {
        good: posted.pay,
        per_hour: f64::from(posted.per_hour),
    };
    put_on(&mut sim, who, Target::Firm(firm), Some(agreed));
    // The review sets 3 a provision an hour before the step ends.
    post(&mut sim, provisions, 3.0);
    let read = |sim: &Sim| (wages(sim, g), wages(sim, provisions));
    let (g0, v0) = read(&sim);
    session(&mut sim, who, 60);
    let (g1, v1) = read(&sim);
    assert!(
        (g1 - g0 - 2.0).abs() < 1e-9,
        "paid 2 kg of grain: {}",
        g1 - g0
    );
    assert_eq!(v1, v0, "nothing in the good the review set");
    let entry = sim
        .people()
        .firm(firm)
        .and_then(|f| {
            f.books
                .entries
                .iter()
                .rev()
                .find(|e| e.kind == civ_agents::firm::BookKind::Wages)
                .copied()
        })
        .expect("its books show the wage");
    assert_eq!((usize::from(entry.good), entry.amount), (g, 2.0));
    let m = sim.people().margins.agreed[WageKind::Workshop as usize];
    assert_eq!((m.paid_sessions, m.drifted), (1, 1));
    assert!((m.paid - 2.0).abs() < 1e-9 && (m.read_at_work - 3.0).abs() < 1e-9);
    assert!(claims_of(&sim).is_empty(), "nothing owed");
    // The next session is weighed at the new terms.
    let next = sim
        .people()
        .firm(firm)
        .and_then(|f| f.wage)
        .expect("posted");
    assert_eq!((usize::from(next.pay), next.per_hour), (provisions, 3.0));
    // Its owners short of the agreed pay: they put in what they hold, and the rest is owed at the
    // agreed rate, in grain.
    owner_holds(&mut sim, 0.5);
    for f in sim.people_mut_for_tests().firms.iter_mut() {
        if f.id == firm {
            f.stores[g] = 0.0;
        }
    }
    put_on(&mut sim, who, Target::Firm(firm), Some(agreed));
    let (g0, v0) = read(&sim);
    session(&mut sim, who, 60);
    let (g1, v1) = read(&sim);
    let paid = g1 - g0;
    assert!(
        paid > 0.4 && paid <= 0.5 + 1e-9,
        "paid what they held: {paid}"
    );
    assert_eq!(v1, v0);
    let owed = claims_of(&sim);
    assert_eq!(owed.len(), 1, "{owed:?}");
    assert_eq!(usize::from(owed[0].0), g, "owed in the agreed good");
    assert!(
        (f64::from(owed[0].1) - (2.0 - paid)).abs() < 1e-4,
        "owed the rest at the agreed rate: {owed:?}"
    );
    let m = sim.people().margins.agreed[WageKind::Workshop as usize];
    assert!((m.short - (2.0 - paid)).abs() < 1e-6, "{m:?}");
}

/// B5.7: a save from before schema 226 (221, 222 or 225) with a hire session under way loads with
/// no agreement, so that session is paid as read at the work, as the build that saved it would;
/// sessions taken up after are agreed. A save from before 226 that holds an agreement is refused,
/// as is a save of a schema number this build does not have (223, 224, 233 and 238 to 240, claimed
/// elsewhere); so is a schema-226 save whose agreement is malformed: a pay negative or not finite,
/// a good past the dictionary, or one on work not for hire.
#[test]
fn an_older_save_pays_a_session_under_way_as_read_and_bad_agreements_are_refused() {
    let fx = harvest();
    let mut sim = fx.load();
    let g = grain(&sim);
    let (who, field, agreed, _) = first_taken(&mut sim, fx.employer, &fx.neighbours, &fx.fields, 3);
    // Schemas 221, 222 and 225 held no agreement: one there is refused, and claimed numbers are
    // refused.
    for v in [
        persist::SCHEMA_V221,
        persist::SCHEMA_V222,
        persist::SCHEMA_V225,
    ] {
        let (_d, path) = published(&mut sim, v);
        assert!(
            persist::load(&path, content()).is_err(),
            "an agreement in {v}"
        );
    }
    for v in persist::SCHEMA_CLAIMED_ELSEWHERE {
        let (_d, path) = published(&mut sim, v);
        let Err(err) = persist::load(&path, content()) else {
            panic!("{v}: loaded")
        };
        assert!(format!("{err}").contains(&v.to_string()), "{v}: {err}");
    }
    // As a save from before 226 holds it: no agreement anywhere. Each of 222 and 225 loads so.
    let mut old = copy(&mut sim);
    for (_, p) in old.people_mut_for_tests().people.iter_mut() {
        p.act.agreed = None;
    }
    for v in [persist::SCHEMA_V222, persist::SCHEMA_V225] {
        let (_d, path) = published(&mut old, v);
        let loaded = persist::load(&path, content())
            .unwrap_or_else(|e| panic!("a schema-{v} save loads: {e:?}"));
        assert!(
            loaded
                .people()
                .people
                .iter()
                .all(|(_, p)| p.act.agreed.is_none()),
            "{v}"
        );
    }
    let (_d, path) = published(&mut old, persist::SCHEMA_V221);
    let mut loaded = persist::load(&path, content()).expect("a schema-221 save loads");
    assert!(
        loaded
            .people()
            .people
            .iter()
            .all(|(_, p)| p.act.agreed.is_none())
    );
    a_day_on(&mut loaded, fx.employer);
    let (_, _, day_rate) = offer(&mut loaded, fx.employer).expect("still offered");
    // The hours paid are read as the reaping paid them (in full precision), the field's hours,
    // kept as a float, checked against them, as the agreed sessions' scene does.
    let reaped_h = |sim: &Sim| sim.people().margins.reaped_h;
    let (w0, h0, p0) = (work_h(&loaded, field), reaped_h(&loaded), wages(&loaded, g));
    session(&mut loaded, who, 120);
    let (hours, paid) = (reaped_h(&loaded) - h0, wages(&loaded, g) - p0);
    assert!(hours > 0.1);
    worked_as_paid(work_h(&loaded, field) - w0, hours);
    assert!(
        (paid - day_rate * hours).abs() <= 1e-9 * paid,
        "the session under way is paid as read at the work: {paid} for {hours} h at {day_rate}"
    );
    assert!(day_rate > agreed.per_hour * 1.01);
    // The next sessions taken up are agreed.
    let mut agreed_since = false;
    for _ in 0..2 * 24 {
        loaded.advance_minutes(60).expect("lives");
        if loaded.people().margins.agreed.iter().any(|m| m.taken > 0) {
            agreed_since = true;
            break;
        }
    }
    assert!(agreed_since, "work for hire taken up since is agreed");
    // Malformed agreements in a schema-226 save are refused, never repaired.
    let other = sim
        .rules()
        .catalog
        .activities
        .iter()
        .position(|a| a.behavior != Behavior::Hire)
        .expect("other work") as u16;
    let bad: [(&str, Spoil<'_>); 5] = [
        (
            "negative",
            Box::new(|a| {
                a.agreed = Some(Agreed {
                    per_hour: -1.0,
                    ..agreed
                })
            }),
        ),
        (
            "not a number",
            Box::new(|a| {
                a.agreed = Some(Agreed {
                    per_hour: f64::NAN,
                    ..agreed
                })
            }),
        ),
        (
            "infinite",
            Box::new(|a| {
                a.agreed = Some(Agreed {
                    per_hour: f64::INFINITY,
                    ..agreed
                })
            }),
        ),
        (
            "a good past the dictionary",
            Box::new(|a| {
                a.agreed = Some(Agreed {
                    good: 60_000,
                    ..agreed
                })
            }),
        ),
        ("not work for hire", Box::new(move |a| a.def = other)),
    ];
    for (what, spoil) in bad {
        let mut s = copy(&mut sim);
        for (_, p) in s.people_mut_for_tests().people.iter_mut() {
            if p.id == who {
                spoil(&mut p.act);
            }
        }
        let (_d, saves) = temp_saves("wages-bad-");
        let path = persist::save(&mut s, &saves, SaveKind::Manual, "bad")
            .expect("saves")
            .path;
        assert!(
            persist::load(&path, content()).is_err(),
            "{what} is refused"
        );
    }
}

/// B5.8, B5.9: over two days of the harvest lived, Detailed and then household-resolved, every
/// wage paid in grain is a session's agreed rate times the hours it was paid for (the report's
/// pay summed over sessions equals what the ledger's wage channel moved), and every good's total
/// balances.
#[test]
fn wages_paid_over_a_lived_harvest_are_the_agreed_rates_times_the_hours_detailed_or_resolved() {
    let fx = harvest();
    for resolved in [false, true] {
        let mut sim = fx.load();
        if resolved {
            let s = sim
                .people()
                .household(fx.employer)
                .and_then(|x| x.settlement)
                .expect("settled");
            sim.set_household_resolved([s]);
            sim.advance_to_midnight().expect("advances");
            assert!(sim.household_resolved().contains(&s));
            // The day lived before the switch took effect reaped what it could: the premise is
            // set again, the crop standing ripe all but a day and a half of its grace.
            let crop = sim.rules().catalog.crops[sim.rules().people.farm.crop].clone();
            let day = sim.now().day_index();
            let grace = 0.25 / crop.standing_loss_per_day;
            let sown = day - i64::from(crop.grow_days) - (grace - 1.5).floor() as i64;
            let food = food_goods(&sim);
            for f in sim.land_mut_for_tests().fields.iter_mut() {
                if fx.fields.contains(&f.id) {
                    f.stage = FieldStage::Sown;
                    f.sown_day = sown;
                    f.work_h = 0.0;
                    (f.sheaves_kg, f.home_kg) = (0.0, 0.0);
                }
            }
            for (_, x) in sim.people_mut_for_tests().households.iter_mut() {
                if x.id == fx.employer {
                    x.stores[crop.good] = 400.0;
                } else if fx.neighbours.contains(&x.id) {
                    for &g in &food {
                        x.stores[g] = 0.0;
                    }
                }
            }
            sim.people_mut_for_tests().forget_views();
            sim.people_mut_for_tests().forget_derived();
        }
        let paid = |sim: &Sim| -> f64 { sim.people().margins.agreed.iter().map(|m| m.paid).sum() };
        let goods = sim.rules().catalog.goods.len();
        let wages = |sim: &Sim| -> f64 { (0..goods).map(|g| wages(sim, g)).sum() };
        let sessions = |sim: &Sim| -> u32 {
            sim.people()
                .margins
                .agreed
                .iter()
                .map(|m| m.paid_sessions)
                .sum()
        };
        let (p0, c0, s0) = (wages(&sim), paid(&sim), sessions(&sim));
        let (held0, flows0) = (sim.people().goods_held(), sim.people().flows());
        sim.advance_minutes(2 * DAY).expect("lives");
        let (p1, c1, s1) = (wages(&sim), paid(&sim), sessions(&sim));
        let (held1, flows1) = (sim.people().goods_held(), sim.people().flows());
        assert!(
            s1 > s0,
            "resolved {resolved}: sessions were paid: {:?}",
            sim.people().margins
        );
        assert!(
            ((p1 - p0) - (c1 - c0)).abs() <= 1e-6 * (p1 - p0).max(1.0),
            "resolved {resolved}: the wage channel moved {} and the agreed sessions paid {}",
            p1 - p0,
            c1 - c0
        );
        let gaps = population::unaccounted(held0.len(), (&held0, &flows0), (&held1, &flows1));
        assert!(
            gaps.is_empty(),
            "resolved {resolved}: unaccounted for: {gaps:?}"
        );
    }
}
