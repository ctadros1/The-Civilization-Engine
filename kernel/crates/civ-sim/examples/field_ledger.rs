//! Diagnostic (scratch, never merged): a field ledger. Founding bands of 125 sow too little and
//! starve where bands of 50 do not. This lives one founding band from 1 March of year 1 to the
//! close of the sowing window of year 2 and prints, month by month, what its hours at the fields
//! bought and what kept each household, each day, from marking out new ground. It only reads: all
//! it asks of the world it asks through `&Sim`.
//!
//! `field_ledger -- [seed] [band] [household|minute] [size]`
//!
//! The world is the one `civ-host arc --groups 1 --band <band> --size <size> --seed <seed>
//! --identity 07...07` makes, lived as `arc` lives it (`--detailed` for `minute`).
//!
//! By household a day is lived at the midnight it begins, so its gates are asked just after, of the
//! ground and seed as the day before left them (with the midnight's own work on the fields done)
//! and of the weather that midnight brought. By the minute they are asked at the midnight before
//! the day is lived.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::thread;

use civ_agents::farm::{self, FarmView, Site};
use civ_agents::history::Reason;
use civ_agents::params::{Behavior, interpolate};
use civ_agents::person::stock_kcal;
use civ_agents::population::{TimeUse, cell_of, home_hearth};
use civ_content::ContentRegistry;
use civ_core::time::{DAYS_PER_YEAR, MINUTES_PER_DAY};
use civ_core::{PermanentId, SimTime};
use civ_land::{CropParams, Field, FieldStage, FieldTask, RectCm, Unworkable};
use civ_sim::{Mode, NewWorld, Rules, Sim, persist};
use civ_world::nav::TravelField;
use commons_persist::{SaveDir, SaveKind, SectionTag, SnapshotReader};

const IDENTITY: [u8; 16] = [7; 16];
/// Seed or hours enough that no gate refuses for want of them.
const MANY: f64 = 1e12;
/// Kinds of ground by the clearing it needs: none, some, and all of it woodland's.
const KINDS: [&str; 3] = ["open", "mixed", "woodland"];
/// Contradictions shown in full.
const SHOWN: usize = 10;

#[derive(Clone, Copy)]
struct Asked {
    seed: u64,
    band: u32,
    by_household: bool,
    size: u32,
}

/// What a household's day was, as to new ground: the first of these that holds of it, but that a
/// day on which it marked a new field out is `Begun` whatever its gates said.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Enough,
    Seed,
    SeedStanding,
    Labour,
    NoSite,
    Weather,
    Idle,
    HeldFirst,
    Begun,
}

const STATES: [(State, &str); 9] = [
    (State::Enough, "has enough ground"),
    (State::Seed, "refused for seed"),
    (
        State::SeedStanding,
        "refused for seed, only for a standing crop's",
    ),
    (State::Labour, "refused for labour"),
    (State::NoSite, "no site found"),
    (State::Weather, "wet, snow or frozen"),
    (State::Idle, "wanted and free, nothing begun"),
    (
        State::HeldFirst,
        "wanted and free, ground it holds comes first",
    ),
    (State::Begun, "begun"),
];

/// A household as a day opens.
#[derive(Clone)]
struct Home {
    id: PermanentId,
    at: (f32, f32),
    settlement: Option<PermanentId>,
    members: usize,
    labour_per_day: f64,
    seed_kg: f64,
    food_kcal: f64,
}

/// The households and every field, as a day opens.
#[derive(Clone)]
struct Standing {
    homes: Vec<Home>,
    fields: Vec<Field>,
}

/// The ground a household chooses new fields from: walks from its hearth, and the cells in reach a
/// field could be broken on.
struct Ground {
    reach: TravelField,
    cells: Vec<(u32, f32)>,
}

/// What a household's day said of new ground.
struct Gate {
    state: State,
    /// Refused for seed, and it would have been for labour too.
    both: bool,
    /// Refused for labour only by the clearing the site needs.
    dear: bool,
    weather: Option<Unworkable>,
    beyond_walk: Vec<PermanentId>,
    near_enough: bool,
    /// The gates taken one by one say what `wants_new_field` says.
    agrees: bool,
    /// The same with the seed line asked only in the window.
    agrees_in_window_only: bool,
    ground: PermanentId,
}

struct Gates {
    of: BTreeMap<PermanentId, Gate>,
    grounds: BTreeMap<PermanentId, Ground>,
    /// The ground at the first hearth cannot be worked this day.
    shut: bool,
}

/// What was counted over some days.
#[derive(Clone, Default)]
struct Tally {
    days: u32,
    shut_days: u32,
    people_days: f64,
    home_days: u32,
    /// Hours of a capable adult's work the engine counts: preparing, and all field work.
    prepare_h: f64,
    field_h: f64,
    /// People's hours: building, all work, walking, and walking for field work.
    build_h: f64,
    work_h: f64,
    walk_h: f64,
    walk_farm_h: f64,
    /// Preparing as counted at the fields, and the same with clearing left out.
    counted_h: f64,
    counted_bare_h: f64,
    /// Hectares, by kind of ground.
    marked: [f64; 3],
    broken: [f64; 3],
    prepared: [f64; 3],
    sown: [f64; 3],
    walks: [Vec<f64>; 3],
    states: [u32; STATES.len()],
    both: u32,
    dear: u32,
    weather: [u32; 3],
}

impl Tally {
    fn add(&mut self, o: &Tally) {
        self.days += o.days;
        self.shut_days += o.shut_days;
        self.people_days += o.people_days;
        self.home_days += o.home_days;
        self.prepare_h += o.prepare_h;
        self.field_h += o.field_h;
        self.build_h += o.build_h;
        self.work_h += o.work_h;
        self.walk_h += o.walk_h;
        self.walk_farm_h += o.walk_farm_h;
        self.counted_h += o.counted_h;
        self.counted_bare_h += o.counted_bare_h;
        for k in 0..KINDS.len() {
            self.marked[k] += o.marked[k];
            self.broken[k] += o.broken[k];
            self.prepared[k] += o.prepared[k];
            self.sown[k] += o.sown[k];
            self.walks[k].extend_from_slice(&o.walks[k]);
            self.weather[k] += o.weather[k];
        }
        for (a, b) in self.states.iter_mut().zip(o.states) {
            *a += b;
        }
        self.both += o.both;
        self.dear += o.dear;
    }

    /// People, on a day of these.
    fn people(&self) -> f64 {
        (self.people_days / f64::from(self.days.max(1))).max(1e-9)
    }

    fn print(&self) {
        let n = self.people();
        println!(
            "   {} days, {} of them too wet, snowed or frozen at the hearth; {n:.1} people in {:.1} \
             households",
            self.days,
            self.shut_days,
            f64::from(self.home_days) / f64::from(self.days.max(1)),
        );
        println!(
            "   hours a head: preparing {:.1} (all field work {:.1}), as a capable adult's; people's \
             own: building {:.1}, all work {:.1}, walking {:.1} (for the fields {:.1})",
            self.prepare_h / n,
            self.field_h / n,
            self.build_h / n,
            self.work_h / n,
            self.walk_h / n,
            self.walk_farm_h / n,
        );
        for (name, ha) in [
            ("marked out", &self.marked),
            ("broken", &self.broken),
            ("prepared", &self.prepared),
            ("sown", &self.sown),
        ] {
            println!("   {name:11} {}", by_kind(ha, n));
        }
        let walks: Vec<String> = KINDS
            .iter()
            .zip(&self.walks)
            .map(|(k, w)| {
                let m = median(w).map_or_else(|| "-".to_owned(), |m| format!("{m:.1}"));
                format!("{k} {m} ({} fields)", w.len())
            })
            .collect();
        println!(
            "   median walk to ground marked out, minutes: {}",
            walks.join(", ")
        );
        println!("   household-days ({}):", self.home_days);
        for (i, (state, name)) in STATES.iter().enumerate() {
            let count = self.states[i];
            let more = match state {
                State::Seed => format!("; for labour too {}", self.both),
                State::Labour => {
                    format!("; only for the clearing the site needs {}", self.dear)
                }
                State::Weather => format!(
                    "; wet {}, snow {}, frozen {}",
                    self.weather[0], self.weather[1], self.weather[2]
                ),
                _ => String::new(),
            };
            println!(
                "     {name:46} {count:6} {:5.1} %{more}",
                100.0 * f64::from(count) / f64::from(self.home_days.max(1))
            );
        }
    }
}

/// Hectares by kind of ground, their sum, and that a head of `n` people.
fn by_kind(ha: &[f64; 3], n: f64) -> String {
    let all: f64 = ha.iter().sum();
    format!(
        "{all:7.2} ha ({:.3} a head): open {:.2}, mixed {:.2}, woodland {:.2}",
        all / n,
        ha[0],
        ha[1],
        ha[2]
    )
}

fn median(of: &[f64]) -> Option<f64> {
    let mut of = of.to_vec();
    of.sort_by(f64::total_cmp);
    of.get(of.len() / 2).copied()
}

fn verdict(ok: bool) -> &'static str {
    if ok { "PASS" } else { "FAIL" }
}

/// The crop the content's households grow.
fn crop_of(rules: &Rules) -> &CropParams {
    &rules.catalog.crops[rules.people.farm.crop]
}

/// The most clearing any arable ground needs, person-hours a hectare: woodland's.
fn woodland_h(rules: &Rules) -> f64 {
    let arable = rules.land.habitats.iter().filter(|h| h.arable);
    arable.map(|h| h.clear_h_per_ha).fold(0.0, f64::max)
}

/// Which of [`KINDS`] ground is that needs `clear` hours a hectare of clearing.
fn kind(clear: f64, woodland: f64) -> usize {
    if clear <= 0.0 {
        0
    } else if clear + 0.5 >= woodland {
        2
    } else {
        1
    }
}

/// Ground under every crop, as `arc` reads it, hectares.
fn sown_ha(rules: &Rules, fields: &[Field]) -> f64 {
    let crops = rules.catalog.crops.iter().enumerate();
    crops
        .map(|(ci, crop)| farm::sown_ha(fields.iter(), crop, ci))
        .sum()
}

fn make(content: &ContentRegistry, asked: Asked) -> Result<Sim, String> {
    let request = NewWorld {
        name: format!("Run {}", asked.seed),
        seed: asked.seed,
        preset_id: content.default_preset().id.clone(),
        size_cells: asked.size,
        band_size: asked.band,
        neighbours: Vec::new(),
        neighbours_known: false,
        start_id: String::new(),
        cultures: Vec::new(),
        regime_id: String::new(),
    };
    let mut sim =
        Sim::create_for_tests(&request, content, IDENTITY).map_err(|e| format!("{e:?}"))?;
    if let Some(problem) = sim.founding_problem() {
        return Err(format!("the band could not settle: {problem}"));
    }
    // As `arc` lives: a skip by household, or a speed lived by the minute.
    if asked.by_household {
        let _ = sim.begin_skip();
    } else if Mode::of_speed(sim.speed()) != Mode::Detailed {
        sim.set_speed(1.0).map_err(|e| format!("{e:?}"))?;
    }
    Ok(sim)
}

/// The day index on which the sowing window of the second year closes: the last read.
fn last_day(rules: &Rules) -> i64 {
    DAYS_PER_YEAR + i64::from(crop_of(rules).sow_until_day)
}

/// The digest of every section of `sim`'s save but the header, which keeps the wall clock.
fn digests(sim: &mut Sim) -> Result<Vec<(SectionTag, u32, u64)>, String> {
    let folder = tempfile::tempdir().map_err(|e| format!("{e:?}"))?;
    let dir =
        SaveDir::create(folder.path(), civ_schema::SAVE_EXTENSION).map_err(|e| format!("{e:?}"))?;
    let path = persist::save(sim, &dir, SaveKind::Manual, "ledger")
        .map_err(|e| format!("{e:?}"))?
        .path;
    let reader =
        SnapshotReader::open_file(&path, Default::default()).map_err(|e| format!("{e:?}"))?;
    Ok(reader
        .chunks()
        .iter()
        .filter(|c| c.tag != persist::SECTION_META)
        .map(|c| (c.tag, c.index, c.raw_digest))
        .collect())
}

/// The same world lived the same days with nothing read of it, and its digests.
fn unread(content: &ContentRegistry, asked: Asked) -> Result<Vec<(SectionTag, u32, u64)>, String> {
    let mut sim = make(content, asked)?;
    let last = last_day(sim.rules());
    while sim.now().day_index() <= last {
        sim.advance_to_midnight().map_err(|e| format!("{e:?}"))?;
    }
    digests(&mut sim)
}

fn standing(sim: &Sim) -> Standing {
    let (now, rules, people) = (sim.now(), sim.rules(), sim.people());
    let (params, goods) = (&rules.people, &rules.catalog.goods);
    let seed_good = crop_of(rules).seed_good;
    let households = people.households.iter().map(|(_, h)| h);
    let homes = households
        .filter(|h| !h.members.is_empty())
        .map(|h| {
            let stores = h.stores_by_hearth(now, goods, &home_hearth(params, h.members.len()));
            let capable: f64 = h
                .members
                .iter()
                .filter_map(|&m| people.person(m))
                .map(|p| interpolate(&params.capacity_by_age, p.age_years(now)))
                .sum();
            Home {
                id: h.id,
                at: h.home,
                settlement: h.settlement,
                members: h.members.len(),
                labour_per_day: capable * params.farm.work_hours_per_day,
                seed_kg: stores.get(seed_good).copied().unwrap_or(0.0).max(0.0),
                food_kcal: stock_kcal(&stores, goods),
            }
        })
        .collect();
    Standing {
        homes,
        fields: sim.land().fields.clone(),
    }
}

impl Standing {
    fn of(&self, household: PermanentId) -> Vec<&Field> {
        let all = self.fields.iter();
        all.filter(|f| f.household == household).collect()
    }

    /// As a household-resolved `day` finds it: the midnight's own work on the fields done (a
    /// prepared field's window closing, a crop lost), and in the window the seed a household set
    /// aside from its grain at the midnight, read back from what `closing` holds and the day sowed.
    fn at_midnight(&self, rules: &Rules, closing: &Standing, day: i64) -> Standing {
        let crop = crop_of(rules);
        let ci = rules.people.farm.crop;
        let midnight = SimTime::from_minutes(day * MINUTES_PER_DAY);
        let mut fields = self.fields.clone();
        for f in &mut fields {
            if let Some(c) = rules.catalog.crops.get(usize::from(f.crop)) {
                let _ = f.new_day(c, day, midnight, 0.0);
            }
        }
        let mut homes = self.homes.clone();
        if crop.can_prepare(day) {
            let sown = |s: &Standing, h| farm::sown_ha(s.of(h).into_iter(), crop, ci);
            for h in &mut homes {
                if let Some(after) = closing.homes.iter().find(|x| x.id == h.id) {
                    let went = (sown(closing, h.id) - sown(self, h.id)).max(0.0);
                    h.seed_kg = h.seed_kg.max(after.seed_kg + went * crop.seed_kg_per_ha);
                }
            }
        }
        Standing { homes, fields }
    }
}

/// What `home` knows of its farming on `day`, as `Population::decide` puts it together, holding
/// `fields`. What only the worth of work already sown, of a harvest more, or of dung reads is left
/// out: no gate on new ground, and no choice between fields to prepare, does.
fn view<'a>(
    rules: &'a Rules,
    fields: Vec<&'a Field>,
    home: &Home,
    (beyond_walk, near_enough): (Vec<PermanentId>, bool),
    workable_share: f64,
    day: i64,
) -> FarmView<'a> {
    let (crop, params) = (crop_of(rules), &rules.people);
    let grain = rules.catalog.goods.get(crop.good);
    let kcal_per_kg = grain.map_or(0.0, |g| g.kcal_per_kg);
    let still_worked = |f: &&Field| {
        f.reserved.is_none() || matches!(f.stage, FieldStage::Sown | FieldStage::Reaped)
    };
    FarmView {
        crop,
        kcal_per_kg,
        fields: fields.into_iter().filter(still_worked).collect(),
        beyond_walk,
        near_enough,
        day,
        labour_per_day: home.labour_per_day,
        seed_kg: home.seed_kg,
        room: 1.0,
        need_kg: farm::need_grain_kg(home.members.max(1), params, kcal_per_kg),
        plan_yield_share: params.farm.plan_yield_share,
        workable_share,
        peak_ratio: params.farm.peak_work_hours_per_day / params.farm.work_hours_per_day.max(1e-9),
        climatology: None,
        manuring: None,
        carry_kg: params.household.carry_kg,
        carry_load_min: params.farm.carry_load_min,
    }
}

/// The gate that keeps a household from marking out `ha` of new ground needing `clear` hours a
/// hectare of clearing, if one does, and whether, refused for seed, it is short of labour too. Each
/// gate is the engine's own `wants_new_field`, asked with the other's want met: seed, as the engine
/// asks it, before labour. Out of the window the seed of the ground under a standing crop is asked
/// for as well; given that seed, one it alone held back wants the ground. `seed_all_year` false
/// asks for seed in the window only, which is wrong: it is there to see the check fail.
fn refusal(view: &FarmView, ha: f64, clear: f64, seed_all_year: bool) -> Option<(State, bool)> {
    let wants = |seed_kg: f64, labour_per_day: f64| {
        let mut v = view.clone();
        (v.seed_kg, v.labour_per_day) = (seed_kg, labour_per_day);
        v.wants_new_field(ha, clear)
    };
    let in_window = view.crop.can_prepare(view.day);
    if !wants(MANY, MANY) {
        return Some((State::Enough, false));
    }
    if (in_window || seed_all_year) && !wants(view.seed_kg, MANY) {
        let sown = view.fields.iter().filter(|f| f.stage == FieldStage::Sown);
        let standing_kg = sown.map(|f| f.area_ha()).sum::<f64>() * view.crop.seed_kg_per_ha;
        if !in_window && wants(view.seed_kg + standing_kg, view.labour_per_day) {
            return Some((State::SeedStanding, false));
        }
        return Some((State::Seed, !wants(MANY, view.labour_per_day)));
    }
    if !wants(MANY, view.labour_per_day) {
        return Some((State::Labour, false));
    }
    None
}

/// The share of the sowing window's days the ground can usually be worked.
fn workable_share(sim: &Sim) -> f64 {
    let share = &sim.land().climatology.workable_share;
    let ci = sim.rules().people.farm.crop;
    share.get(ci).copied().unwrap_or(1.0)
}

/// Walks from `origin`, as far as the household's decisions plan, and the ground in a field's walk.
fn ground(sim: &Sim, origin: (f32, f32)) -> Ground {
    let (map, nav, land, rules) = (sim.map(), sim.nav(), sim.land(), sim.rules());
    let walks = rules.catalog.activities.iter().map(|a| a.max_walk_minutes);
    let most_s = (f64::from(walks.max().unwrap_or(60)) * 60.0 * 1.2) as f32;
    let reach = nav.travel_field(&map.elevation, cell_of(map, origin), most_s, &|c| {
        land.wear.factor(c)
    });
    let cells = farm::breakable_in_reach(map, nav, land, &rules.land, &reach, &rules.people);
    Ground { reach, cells }
}

/// Minutes' walk to `rect` by `reach`.
fn walk_min(sim: &Sim, reach: &TravelField, rect: &RectCm) -> Option<f64> {
    let cell = cell_of(sim.map(), rect.centre_m());
    reach.seconds_to(cell).map(|s| f64::from(s) / 60.0)
}

/// The hearth `home` plans its walks from: its settlement's, or its own.
fn hearth(sim: &Sim, home: &Home) -> (PermanentId, (f32, f32)) {
    let all = sim.land().settlements.iter();
    all.filter(|s| Some(s.id) == home.settlement)
        .map(|s| (s.id, s.hearth_m))
        .next()
        .unwrap_or((home.id, home.at))
}

/// The one new site `home` is shown on `day`, found by the engine's own search.
fn site(sim: &Sim, home: &Home, from: &Ground, day: i64) -> Option<Site> {
    let rules = sim.rules();
    let settled = |s: Option<PermanentId>| s.is_some() && s == home.settlement;
    let mut homes: Vec<(f32, f32)> = sim
        .people()
        .households
        .iter()
        .map(|(_, x)| x)
        .filter(|x| x.id == home.id || settled(x.settlement))
        .map(|x| x.home)
        .collect();
    let settlements = sim.land().settlements.iter();
    homes.extend(
        settlements
            .filter(|s| settled(Some(s.id)))
            .map(|s| s.hearth_m),
    );
    let key = [
        sim.meta().seed,
        farm::PURPOSE_SITE,
        home.id.get(),
        day as u64,
    ];
    farm::find_site(
        sim.map(),
        sim.nav(),
        sim.land(),
        &rules.land,
        &from.cells,
        &homes,
        &rules.people,
        crop_of(rules),
        &key,
        home.id,
    )
}

/// What `day` said of new ground to each household of `opening`, by the weather and the ground of
/// `sim` as it stands.
fn gates(sim: &Sim, opening: &Standing, day: i64) -> Gates {
    let (rules, land) = (sim.rules(), sim.land());
    let (crop, params) = (crop_of(rules), &rules.people);
    let field_ha = params.farm.field_m * params.farm.field_m / 10_000.0;
    let share = workable_share(sim);
    let kcal = rules.catalog.goods.get(crop.good);
    let kcal = kcal.map_or(0.0, |g| g.kcal_per_kg);
    let acts = rules.catalog.activities.iter();
    let session_h = acts
        .filter(|a| a.behavior == Behavior::Farm && a.task == Some(FieldTask::Prepare))
        .map(|a| f64::from(a.max_minutes) / 60.0)
        .next()
        .unwrap_or(4.0);
    let unworkable = |r: &RectCm| land.unworkable_at(&rules.land, sim.map(), r.centre_m());
    let weather = |r: &RectCm| {
        unworkable(r).map(|why| match why {
            Unworkable::Wet => Reason::WetGround,
            Unworkable::Snow => Reason::SnowCover,
            Unworkable::Frozen => Reason::FrozenGround,
        })
    };
    let mut grounds: BTreeMap<PermanentId, Ground> = BTreeMap::new();
    let mut of = BTreeMap::new();
    for home in &opening.homes {
        let (key, origin) = hearth(sim, home);
        let from = grounds.entry(key).or_insert_with(|| ground(sim, origin));
        let fields = opening.of(home.id);
        let (mut beyond_walk, mut near_ha) = (Vec::new(), 0.0);
        for f in &fields {
            match walk_min(sim, &from.reach, &f.rect) {
                Some(m) if m <= params.farm.max_walk_minutes => near_ha += f.area_ha(),
                _ => beyond_walk.push(f.id),
            }
        }
        let expected = farm::expected_yield_kg_ha(fields.iter().copied(), crop, day);
        let need_ha = farm::need_area_ha(home.members, params, crop, kcal, expected);
        let near_enough = beyond_walk.is_empty() || near_ha >= need_ha;
        let v = view(
            rules,
            fields,
            home,
            (beyond_walk.clone(), near_enough),
            share,
            day,
        );
        let refused = refusal(&v, field_ha, 0.0, true);
        let wants = v.wants_new_field(field_ha, 0.0);
        let mut gate = Gate {
            state: State::Idle,
            both: false,
            dear: false,
            weather: None,
            beyond_walk,
            near_enough,
            agrees: refused.is_none() == wants,
            agrees_in_window_only: refusal(&v, field_ha, 0.0, false).is_none() == wants,
            ground: key,
        };
        if let Some((state, both)) = refused {
            (gate.state, gate.both) = (state, both);
        } else if let Some(s) = site(sim, home, from, day) {
            let walk = |f: &Field| walk_min(sim, &from.reach, &f.rect);
            if let Some(why) = unworkable(&s.rect) {
                (gate.state, gate.weather) = (State::Weather, Some(why));
            } else if !v.wants_new_field(s.rect.area_ha(), s.clear_h_per_ha) {
                (gate.state, gate.dear) = (State::Labour, true);
            } else if !v
                .best(FieldTask::Prepare, session_h, Some(&s), &walk, &weather)
                .is_ok_and(|o| o.field.is_none())
            {
                gate.state = State::HeldFirst;
            }
        } else {
            gate.state = State::NoSite;
        }
        of.insert(home.id, gate);
    }
    let first = land.settlements.first();
    let shut = first.is_some_and(|s| {
        let why = land.unworkable_at(&rules.land, sim.map(), s.hearth_m);
        why.is_some()
    });
    Gates { of, grounds, shut }
}

/// Hours of preparing a field took between two readings: the work on it, ground broken or prepared
/// between them at its full cost. `clearing` false leaves the clearing out of the cost, which is
/// wrong: it is there to see the check fail.
fn preparing_h(before: Option<&Field>, f: &Field, crop: &CropParams, clearing: bool) -> f64 {
    let fallow = before.is_none_or(|b| b.stage == FieldStage::Fallow);
    let broken = before.is_some_and(|b| b.broken);
    let done = before.map_or(0.0, |b| f64::from(b.work_h));
    let now = if f.stage == FieldStage::Fallow {
        f64::from(f.work_h)
    } else {
        0.0
    };
    if !fallow {
        return now;
    }
    if f.stage == FieldStage::Fallow && f.broken == broken {
        return now - done;
    }
    let clear = if clearing {
        f64::from(f.clear_h_per_ha)
    } else {
        0.0
    };
    let whole = if broken {
        crop.prepare_h_per_ha
    } else {
        crop.break_h_per_ha + clear
    };
    whole * f.area_ha() - done + now
}

/// What the reading checks as it goes.
#[derive(Default)]
struct Checks {
    disagree: u32,
    disagree_in_window_only: u32,
    /// Days a household marked a field out, those of them its gates had refused it as the day
    /// opened, and those they refuse asked as the day closes instead.
    begun: u32,
    begun_refused: u32,
    begun_refused_at_close: u32,
    /// Fields marked out by households formed the day they did.
    formed_that_day: u32,
}

/// Counts one lived `day`: `raw` as the day before left the world, `opening` as the day found it.
#[allow(clippy::too_many_arguments)]
fn count_day(
    sim: &Sim,
    day: i64,
    raw: &Standing,
    opening: &Standing,
    closing: &Standing,
    gates: &Gates,
    (time, field_h): (&TimeUse, &[f64; 7]),
    checks: &mut Checks,
) -> Tally {
    let rules = sim.rules();
    let woodland = woodland_h(rules);
    let share = workable_share(sim);
    let mut t = Tally {
        days: 1,
        shut_days: u32::from(gates.shut),
        people_days: opening.homes.iter().map(|h| h.members as f64).sum(),
        home_days: opening.homes.len() as u32,
        ..Tally::default()
    };
    // Hours: work as `arc` counts it, every activity but these.
    let people = sim.people();
    let not_work = [
        Behavior::Sleep,
        Behavior::Eat,
        Behavior::Socialize,
        Behavior::Rest,
        Behavior::Play,
    ];
    for (i, b) in Behavior::ALL.iter().enumerate() {
        let spent = (people.time_use.work[i] - time.work[i]) / 60.0;
        if !not_work.contains(b) {
            t.work_h += spent;
        }
        if *b == Behavior::Build {
            t.build_h += spent;
        }
        if *b == Behavior::Farm {
            t.walk_farm_h += (people.time_use.walking_for[i] - time.walking_for[i]) / 60.0;
        }
    }
    t.walk_h = (people.time_use.walking - time.walking) / 60.0;
    for (i, task) in FieldTask::ALL.iter().enumerate() {
        let spent = people.margins.field_h[i] - field_h[i];
        t.field_h += spent;
        if *task == FieldTask::Prepare {
            t.prepare_h += spent;
        }
    }
    // The fields.
    let before: BTreeMap<PermanentId, &Field> = raw.fields.iter().map(|f| (f.id, f)).collect();
    let mut new: BTreeMap<PermanentId, &Field> = BTreeMap::new();
    for f in &closing.fields {
        let Some(crop) = rules.catalog.crops.get(usize::from(f.crop)) else {
            continue;
        };
        let was = before.get(&f.id).copied();
        let k = kind(f64::from(f.clear_h_per_ha), woodland);
        t.counted_h += preparing_h(was, f, crop, true);
        t.counted_bare_h += preparing_h(was, f, crop, false);
        let stage = was.map_or(FieldStage::Fallow, |b| b.stage);
        if was.is_none() {
            t.marked[k] += f.area_ha();
            let from = gates.of.get(&f.household).map(|g| g.ground);
            let walk = from
                .and_then(|g| gates.grounds.get(&g))
                .and_then(|g| walk_min(sim, &g.reach, &f.rect));
            t.walks[k].extend(walk);
            new.entry(f.household).or_insert(f);
        }
        if f.broken && !was.is_some_and(|b| b.broken) {
            t.broken[k] += f.area_ha();
        }
        let ready = f.stage == FieldStage::Prepared
            || (f.stage == FieldStage::Sown && stage == FieldStage::Fallow);
        if ready && stage != FieldStage::Prepared {
            t.prepared[k] += f.area_ha();
        }
        if f.stage == FieldStage::Sown && stage != FieldStage::Sown {
            t.sown[k] += f.crop_ha();
        }
    }
    // The households.
    for home in &opening.homes {
        let Some(gate) = gates.of.get(&home.id) else {
            continue;
        };
        checks.disagree += u32::from(!gate.agrees);
        checks.disagree_in_window_only += u32::from(!gate.agrees_in_window_only);
        let mut state = gate.state;
        if let Some(f) = new.remove(&home.id) {
            state = State::Begun;
            checks.begun += 1;
            let walks = || (gate.beyond_walk.clone(), gate.near_enough);
            let (ha, clear) = (f.area_ha(), f64::from(f.clear_h_per_ha));
            let v = view(rules, opening.of(home.id), home, walks(), share, day);
            if let Some((why, _)) = refusal(&v, ha, clear, true) {
                checks.begun_refused += 1;
                if checks.begun_refused as usize <= SHOWN {
                    println!(
                        "   refused and yet begun: household {} on day {day}, {why:?}, {:.1} kg of \
                         seed, {:.1} h a day, {:.2} ha held, clearing {clear:.0} h/ha",
                        home.id,
                        home.seed_kg,
                        home.labour_per_day,
                        v.fields.iter().map(|f| f.area_ha()).sum::<f64>()
                    );
                }
            }
            if let Some(after) = closing.homes.iter().find(|h| h.id == home.id) {
                let v = view(rules, closing.of(home.id), after, walks(), share, day);
                let refused = refusal(&v, ha, clear, true).is_some();
                checks.begun_refused_at_close += u32::from(refused);
            }
        } else {
            t.both += u32::from(gate.both);
            t.dear += u32::from(gate.dear);
            match gate.weather {
                Some(Unworkable::Wet) => t.weather[0] += 1,
                Some(Unworkable::Snow) => t.weather[1] += 1,
                Some(Unworkable::Frozen) => t.weather[2] += 1,
                None => {}
            }
        }
        if let Some(i) = STATES.iter().position(|&(s, _)| s == state) {
            t.states[i] += 1;
        }
    }
    checks.formed_that_day += new.len() as u32;
    t
}

/// Food and seed held as a day opens.
fn held_words(rules: &Rules, s: &Standing) -> String {
    let day_kcal = rules.people.household.daily_kcal_per_person;
    let people: f64 = s.homes.iter().map(|h| h.members as f64).sum();
    let days = |h: &Home| h.food_kcal / (h.members as f64 * day_kcal).max(1.0);
    let each: Vec<f64> = s.homes.iter().map(days).collect();
    let all: f64 = s.homes.iter().map(|h| h.food_kcal).sum();
    let seed: f64 = s.homes.iter().map(|h| h.seed_kg).sum();
    format!(
        "food for {:.0} days (the median household {:.0}; {} of {} households under 30 days); seed \
         {:.1} kg a head, enough for {:.3} ha a head",
        all / (people * day_kcal).max(1.0),
        median(&each).unwrap_or(0.0),
        each.iter().filter(|&&d| d < 30.0).count(),
        each.len(),
        seed / people.max(1.0),
        seed / people.max(1.0) / crop_of(rules).seed_kg_per_ha,
    )
}

/// The ground held: what lies unbroken, what is broken, and what is under crop.
fn print_ground(rules: &Rules, s: &Standing) {
    let woodland = woodland_h(rules);
    let people: f64 = s.homes.iter().map(|h| h.members as f64).sum();
    let mut of = [[0.0f64; 3]; 4];
    for f in &s.fields {
        let k = kind(f64::from(f.clear_h_per_ha), woodland);
        let row = match (f.broken, f.work_h > 0.0) {
            (false, false) => 0,
            (false, true) => 1,
            (true, _) => 2,
        };
        of[row][k] += f.area_ha();
        if f.stage == FieldStage::Sown {
            of[3][k] += f.crop_ha();
        }
    }
    let names = ["marked only", "part-broken", "broken", "under crop"];
    for (name, ha) in names.iter().zip(&of) {
        println!("   held, {name:11} {}", by_kind(ha, people.max(1.0)));
    }
}

fn print_founding(sim: &Sim, opening: &Standing) {
    let (map, land, rules) = (sim.map(), sim.land(), sim.rules());
    let woodland = woodland_h(rules);
    let cell_ha = f64::from(map.cell_size_m).powi(2) / 10_000.0;
    for s in &land.settlements {
        let cell = cell_of(map, s.hearth_m);
        let width = map.width as usize;
        println!(
            "hearth of {}: {:.0} m east, {:.0} m south (cell {}, {})",
            s.name,
            s.hearth_m.0,
            s.hearth_m.1,
            cell % width,
            cell / width
        );
        let from = ground(sim, s.hearth_m);
        let mut ha = [0.0f64; 3];
        let mut walks: [Vec<f64>; 3] = Default::default();
        for &(c, secs) in &from.cells {
            let p = land.patches.of_cell(c as usize, map.width);
            let class = land.patches.class.get(p);
            let habitat = class.and_then(|&h| rules.land.habitats.get(usize::from(h)));
            let k = kind(habitat.map_or(0.0, |h| h.clear_h_per_ha), woodland);
            ha[k] += cell_ha;
            walks[k].push(f64::from(secs) / 60.0);
        }
        println!(
            "   arable in a field's walk: open {:.0} ha (median walk {:.1} min), partly wooded {:.0}, \
             woodland {:.0} ha (median walk {:.1} min)",
            ha[0],
            median(&walks[0]).unwrap_or(0.0),
            ha[1],
            ha[2],
            median(&walks[2]).unwrap_or(0.0)
        );
    }
    let (crop, params) = (crop_of(rules), &rules.people);
    let people: usize = opening.homes.iter().map(|h| h.members).sum();
    let grain = rules.catalog.goods.get(crop.good);
    let kcal = grain.map_or(0.0, |g| g.kcal_per_kg);
    println!(
        "{people} people in {} households; clearing woodland {woodland:.0} h/ha, breaking {:.0}, \
         preparing again {:.0}, sowing {:.0}; the kernel plans {:.3} ha a head; the ground can \
         usually be worked on {:.0} % of the window's days",
        opening.homes.len(),
        crop.break_h_per_ha,
        crop.prepare_h_per_ha,
        crop.sow_h_per_ha,
        farm::need_area_ha(1, params, crop, kcal, crop.yield_kg_per_ha),
        100.0 * workable_share(sim)
    );
}

fn month_of(day: i64) -> (i64, u8) {
    let d = SimTime::from_minutes(day * MINUTES_PER_DAY).date();
    (d.year, d.month)
}

const SEASONS: [&str; 4] = [
    "1 March of year 1 to the window's close",
    "the window's close to the first threshing",
    "the first threshing to 28 February",
    "1 March of year 2 to the window's close",
];

/// Lives the world, printing as it goes; gives what the checks need.
fn read(sim: &mut Sim, by_household: bool) -> (Tally, Checks) {
    let rules: Arc<Rules> = sim.rules().clone();
    let crop = crop_of(&rules);
    let last = last_day(&rules);
    let thresh = FieldTask::ALL
        .iter()
        .position(|&t| t == FieldTask::Thresh)
        .unwrap_or(4);
    let mut checks = Checks::default();
    let mut raw = standing(sim);
    print_founding(sim, &raw);
    let mut held = held_words(&rules, &raw);
    let (mut all, mut month) = (Tally::default(), Tally::default());
    let mut seasons: [Tally; 4] = Default::default();
    let mut under: Option<(i64, u8)> = None;
    // The most ground under crop in each of `arc`'s years, which begin at the first midnight.
    let mut arc_start: Option<i64> = None;
    let mut arc_sown = [0.0f64; 2];
    while sim.now().day_index() <= last {
        let time = sim.people().time_use.clone();
        let field_h = sim.people().margins.field_h;
        let (day, lived, closing, opening, asked) = if by_household {
            let lived = sim.advance_to_midnight();
            let day = sim.now().day_index();
            let closing = standing(sim);
            let opening = raw.at_midnight(&rules, &closing, day);
            let asked = gates(sim, &opening, day);
            (day, lived, closing, opening, asked)
        } else {
            let day = sim.now().day_index();
            let asked = gates(sim, &raw, day);
            let lived = sim.advance_to_midnight();
            (day, lived, standing(sim), raw.clone(), asked)
        };
        if let Err(e) = lived {
            println!("the world stopped on day {day}: {e:?}");
            break;
        }
        // A month's end, before the first day of the next is counted.
        if under != Some(month_of(day)) {
            if let Some((y, m)) = under {
                println!("\n== year {y}, month {m}: as it opened, {held}");
                month.print();
                print_ground(&rules, &raw);
                held = held_words(&rules, &raw);
                month = Tally::default();
            }
            under = Some(month_of(day));
        }
        let t = count_day(
            sim,
            day,
            &raw,
            &opening,
            &closing,
            &asked,
            (&time, &field_h),
            &mut checks,
        );
        let season = if day > last || (day >= DAYS_PER_YEAR && crop.can_prepare(day)) {
            3
        } else if crop.can_prepare(day) {
            0
        } else if field_h[thresh] > 0.0 {
            2
        } else {
            1
        };
        month.add(&t);
        seasons[season].add(&t);
        all.add(&t);
        // The ground under crop, as `arc` takes it: at every midnight after its first.
        let now = sim.now().day_index();
        let sown = sown_ha(&rules, &closing.fields);
        match arc_start {
            None => arc_start = Some(now),
            Some(start) => {
                let year = ((now - start - 1) / DAYS_PER_YEAR) as usize;
                if let Some(most) = arc_sown.get_mut(year) {
                    *most = most.max(sown);
                }
            }
        }
        if day.rem_euclid(DAYS_PER_YEAR) == i64::from(crop.sow_until_day) {
            let people: f64 = closing.homes.iter().map(|h| h.members as f64).sum();
            println!(
                "\n** the sowing window closes, year {}: {sown:.2} ha under crop, {:.3} a head of \
                 {people:.0}; since the founding {:.0} h of preparing for {:.2} ha broken, {:.0} h a \
                 hectare",
                day.div_euclid(DAYS_PER_YEAR) + 1,
                sown / people.max(1.0),
                all.prepare_h,
                all.broken.iter().sum::<f64>(),
                all.prepare_h / all.broken.iter().sum::<f64>().max(1e-9)
            );
            print_ground(&rules, &closing);
        }
        raw = closing;
    }
    if let Some((y, m)) = under {
        println!("\n== year {y}, month {m} (cut short): as it opened, {held}");
        month.print();
        print_ground(&rules, &raw);
    }
    for (name, t) in SEASONS.iter().zip(&seasons) {
        println!("\n== {name}");
        t.print();
        let broken: f64 = t.broken.iter().sum();
        if broken > 0.0 {
            println!(
                "   {:.0} h of preparing for each hectare broken in it",
                t.prepare_h / broken
            );
        }
    }
    println!(
        "\nARC the most ground under crop: arc's year 1 {:.1} ha, year 2 {:.1} ha",
        arc_sown[0], arc_sown[1]
    );
    (all, checks)
}

fn print_checks(all: &Tally, checks: &Checks) {
    println!("\n== checks");
    let off = |counted: f64| 100.0 * (counted / all.prepare_h.max(1e-9) - 1.0);
    let (whole, bare) = (off(all.counted_h), off(all.counted_bare_h));
    println!(
        "CHECK hours balance: {} ({:.0} h of preparing counted at the fields, {:.0} by the engine: \
         {whole:+.1} %, 5 % allowed)",
        verdict(whole.abs() <= 5.0),
        all.counted_h,
        all.prepare_h
    );
    println!(
        "   with clearing left out it is {bare:+.1} %: the check {}",
        if bare.abs() > 5.0 {
            "is seen to fail"
        } else {
            "could NOT be seen to fail here"
        }
    );
    let states: u32 = all.states.iter().sum();
    println!(
        "CHECK states add to every household-day: {} ({states} of {})",
        verdict(states == all.home_days),
        all.home_days
    );
    println!(
        "CHECK the gates one by one say what the engine's wants_new_field says: {} ({} household-days \
         disagree)",
        verdict(checks.disagree == 0),
        checks.disagree
    );
    println!(
        "   with the seed line asked only on days ground can be prepared {} disagree: the check {}",
        checks.disagree_in_window_only,
        if checks.disagree_in_window_only > 0 {
            "is seen to fail"
        } else {
            "could NOT be seen to fail here"
        }
    );
    println!(
        "CHECK none refused on a day it marked a field out: {} ({} of {} such days)",
        verdict(checks.begun_refused == 0),
        checks.begun_refused,
        checks.begun
    );
    println!(
        "   asked as the day closes instead of as it opens {} are refused: the check {}; {} fields \
         by households formed that day are in no state",
        checks.begun_refused_at_close,
        if checks.begun_refused_at_close > 0 {
            "is seen to fail"
        } else {
            "could NOT be seen to fail here"
        },
        checks.formed_that_day
    );
}

/// The site this reading finds for each household now, against the engine's own answer. It writes
/// to what the engine keeps by for the day, so it comes after everything else.
fn print_sites(sim: &mut Sim) {
    let day = sim.now().day_index();
    let homes = standing(sim).homes;
    let mut grounds: BTreeMap<PermanentId, Ground> = BTreeMap::new();
    let mut mine = Vec::new();
    for home in &homes {
        let (key, origin) = hearth(sim, home);
        let from = grounds.entry(key).or_insert_with(|| ground(sim, origin));
        mine.push(site(sim, home, from, day).map(|s| (s.rect, s.walk_min)));
    }
    let engine = sim.with_ctx_for_tests(|people, ctx| {
        let asked = homes.iter();
        asked
            .map(|h| people.field_site_for_tests(ctx, h.id))
            .collect::<Vec<_>>()
    });
    let same = mine.iter().zip(&engine).filter(|(a, b)| a == b).count();
    println!(
        "CHECK the site found from outside is the engine's: {} ({same} of {} households, {} with a \
         site)",
        verdict(same == homes.len()),
        homes.len(),
        engine.iter().flatten().count()
    );
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let number = |i: usize, or: u64| args.get(i).and_then(|s| s.parse().ok()).unwrap_or(or);
    let asked = Asked {
        seed: number(0, 2),
        band: number(1, 50) as u32,
        by_household: args.get(2).is_none_or(|s| s != "minute"),
        size: number(3, 1024) as u32,
    };
    let root = civ_content::find_content_root(std::path::Path::new(env!("CARGO_MANIFEST_DIR")))
        .expect("content/ is above the crate");
    let content = civ_content::load(&root)
        .registry
        .expect("the content loads");
    println!(
        "field ledger: seed {}, one band of {}, a {}-cell map, lived by {}",
        asked.seed,
        asked.band,
        asked.size,
        if asked.by_household {
            "household"
        } else {
            "the minute"
        }
    );
    thread::scope(|scope| {
        let twin = scope.spawn(|| unread(&content, asked));
        let mut sim = match make(&content, asked) {
            Ok(sim) => sim,
            Err(e) => {
                println!("no world: {e}");
                return;
            }
        };
        let (all, checks) = read(&mut sim, asked.by_household);
        print_checks(&all, &checks);
        let read_of = digests(&mut sim);
        print_sites(&mut sim);
        // Last, as the unread world may still be living.
        match (read_of, twin.join()) {
            (Ok(a), Ok(Ok(b))) => {
                let one: BTreeSet<_> = a.iter().copied().collect();
                let other: BTreeSet<_> = b.iter().copied().collect();
                println!(
                    "CHECK the world is untouched: {} ({} saved sections with the reading, {} \
                     without, {} not in both)",
                    verdict(a == b),
                    a.len(),
                    b.len(),
                    one.symmetric_difference(&other).count()
                );
            }
            (Err(e), _) | (_, Ok(Err(e))) => {
                println!("CHECK the world is untouched: FAIL (no digest: {e})");
            }
            (_, Err(_)) => {
                println!("CHECK the world is untouched: FAIL (the unread world stopped)");
            }
        }
    });
    println!("finished");
}
