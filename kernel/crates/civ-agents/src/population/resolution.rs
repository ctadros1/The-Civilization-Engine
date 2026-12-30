//! A resolution per settlement (M9a slice DF, ADR-0032 §1, §3): which settlements are
//! household-resolved is a run setting, never saved. Their people are parked: an activity with no
//! steps standing at [`PARKED_STEP`], so nothing is scheduled for them, which a save keeps as it is. Parking and taking up
//! the day again happen at a midnight, and change nobody, no holding and no good.

use super::*;

/// The physical activity level of a household-resolved day, the same day's need [`Population`]'s
/// meals reckon with (a design prior until slice DG resolves the day's work).
const NEEDS_DAY_PAR: f64 = 1.6;

/// The step a parked activity stands at: past the end of no steps, which nothing else sets (an
/// activity restarted on load, or a newborn's or founder's first, has no steps and stands at 0).
pub const PARKED_STEP: u8 = u8::MAX;

/// Whether `p` is parked ([`PARKED_STEP`]).
pub(super) fn is_parked(p: &Person) -> bool {
    p.act.steps.is_empty() && p.act.step == PARKED_STEP
}

/// The minute of the day a household-resolved member turns in, having woken at minute `wake` with
/// sleep pressure `waking` and stayed up since: the first minute from sunset at which that
/// pressure, risen awake, weighted by the content's circadian gate (open over the hour before its
/// bedtime, [`needs::circadian`]) reaches the pressure a sleeper wakes at; midnight if it never
/// does. It is the minute a Detailed day's sleep becomes an option (`decide.rs`'s Sleep,
/// [`leisure_until`]; plan §9, "The household day turns in at the content's bedtime", which
/// replaced a fixed two hours after sunset).
fn turn_in_minute(
    sleep: &crate::params::SleepParams,
    waking: f64,
    wake: i64,
    sun: (i64, i64),
) -> i64 {
    let open = |m: i64| {
        needs::sleep_pressure(sleep, waking, (m - wake) as f64, false)
            * needs::circadian(sleep, m, sun)
            >= sleep.wake_pressure
    };
    // After sunset the drive only rises (the pressure awake and the gate both do), so its first
    // open minute is found by halves: shut at `lo`, open at `hi` or `hi` is midnight.
    let mut lo = sun.1.clamp(0, MINUTES_PER_DAY);
    if lo == MINUTES_PER_DAY || open(lo) {
        return lo;
    }
    let mut hi = MINUTES_PER_DAY;
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if open(mid) {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    hi
}

/// Minutes of sleep a day: from turning in at minute `turn_in` ([`turn_in_minute`]) to sunrise,
/// within the content's sleep range.
fn night_minutes(sleep: &crate::params::SleepParams, sun: (i64, i64), turn_in: i64) -> f64 {
    let night = (MINUTES_PER_DAY - turn_in + sun.0) as f64;
    night.clamp(sleep.min_hours * 60.0, sleep.max_hours * 60.0)
}

/// The two parts of a household's day a bench is told of again and again ([`laps`]): what each of
/// its people weighs, and the blocks lived through.
const WEIGHING: &str = "household days: weighing, the options";
const LIVING: &str = "household days: living";

/// Most trips for water a household makes in a household-resolved day (a design bound).
const MAX_WATER_TRIPS: usize = 8;

/// Minutes after sunset a household-resolved day's evening is weighed at, in the dark (ADR-0032
/// §2, amended 2026-10-21). What sits at the hearth is asked of at sunset, when that evening
/// begins ([`Population::decide`]).
const EVENING_WEIGHED_MIN: i64 = 60;

/// What a household-resolved day's planning found for one person (ADR-0032 §2).
#[derive(Debug)]
pub(super) struct Planned {
    /// The options as scored, after the technique gate and a curfew's cost.
    pub cands: Vec<decide::Candidate>,
    /// New ground the household would mark out.
    pub site: Option<Site>,
    /// Minutes a meal takes.
    pub meal_min: u32,
}

/// What every household lives one household-resolved day by: the day's midnight and light, and the
/// content's activities for its night and meals.
#[derive(Clone, Copy, Debug)]
pub(super) struct DayLived {
    /// The midnight that begins it, which all that is lived in it is dated from.
    midnight: SimTime,
    /// The minutes of the day the sun rises and sets.
    sun: (i64, i64),
    /// Sunrise, a minute of the day.
    sunrise: i64,
    /// When its people wake.
    wake: SimTime,
    /// How hard sleep is on the body, against rest.
    sleep_par: f64,
    /// The content's activity for sleep, an index into the catalog's activities.
    sleep_def: u16,
    /// And for meals.
    eat_def: u16,
}

impl DayLived {
    /// The day that begins at `ctx.now`, a midnight.
    pub(super) fn begun(ctx: &Ctx) -> Self {
        let midnight = ctx.now;
        let doy = civ_land::day_of_year(midnight.day_index());
        let sun = needs::daylight(ctx.params.latitude_deg, doy);
        let sunrise = sun.0;
        let wake = midnight.plus_minutes(sunrise.clamp(0, MINUTES_PER_DAY - 1));
        let sleep_par = ctx
            .catalog
            .activities
            .iter()
            .find(|a| a.behavior == Behavior::Sleep)
            .map_or(1.0, |a| a.par);
        let def_of = |b: Behavior| {
            ctx.catalog
                .activities
                .iter()
                .position(|a| a.behavior == b)
                .map_or(0, |i| i as u16)
        };
        DayLived {
            midnight,
            sun,
            sunrise,
            wake,
            sleep_par,
            sleep_def: def_of(Behavior::Sleep),
            eat_def: def_of(Behavior::Eat),
        }
    }
}

/// What the households of a place leave for its close, while its household-resolved day is half
/// lived ([`Population::close_place`]). With [`Population::crew_held`] and
/// [`Population::alongside`], all that such a place holds.
#[derive(Debug, Default)]
pub(super) struct PlaceDay {
    /// Those who kept company at its hearth, in the order they lived: the minutes, and for how
    /// many sessions.
    pub(super) company: Vec<(PermanentId, u32, u32)>,
    /// Each member's minutes from waking to the next midnight away from company and at the
    /// hearth, and that span: the company their relatedness eases toward until then.
    pub(super) relating: Vec<(PermanentId, f64, f64, f64)>,
}

/// Where a household-resolved person's day puts them, block by block (ADR-0032 §6; M9b slice
/// DK): what the observer is shown of a day lived at midnight, by the clock. Recorded as the day
/// is lived, never read by the simulation and never saved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DayBlock {
    /// The minute of the day it begins.
    pub from: u16,
    /// The minute of the day it ends.
    pub until: u16,
    /// Its activity, an index into the catalog's activities.
    pub def: u16,
    /// Where it is drawn: where its work is done, or home.
    pub at: (f32, f32),
    /// Whether it is the night's sleep.
    pub asleep: bool,
}

/// The kinds of claim a day lived by household may lay, in the order [`Dealt`] keeps them.
pub const CLAIMS: [&str; 3] = ["new ground", "a home", "a workshop"];

/// How much of one claim a part of a day may want, in the order [`Dealt`] keeps them.
pub const WISHES: [&str; 4] = [
    "under a third",
    "a third to two thirds",
    "two thirds to one",
    "a whole one",
];

/// What days lived by household wanted and what they were dealt (counters, not saved; read by no
/// decision). Claims are kept by kind ([`CLAIMS`]) and by how much of one a part of a day wanted
/// ([`WISHES`]): added together, what the large wishes are given hides what the small ones lose.
#[derive(Clone, Debug, PartialEq)]
pub struct Dealt {
    /// Parts of a day that wanted a claim.
    pub parts: [[u32; WISHES.len()]; CLAIMS.len()],
    /// Claims wanted, summed.
    pub wanted: [[f64; WISHES.len()]; CLAIMS.len()],
    /// Of each wish `w`, `w (1 - w)`, summed: the variance of a count laid as often as wanted.
    pub variance: [[f64; WISHES.len()]; CLAIMS.len()],
    /// Claims dealt.
    pub dealt: [[u32; WISHES.len()]; CLAIMS.len()],
    /// Fields laid.
    pub laid: u32,
    /// Minutes there were to share, and minutes the blocks lived took, their walks included.
    pub to_share: f64,
    pub lived: f64,
    /// Minutes wanted, walks included, by behaviour in [`Behavior::ALL`] order.
    pub want_min: [f64; Behavior::ALL.len()],
}

impl Default for Dealt {
    fn default() -> Self {
        Dealt {
            parts: Default::default(),
            wanted: Default::default(),
            variance: Default::default(),
            dealt: Default::default(),
            laid: 0,
            to_share: 0.0,
            lived: 0.0,
            want_min: [0.0; Behavior::ALL.len()],
        }
    }
}

impl Dealt {
    /// Counts a part of a day that wanted claim `kind` `want` times and was dealt it `count` times.
    fn claim(&mut self, kind: usize, want: f64, count: u32) {
        let size = wish_size(want);
        self.parts[kind][size] += 1;
        self.wanted[kind][size] += want;
        self.variance[kind][size] += (want * (1.0 - want)).max(0.0);
        self.dealt[kind][size] += count;
    }
}

/// Which of [`WISHES`] a claim wanted `want` times is.
fn wish_size(want: f64) -> usize {
    if want >= 1.0 {
        3
    } else {
        ((want * 3.0) as usize).min(2)
    }
}

/// The minute of the day a household-resolved day's evening is weighed at, by its daylight `sun`
/// (sunrise and sunset).
fn evening_weighed(sun: (i64, i64)) -> i64 {
    sun.1 + EVENING_WEIGHED_MIN
}

/// Where option `c`'s work is done: the end of the last walk before its first work, or `home`.
fn work_place(c: &decide::Candidate, home: (f32, f32)) -> (f32, f32) {
    let mut at = home;
    for s in &c.steps {
        match *s {
            Step::Walk { to } => at = to,
            Step::Work { .. } | Step::Wait { .. } => return at,
            _ => {}
        }
    }
    at
}

/// Behaviours a household-resolved day shares hours among (slice DG): the rest wait for slice DH
/// or are not taken while household-resolved (ADR-0032 §2).
const SHARED: [Behavior; 37] = [
    Behavior::Gather,
    Behavior::Farm,
    Behavior::Build,
    Behavior::Make,
    Behavior::Dig,
    Behavior::Pick,
    Behavior::Try,
    Behavior::Rest,
    Behavior::Play,
    Behavior::Socialize,
    Behavior::Ask,
    Behavior::Trade,
    // Slice DH: work for others and the polity, the watch, care, taking, and the gatherings.
    Behavior::Hire,
    Behavior::Bridge,
    Behavior::Well,
    Behavior::Levee,
    Behavior::Ditch,
    Behavior::Palisade,
    Behavior::Way,
    Behavior::Raise,
    Behavior::Boat,
    Behavior::Cart,
    Behavior::Watch,
    Behavior::Light,
    Behavior::Rounds,
    Behavior::Midden,
    Behavior::Tend,
    Behavior::Call,
    Behavior::Teach,
    Behavior::Study,
    Behavior::Write,
    Behavior::Read,
    Behavior::Take,
    Behavior::Attend,
    Behavior::Poll,
    Behavior::Petition,
    // Slice B29: grain to a neighbour's mill, a walk within the settlement. Not in [`ONCE`], so
    // that a part of a trip is a shorter session; [`Population::mill_minutes`] ends it.
    Behavior::Mill,
];

/// Behaviours whose hours are never shared out while household-resolved (ADR-0032 §2): journeys to
/// another place (a visit, a fetch, carrying dues, a band) and the fire behaviours, as no fire
/// starts there and a burning settlement is held Detailed. Sleep, meals and water are lived apart
/// from the shares, and so are [`JOURNEYS`] where a day has them ([`Population::set_journeys`]):
/// without them none of these is ever taken.
pub const NOT_TAKEN: [Behavior; 9] = [
    Behavior::Visit,
    Behavior::Fetch,
    Behavior::Carry,
    Behavior::Band,
    Behavior::Douse,
    Behavior::Strip,
    Behavior::Salvage,
    Behavior::Pull,
    Behavior::Move,
];

/// Behaviours taken at most once a day: a claim on someone else's goods or work, a round of the
/// watch, coming to a gathering, poll or petition, or a session of trying.
const ONCE: [Behavior; 17] = [
    Behavior::Ask,
    Behavior::Trade,
    Behavior::Hire,
    Behavior::Take,
    Behavior::Watch,
    Behavior::Light,
    Behavior::Rounds,
    Behavior::Midden,
    Behavior::Call,
    Behavior::Teach,
    Behavior::Study,
    Behavior::Write,
    Behavior::Read,
    Behavior::Attend,
    Behavior::Poll,
    Behavior::Petition,
    Behavior::Try,
];

/// What a day's trips for water count their works from, for their draws
/// ([`Population::enacted_works`]): past any a person's own day holds.
const WATER_WORKS: u32 = 1_000;

/// The company a behaviour's work is done in, as [`Population::start_work`] sets it: `Some(true)`
/// at the hearth, `Some(false)` among the household at home, `None` away from both.
fn kept_among(b: Behavior) -> Option<bool> {
    match b {
        Behavior::Socialize | Behavior::Attend | Behavior::Petition | Behavior::Poll => Some(true),
        Behavior::Eat
        | Behavior::Rest
        | Behavior::Play
        | Behavior::Make
        | Behavior::Try
        | Behavior::Tend
        | Behavior::Teach
        | Behavior::Write
        | Behavior::Read => Some(false),
        _ => None,
    }
}

pub(super) fn behavior_of(ctx: &Ctx, c: &decide::Candidate) -> Option<Behavior> {
    ctx.catalog
        .activities
        .get(usize::from(c.scored.def))
        .map(|a| a.behavior)
}

/// Minutes of work an option's steps hold.
fn work_minutes(c: &decide::Candidate) -> u32 {
    c.steps
        .iter()
        .map(|s| match s {
            Step::Work { minutes } | Step::Wait { minutes } => *minutes,
            _ => 0,
        })
        .sum()
}

/// Minutes one repetition of option `c` takes from `home`: its work and its walks. Its walks are
/// reckoned straight off trail from where each begins (an approximation the day's length only
/// weighs; the travel field gives a walk's time when slice DI measures it).
pub(super) fn option_minutes(ctx: &Ctx, c: &decide::Candidate, home: (f32, f32)) -> f64 {
    let speed = ctx.params.nav.tobler_ms(0.0) * ctx.params.nav.offtrail_factor * 60.0;
    let mut at = home;
    let mut walk = 0.0;
    for s in &c.steps {
        if let Step::Walk { to } = *s {
            walk += f64::from((to.0 - at.0).hypot(to.1 - at.1)) / speed.max(1e-6);
            at = to;
        }
    }
    (f64::from(work_minutes(c)) + walk).max(1.0)
}

/// Which of [`CLAIMS`] option `c` lays, if it lays one.
fn lays_claim(c: &decide::Candidate) -> Option<usize> {
    match c.scored.target {
        Target::NewField => Some(0),
        Target::NewBuilding => Some(1),
        Target::NewFirm => Some(2),
        _ => None,
    }
}

/// Whether option `c` is lived at most once a day: a [`ONCE`] behaviour, or a claim to new
/// ground, a home or a workshop.
pub(super) fn once(ctx: &Ctx, c: &decide::Candidate) -> bool {
    behavior_of(ctx, c).is_some_and(|b| ONCE.contains(&b)) || lays_claim(c).is_some()
}

/// Whether nothing is left of what option `c` does (ADR-0032 §2, a block whose precondition no
/// longer holds): field work on a field that no longer needs its task today, done by an earlier
/// repetition or a member lived before (plan §8 36, twenty-first). Manuring is no stage's task
/// and is never done so.
fn task_done(ctx: &Ctx, c: &decide::Candidate) -> bool {
    let Target::Field(field) = c.scored.target else {
        return false;
    };
    let Some(def) = ctx.catalog.activities.get(usize::from(c.scored.def)) else {
        return false;
    };
    let Some(task) = def.task.filter(|_| def.behavior == Behavior::Farm) else {
        return false;
    };
    if task == FieldTask::Manure {
        return false;
    }
    ctx.land
        .field(field)
        .and_then(|f| {
            let crop = ctx.catalog.crops.get(usize::from(f.crop))?;
            Some(f.task(crop, ctx.now.day_index()) != Some(task))
        })
        .unwrap_or(true)
}

/// Whether new ground weighed at `site` has been built on since. No plot lay on it then
/// ([`farm::find_site`]), but a home begun earlier in the same part may: its ground was found
/// without a look at what the part's other options would take.
fn built_on(plots: &[Plot], site: Site) -> bool {
    plots.iter().any(|p| p.rect.near(&site.rect, 0))
}

/// One option's share of a part (ADR-0032 §2): its index among the part's options, the whole
/// repetitions it is lived, and the shortened repetition lived after them, if any.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Share {
    /// The option, an index into the part's candidates.
    i: usize,
    /// Whole repetitions.
    whole: u32,
    /// The last repetition shortened to the fraction of one the share holds (plan §9, "The
    /// household day lives the fraction of a repetition"): the minutes of its last work step,
    /// and the minutes it lasts with its walks.
    part: Option<(u32, f64)>,
}

/// The minutes of option `c`'s last work step in a repetition shortened to last `minutes` with
/// its walks (the walks reckoned as [`option_minutes`] reckons them), if one is lived: as a
/// Detailed session fits the light left (`decide.rs`'s `room`), its work is at least the
/// activity's shortest session and never cut to nothing. An option lived once a day, or with a
/// wait, is never shortened.
fn shortened(ctx: &Ctx, c: &decide::Candidate, minutes: f64, home: (f32, f32)) -> Option<u32> {
    if once(ctx, c) || c.steps.iter().any(|s| matches!(s, Step::Wait { .. })) {
        return None;
    }
    let def = ctx.catalog.activities.get(usize::from(c.scored.def))?;
    let last = c.steps.iter().rev().find_map(|s| match s {
        Step::Work { minutes } => Some(*minutes),
        _ => None,
    })?;
    let full = work_minutes(c);
    let walks = (option_minutes(ctx, c, home) - f64::from(full)).max(0.0);
    let work = (minutes - walks).round();
    if work < f64::from(def.min_minutes.max(1)) || work >= f64::from(full) {
        return None;
    }
    let cut = full - work as u32;
    (last > cut).then(|| last - cut)
}

/// How many times each option of a part is wanted in its `waking` minutes (ADR-0032 §2): chosen with
/// probability `probs`, it lasts `lengths` minutes, so `waking · p / Σ p·T` times. One wanted more
/// often than its `caps` is had that often, and the minutes it leaves are the others', by their own
/// probabilities: once it is had it is no option, as in a Detailed day's later decisions, so an hour's
/// trying much wanted takes an hour of a half-day and not all of it. `None` where nothing takes any
/// time.
pub(super) fn wanted(
    probs: &[f64],
    lengths: &[f64],
    caps: &[f64],
    waking: f64,
) -> Option<Vec<f64>> {
    let mut want: Vec<Option<f64>> = vec![None; probs.len()];
    let mut left = waking;
    loop {
        let open = || (0..probs.len()).filter(|&k| want[k].is_none());
        let per: f64 = open().map(|k| probs[k] * lengths[k]).sum();
        if per <= 0.0 {
            break;
        }
        let share = |k: usize| left * probs[k] / per;
        // Together they take less than what is left, as each takes less than its share.
        let had: Vec<usize> = open().filter(|&k| share(k) > caps[k]).collect();
        if had.is_empty() {
            let shares: Vec<(usize, f64)> = open().map(|k| (k, share(k))).collect();
            for (k, n) in shares {
                want[k] = Some(n);
            }
            break;
        }
        for k in had {
            want[k] = Some(caps[k]);
            left -= caps[k] * lengths[k];
        }
    }
    want.iter()
        .any(Option::is_some)
        .then(|| want.into_iter().map(|n| n.unwrap_or(0.0)).collect())
}

/// The whole repetitions of each option of a part (ADR-0032 §2): `want` lived each, at most `cap`,
/// rounded by largest remainder, ties to the earlier option, the total to the nearest whole; then
/// an option whose fraction is `shortened` is lived its whole repetitions only (the fraction as a
/// shortened one). Every other option's count is what it was before any fraction was lived: an
/// option's fraction lived does not take a repetition from, or give one to, another (plan §9,
/// "The household day lives the fraction of a repetition", probe of 2026-12-17).
fn whole_counts(want: &[f64], cap: &[f64], shortened: &[bool]) -> Vec<u32> {
    let mut counts: Vec<u32> = want.iter().map(|w| w.floor() as u32).collect();
    let total = want.iter().sum::<f64>().round() as u32;
    let mut order: Vec<usize> = (0..want.len()).collect();
    order.sort_by(|&a, &b| {
        let (ra, rb) = (want[a] - want[a].floor(), want[b] - want[b].floor());
        rb.total_cmp(&ra).then(a.cmp(&b))
    });
    let mut left = total.saturating_sub(counts.iter().sum());
    for k in order {
        if left == 0 {
            break;
        }
        if f64::from(counts[k]) + 1.0 <= cap[k] {
            counts[k] += 1;
            left -= 1;
        }
    }
    for (k, &cut) in shortened.iter().enumerate() {
        if cut {
            counts[k] = want[k].floor() as u32;
        }
    }
    counts
}

/// The options of a part that its hours are shared among: those of the [`SHARED`] behaviours,
/// but for a session of trying where they have `tried` already today.
fn shared_options(ctx: &Ctx, plan: &Planned, tried: bool) -> Vec<usize> {
    // Options moved by a boat or a cart wait for the journeys they make (slice DH lists them); a
    // ride on a line's train is lived in the block (M10b slice DX, fourth part).
    let moved = |c: &decide::Candidate| {
        c.steps.iter().any(|s| {
            matches!(
                s,
                Step::Paddle { .. } | Step::Cross { .. } | Step::Haul { .. } | Step::Handle { .. }
            )
        })
    };
    (0..plan.cands.len())
        .filter(|&i| {
            behavior_of(ctx, &plan.cands[i]).is_some_and(|b| {
                SHARED.contains(&b) && !NOT_TAKEN.contains(&b) && !(tried && b == Behavior::Try)
            }) && !moved(&plan.cands[i])
        })
        .collect()
}

/// How many times a day each option is lived (ADR-0032 §2): each option is chosen with the
/// probability [`decide::choose`] would give it, and lasts its work and its walk there and back,
/// so over `waking` minutes it is chosen `waking · p / Σ p·T` times. Only [`SHARED`] behaviours
/// count, [`ONCE`] at most once, and an option that lays claim to new ground, a home or a
/// workshop once, the time it leaves shared among the rest ([`wanted`]). Who has `tried` already
/// today has no session of trying left to choose, as the gap between them leaves none in a
/// Detailed day: were it counted and then not held, it would crowd out an evening's gathering or
/// poll. Each is lived its whole repetitions, and the fraction of one left as a last repetition
/// shortened to fit it where its work can be ([`shortened`]); every other option's count is
/// rounded by largest remainder as it was before ([`whole_counts`]; plan §9, "The household day
/// lives the fraction of a repetition"). What was wanted and dealt is counted in `dealt`. The
/// options are those of `idx` ([`shared_options`]).
fn shares(
    ctx: &Ctx,
    plan: &Planned,
    waking: f64,
    home: (f32, f32),
    idx: Vec<usize>,
    dealt: &mut Dealt,
) -> Vec<Share> {
    dealt.to_share += waking.max(0.0);
    if idx.is_empty() || waking <= 0.0 {
        return Vec::new();
    }
    let totals: Vec<f32> = idx.iter().map(|&i| plan.cands[i].scored.total).collect();
    let probs = decide::probabilities(&totals, &ctx.params.decision);
    let length = |i: usize| option_minutes(ctx, &plan.cands[i], home);
    let caps: Vec<f64> = idx
        .iter()
        .map(|&i| {
            if once(ctx, &plan.cands[i]) {
                1.0
            } else {
                f64::INFINITY
            }
        })
        .collect();
    let lengths: Vec<f64> = idx.iter().map(|&i| length(i)).collect();
    let Some(want) = wanted(&probs, &lengths, &caps, waking) else {
        return Vec::new();
    };
    // The fraction of a repetition each option wants, lived as a shortened one where it can be.
    let parts: Vec<Option<(u32, f64)>> = idx
        .iter()
        .zip(&want)
        .map(|(&i, w)| {
            let minutes = (w - w.floor()) * length(i);
            shortened(ctx, &plan.cands[i], minutes, home).map(|work| (work, minutes))
        })
        .collect();
    let shortened: Vec<bool> = parts.iter().map(Option::is_some).collect();
    let counts = whole_counts(&want, &caps, &shortened);
    for (k, &i) in idx.iter().enumerate() {
        let b = behavior_of(ctx, &plan.cands[i]);
        if let Some(m) = Behavior::ALL
            .iter()
            .position(|&x| Some(x) == b)
            .and_then(|b| dealt.want_min.get_mut(b))
        {
            *m += want[k] * length(i);
        }
        if let Some(kind) = lays_claim(&plan.cands[i]) {
            dealt.claim(kind, want[k], counts[k]);
        }
    }
    // A gathering and a petition of one evening both sit to its end, so whoever stays through one
    // finds the other over, as in a Detailed day: the less wanted gives way to the other, and its
    // time is spent at home. A poll takes its few minutes and leaves time for either.
    let to_the_end = [Behavior::Attend, Behavior::Petition].map(|b| {
        (0..idx.len()).find(|&k| counts[k] > 0 && behavior_of(ctx, &plan.cands[idx[k]]) == Some(b))
    });
    let less_wanted = match to_the_end {
        [Some(a), Some(p)] => Some(idx[if want[p] > want[a] { a } else { p }]),
        _ => None,
    };
    let gives_way = |i: usize| less_wanted == Some(i);
    idx.into_iter()
        .zip(counts)
        .zip(parts)
        .map(|((i, whole), part)| Share { i, whole, part })
        .filter(|s| s.whole > 0 || s.part.is_some())
        .filter(|s| !gives_way(s.i))
        .collect()
}

/// What a switch of resolution must leave as it found it (ADR-0032 §3): who lives, in which
/// household, which households live where with whom, and who holds every field, building and
/// workshop. Goods are checked by the books ([`unaccounted`]).
#[derive(Clone, Debug, PartialEq)]
pub struct SwitchInvariants {
    /// Every living person and their household, by person.
    pub people: Vec<(PermanentId, PermanentId)>,
    /// Every household, its settlement and its members, by household.
    pub households: Vec<(PermanentId, Option<PermanentId>, Vec<PermanentId>)>,
    /// Every field, the household working it and its holder.
    pub fields: Vec<(PermanentId, PermanentId, Party)>,
    /// Every building and its household.
    pub buildings: Vec<(PermanentId, PermanentId)>,
    /// Every workshop and its owner.
    pub firms: Vec<(PermanentId, PermanentId)>,
}

impl Population {
    /// The settlements now household-resolved.
    pub fn household_resolved(&self) -> &BTreeSet<PermanentId> {
        &self.resolved
    }

    /// Sets the settlements household-resolved; the caller reconciles at a midnight
    /// ([`Self::reconcile_resolutions`]).
    pub fn set_household_resolved(&mut self, settlements: BTreeSet<PermanentId>) {
        self.resolved = settlements;
        self.resolutions_set();
    }

    /// The block person `id`'s household-resolved day puts them in at `at` (ADR-0032 §6), if
    /// they are parked and `at` falls in the day last lived. While a day is spread over the clock
    /// ([`Self::set_days_spread`]), whoever has yet to live it is in yesterday's block.
    pub fn day_block(&self, id: PermanentId, at: SimTime) -> Option<&DayBlock> {
        if at.day_index() != self.day_blocks_day {
            return None;
        }
        let m = at.minutes() - at.day_index() * MINUTES_PER_DAY;
        let parked = self.index.get(&id).is_some_and(|&h| self.parked(h));
        self.day_blocks
            .get(&id)
            .or_else(|| self.day_blocks_before.get(&id))
            .filter(|_| parked)?
            .iter()
            .find(|b| i64::from(b.from) <= m && m < i64::from(b.until))
    }

    /// The household-resolved settlements held Detailed for now (ADR-0032 §1).
    pub fn held_detailed(&self) -> &BTreeSet<PermanentId> {
        &self.held
    }

    /// Whether settlement `s` lives household-resolved now: set so, and not held.
    pub(super) fn resolved_settlement(&self, s: PermanentId) -> bool {
        self.resolved.contains(&s) && !self.held.contains(&s)
    }

    /// Whether person `h` lives in a settlement household-resolved now.
    pub(super) fn resolved_person(&self, h: Handle<Person>) -> bool {
        if self.resolved.is_empty() {
            return false;
        }
        self.people
            .get(h)
            .and_then(|p| self.household(p.household))
            .and_then(|x| x.settlement)
            .is_some_and(|s| self.resolved_settlement(s))
    }

    /// Works out which household-resolved settlements are held Detailed (ADR-0032 §1): any where
    /// a fire burns, and any a band was called from, or set off for, and is not yet home or
    /// dispersed; a band camped by a line or holding a place keeps both held; and the home and
    /// destination of a move under way; and any with a member no walk takes home.
    fn refresh_holds(&mut self, ctx: &Ctx) {
        self.held.clear();
        if self.resolved.is_empty() {
            return;
        }
        for f in &self.fires.list {
            if f.burning()
                && let Some(s) = f.settlement
            {
                self.held.insert(s);
            }
        }
        let mut bands = Vec::new();
        for b in &self.order.bands {
            if matches!(
                b.stage,
                crate::war::BandStage::Called
                    | crate::war::BandStage::Out
                    | crate::war::BandStage::Camped
                    | crate::war::BandStage::Holding
            ) {
                bands.push((b.settlement, b.target));
            }
        }
        for (from, target) in bands {
            self.held.insert(from);
            if let Some(s) = self.household(target).and_then(|x| x.settlement) {
                self.held.insert(s);
            }
        }
        // A move under way holds the home it leaves and the settlement it goes to (ADR-0032 §1
        // as amended 2026-11-28: its residence changes on arrival, not at midnight).
        for s in self.moves_hold() {
            self.held.insert(s);
        }
        // A member standing where no walk takes them home (a ford risen behind them) holds their
        // settlement: parked, they would be set down at home without crossing (the ferry brief
        // §7, found item 4).
        for s in self.across_hold(ctx) {
            self.held.insert(s);
        }
        self.held.retain(|s| self.resolved.contains(s));
    }

    /// The household-resolved settlements not yet held with a member, not parked, who stands
    /// away from home where no walk takes them home today, or who is across the water with the
    /// household's boat.
    fn across_hold(&mut self, ctx: &Ctx) -> Vec<PermanentId> {
        let mut away = Vec::new();
        let mut with_boat = Vec::new();
        for (_, x) in self.households.iter() {
            let Some(s) = x.settlement.filter(|s| self.resolved_settlement(*s)) else {
                continue;
            };
            for m in &x.members {
                let Some(&h) = self.index.get(m) else {
                    continue;
                };
                let Some(p) = self.people.get(h) else {
                    continue;
                };
                let home = (p.pos.0 - x.home.0).abs() < 1.0 && (p.pos.1 - x.home.1).abs() < 1.0;
                // Across the water with the household's boat, or afloat in it, they are away
                // whatever walk there is (the ferry brief §7.7.6).
                if Self::holds_boat_across(ctx, p.id) {
                    with_boat.push(s);
                } else if !home && !self.parked(h) {
                    away.push((s, (x.id, x.settlement, x.home), p.pos));
                }
            }
        }
        let mut out: Vec<PermanentId> = with_boat;
        for (s, (id, settlement, home), pos) in away {
            if out.contains(&s) {
                continue;
            }
            let (key, _) = self.walking_field_of(ctx, (id, settlement, home));
            let supply = Self::supply_point(ctx, home, settlement);
            if self.cut_off_from(ctx, pos, supply, key) {
                out.push(s);
            }
        }
        out
    }

    /// The parked residents of settlement `s`, in id order: whom a Detailed visitor to its hearth
    /// meets while it is household-resolved (ADR-0032 §4).
    pub(super) fn parked_residents(&self, s: PermanentId) -> Vec<PermanentId> {
        let mut out: Vec<PermanentId> = self
            .households_in(s)
            .flat_map(|x| x.members.iter().copied())
            .filter(|&m| self.index.get(&m).is_some_and(|&h| self.parked(h)))
            .collect();
        out.sort_unstable();
        out
    }

    /// Whether person `h` is parked: their activity has no steps and stands at
    /// [`PARKED_STEP`], so nothing is scheduled for them.
    pub(super) fn parked(&self, h: Handle<Person>) -> bool {
        self.people.get(h).is_some_and(is_parked)
    }

    /// Parks person `h` (ADR-0032 §3): what they carry is banked, they stand at home, and their
    /// activity is replaced by one of no steps, so any event of the old one does nothing. Parking
    /// someone already parked changes nothing.
    pub(super) fn park(&mut self, ctx: &mut Ctx, h: Handle<Person>) {
        self.park_where(ctx, h, true);
    }

    /// Parks person `h` as [`Self::park`] does, set down at home if `home`, else left where they
    /// stand (between the repetitions of a household-resolved day's part, whose next walk sets
    /// off from there).
    pub(super) fn park_where(&mut self, ctx: &mut Ctx, h: Handle<Person>, home: bool) {
        if self.parked(h) {
            return;
        }
        let laden = self
            .people
            .get(h)
            .is_some_and(|p| p.carrying.kg > 0.0 || p.carrying.water_l > 0.0);
        if laden {
            self.deposit(ctx, h);
        }
        let Some(at_home) = self
            .people
            .get(h)
            .and_then(|p| self.household(p.household))
            .map(|x| x.home)
        else {
            return;
        };
        let Some(p) = self.people.get_mut(h) else {
            return;
        };
        settle(p, ctx.now, ctx.params);
        p.trip = None;
        if home {
            p.pos = at_home;
        }
        p.act = Activity {
            def: p.act.def,
            target: Target::None,
            steps: Vec::new(),
            step: PARKED_STEP,
            started: ctx.now,
            step_started: ctx.now,
            step_ends: ctx.now,
            version: p.act.version.wrapping_add(1),
            agreed: None,
        };
    }

    /// Brings everyone's execution in line with the resolutions in force (ADR-0032 §3): those
    /// of household-resolved settlements are parked ([`Self::park_resolved`]), then anyone parked
    /// elsewhere takes up their day ([`Self::resume_unresolved`]).
    pub fn reconcile_resolutions(&mut self, ctx: &mut Ctx) {
        self.park_resolved(ctx);
        self.resume_unresolved(ctx);
        self.keep_resolutions_in_day(ctx);
    }

    /// Parks everyone of a household-resolved settlement not yet parked, in person-table order.
    /// It changes nobody, no holding and no good the books do not account for.
    pub fn park_resolved(&mut self, ctx: &mut Ctx) {
        self.refresh_holds(ctx);
        if self.resolved.is_empty() {
            return;
        }
        let handles: Vec<Handle<Person>> = self.people.iter().map(|(h, _)| h).collect();
        for h in handles {
            if self.resolved_person(h) {
                self.park(ctx, h);
            }
        }
    }

    /// Anyone parked outside a household-resolved settlement takes up their day with a first
    /// decision, as founders do, in person-table order.
    pub fn resume_unresolved(&mut self, ctx: &mut Ctx) {
        let handles: Vec<Handle<Person>> = self
            .people
            .iter()
            .filter(|(_, p)| p.act.steps.is_empty() && p.act.step == PARKED_STEP)
            .map(|(h, _)| h)
            .collect();
        for &h in &handles {
            if !self.resolved_person(h) {
                self.decide(ctx, h, 0);
            }
        }
        // With no place left to live its day by household, nothing after this sets aside the views
        // these decisions kept ([`Self::live_household_days`] does where one is), and a save made
        // at this midnight holds none of them.
        if self.resolved.is_empty() && !handles.is_empty() {
            self.forget_views();
        }
    }

    /// The day of each household-resolved settlement, lived at the midnight that begins it
    /// (ADR-0032 §2). Each parked member lives the night asleep to sunrise and is scored there
    /// once, as at their first decision ([`Self::plan_day`]); they eat what the night and the day
    /// before used; the household fetches the water a day uses by the trip its members would
    /// take; and each member's waking hours are shared among what they would choose, each share a
    /// number of the chosen activity's repetitions, taken up and lived at once through its own
    /// steps' effects ([`Self::enact`]). Once someone has laid claim to new ground, a home or a
    /// workshop, the parts of their day not yet lived are weighed again. Company at the hearth is
    /// drawn once a member-day from the settlement's pool of those who keep it. Effects land now,
    /// at midnight.
    ///
    /// It is lived in three parts, so that a day may be spread over the clock (L06): a place is
    /// begun ([`Self::begin_place`]), each of its households lives its day ([`Self::live_household`])
    /// and the place is closed ([`Self::close_place`]). Here they follow each other at once, places
    /// in id order, so at most one is half lived at a time. With days spread
    /// ([`Self::set_days_spread`]) the places are queued instead, and their households live the
    /// day through its minutes ([`Self::live_due_households`]). Last come the far ends of the
    /// day's journeys to other places, where a day has them ([`Self::live_journeys`]).
    pub fn live_household_days(&mut self, ctx: &mut Ctx) {
        let today = ctx.now.day_index();
        if self.days_spread && self.day_blocks_day == today - 1 {
            std::mem::swap(&mut self.day_blocks, &mut self.day_blocks_before);
        } else {
            self.day_blocks_before.clear();
        }
        self.day_blocks.clear();
        self.day_blocks_day = today;
        self.day_queue = None;
        self.begin_journeys();
        if self.resolved.is_empty() {
            self.end_journeys();
            return;
        }
        // The views kept at this midnight by those who decided already (a place brought back) are
        // set aside before any day is lived, as midnight's day of work set aside the day before's
        // (ADR-0011 §4), and each household's own once it has lived its day: a save made at this
        // midnight never holds them, so the world it came from must not either (plan §8 36,
        // thirty-third).
        self.forget_views();
        let settlements: Vec<PermanentId> = self
            .resolved
            .iter()
            .copied()
            .filter(|s| !self.held.contains(s))
            .collect();
        if self.days_spread {
            self.queue_day(ctx, &settlements);
            return;
        }
        let day = DayLived::begun(ctx);
        for s in settlements {
            let mut place = PlaceDay::default();
            for id in self.begin_place(ctx, s) {
                self.live_household(ctx, &day, id, &mut place);
            }
            self.close_place(ctx, place);
        }
        self.live_journeys(ctx, None);
        self.end_journeys();
    }

    /// Begins the household-resolved day of settlement `s`: its households, in the order they are
    /// to live it.
    fn begin_place(&mut self, ctx: &Ctx, s: PermanentId) -> Vec<PermanentId> {
        let households = self.households_in(s).map(|x| x.id).collect();
        self.index_buildings(ctx.land);
        laps::lap("household days: beginning a place");
        households
    }

    /// Household `id` lives its household-resolved day `day` ([`Self::live_household_days`]), its
    /// members one after another and then its water. What its place's close needs of it goes into
    /// `place`. The clock stands at the day's midnight, which its draws and dates are read from. A
    /// household gone since its place was begun lives nothing.
    ///
    /// [`Self::resolving`] holds only while it lives: between two households nobody else's work is
    /// taken for a household-resolved day's.
    pub(super) fn live_household(
        &mut self,
        ctx: &mut Ctx,
        day: &DayLived,
        id: PermanentId,
        place: &mut PlaceDay,
    ) {
        let params = ctx.params;
        let DayLived {
            midnight,
            sun,
            sunrise,
            wake,
            sleep_par,
            sleep_def,
            eat_def,
        } = *day;
        let PlaceDay { company, relating } = place;
        let minute = |m: i64| m.clamp(0, MINUTES_PER_DAY) as u16;
        let Some(hh) = self.household(id).cloned() else {
            return;
        };
        self.resolving = true;
        let mut water_cand: Option<(Handle<Person>, decide::Candidate)> = None;
        // Whether one of them has gone to buy in another place today (slice B12).
        let mut fetched = false;
        for &m in &hh.members {
            let Some(&h) = self.index.get(&m) else {
                continue;
            };
            if !self.parked(h) {
                continue;
            }
            // Of a day spread over the clock, whoever was parked or born since its midnight has
            // lived by the minute until then, and does not live that part twice.
            let since = self.living_at.is_some()
                && self.people.get(h).is_some_and(|p| p.needs_at > midnight);
            if since {
                continue;
            }
            // The night, asleep to sunrise, among the household as a night's sleep is
            // (the day before was settled at its own company, set when it was lived).
            // They wake with the sleep pressure the night leaves, as a Detailed sleeper
            // does: asleep it falls by its time constant, never to nought, and the
            // morning's weighing prices hard work's effort by it (plan §9, "The household
            // day dug ditches by a morning of no effort"). They turn in when, by that
            // pressure risen awake, the content's sleep gate opens for them, and the
            // night runs from then to sunrise (plan §9, "The household day turns in at
            // the content's bedtime").
            let mut turn_in = MINUTES_PER_DAY;
            if let Some(p) = self.people.get_mut(h) {
                settle(p, midnight, params);
                p.asleep = true;
                p.company = params.social.household_quality as f32;
                p.burn_kcal_min = burn_rate(p, midnight, params, sleep_par);
                settle(p, wake, params);
                p.asleep = false;
                let woke = wake.minutes() - midnight.minutes();
                turn_in = turn_in_minute(&params.sleep, f64::from(p.sleep_pressure), woke, sun);
            }
            let sleep_min = night_minutes(&params.sleep, sun, turn_in);
            laps::lap("household days: settling and night");
            let plan = self.plan_day(ctx, h, wake);
            // The afternoon is weighed as it stands at midday, the evening an hour after
            // sunset, in the dark (ADR-0032 §2, amended): what they weigh changes nobody's
            // needs.
            let noon = (sun.0 + sun.1) / 2;
            let afternoon = self.plan_evening(ctx, h, midnight.plus_minutes(noon));
            let evening = self.plan_evening(ctx, h, midnight.plus_minutes(evening_weighed(sun)));
            laps::lap(WEIGHING);
            self.eat(ctx, h, id);
            let Some(plan) = plan else {
                continue;
            };
            let meals = 3.0 * f64::from(plan.meal_min);
            // Daylight less the meals is the morning's to share; turning in less sunset the
            // evening's.
            let daylight = ((sun.1 - sun.0) as f64 - meals).max(0.0);
            let evening_min = (MINUTES_PER_DAY as f64 - sleep_min - meals - daylight).max(0.0);
            if water_cand.is_none()
                && let Some(c) = plan
                    .cands
                    .iter()
                    .find(|c| behavior_of(ctx, c) == Some(Behavior::FetchWater))
            {
                water_cand = Some((h, c.clone()));
            }
            // The night and the meals, as time use counts them (the shares fill the rest).
            self.count_time(Behavior::Sleep, sleep_min);
            self.count_time(Behavior::Eat, meals);
            // The day's energy: each block at its activity's level, rest for the rest.
            let rest_par = ctx
                .catalog
                .activities
                .iter()
                .find(|a| a.behavior == Behavior::Rest)
                .map_or(NEEDS_DAY_PAR, |a| a.par);
            let (mut par_minutes, mut active) = (0.0, 0.0);
            let (mut away, mut at_hearth) = (0.0, 0.0);
            // Each half of the daylight is weighed at its start, the evening in the dark.
            // Each part ends at home, for a meal or the night.
            let dark = evening_weighed(sun);
            let parts = [
                Some((&plan, daylight / 2.0, sunrise, noon, eat_def, sunrise)),
                afternoon
                    .as_ref()
                    .map(|a| (a, daylight / 2.0, noon, sun.1, eat_def, noon)),
                evening
                    .as_ref()
                    .map(|e| (e, evening_min, sun.1, turn_in, sleep_def, dark)),
            ];
            // One journey a day at most, and where it runs on past its part, the minutes still to
            // come out of the parts after it and the minute of the day it is over (slice B12).
            let mut room: f64 = parts.iter().flatten().map(|p| p.1).sum();
            let (mut set_out, mut owed, mut back) = (false, 0.0, 0i64);
            // Whether they have laid a claim today.
            let mut laid = false;
            // What the observer is shown: the night to sunrise, each part's blocks laid
            // end to end from its start, a meal at home in what is left of it, and the
            // night from turning in.
            let night = |from: i64, until: i64| DayBlock {
                from: minute(from),
                until: minute(until),
                def: sleep_def,
                at: hh.home,
                asleep: true,
            };
            let mut blocks = vec![night(0, sunrise)];
            // Their own part of the place's company, and whether any of it was at
            // something that sits there.
            let (own_company, mut came) = (company.len(), false);
            self.enacted_works = Some(0);
            for (which, (part, minutes_to_share, from, to, home_def, weighed_at)) in
                parts.into_iter().flatten().enumerate()
            {
                let left_today = room;
                room -= minutes_to_share;
                let running_on = f64::min(owed, minutes_to_share);
                owed -= running_on;
                let mut minutes_to_share = minutes_to_share - running_on;
                // The parts were weighed before any of the day was lived. A claim laid
                // since takes the ground they were weighed on: lived as they stand, the
                // afternoon would mark out a second field on the morning's rectangle, two
                // crops from one piece of ground. So they are weighed again at the same
                // minute, as a Detailed member who finishes a session decides again, from
                // the home the claim may have moved.
                let again;
                let here;
                let (part, hh) = if laid {
                    laps::lap(LIVING);
                    again = self.plan_evening(ctx, h, midnight.plus_minutes(weighed_at));
                    laps::lap(WEIGHING);
                    here = self.household(id).cloned();
                    match (again.as_ref(), here.as_ref()) {
                        (Some(part), Some(here)) => (part, here),
                        _ => continue,
                    }
                } else {
                    (part, &hh)
                };
                let mut t = from.max(back);
                // Minutes of blocks whose task was done before they were all lived
                // (ADR-0032 §2): they go to the part's next block, as many whole
                // repetitions of it as they hold, and what is left at the part's end
                // to rest at home.
                let mut spare = 0.0;
                // The day's parts are weighed before any of it is lived, so more than one
                // may offer a session of trying: the first is had.
                let tried = self.people.get(h).and_then(|p| p.tried) == Some(midnight);
                let options = shared_options(ctx, part, tried);
                if !set_out {
                    let part = journeys::Part {
                        plan: part,
                        shared: &options,
                        which: which as u64,
                        minutes: minutes_to_share,
                        room: left_today,
                        fetched,
                    };
                    if let Some(trip) = self.set_out(ctx, h, hh, &part) {
                        set_out = true;
                        fetched |= trip.fetches;
                        let takes = f64::from(trip.takes);
                        let of_this_part = takes.min(minutes_to_share);
                        minutes_to_share -= of_this_part;
                        owed = takes - of_this_part;
                        back = t + i64::from(trip.takes);
                        blocks.push(DayBlock {
                            from: minute(t),
                            until: minute(back),
                            def: trip.activity,
                            at: trip.at,
                            asleep: false,
                        });
                        t = back;
                        // The walk is priced as a walk, which the shares' short ones are not: it is
                        // hours. Away from company for all of it, but for what they find there,
                        // which is added once it is lived.
                        let walk = f64::from(trip.walk);
                        let work_par = ctx
                            .catalog
                            .activities
                            .get(usize::from(trip.activity))
                            .map_or(rest_par, |a| a.par);
                        par_minutes += params.energy.walk_par * walk + work_par * (takes - walk);
                        active += takes;
                        away += takes;
                    }
                }
                let shared = shares(
                    ctx,
                    part,
                    minutes_to_share,
                    hh.home,
                    options,
                    &mut self.dealt,
                );
                for share in shared {
                    let cand = &part.cands[share.i];
                    let one = option_minutes(ctx, cand, hh.home);
                    let more = if once(ctx, cand) {
                        0
                    } else {
                        (spare / one).floor() as u32
                    };
                    spare -= one * f64::from(more);
                    let planned = share.whole + more;
                    let start = t;
                    // Each repetition is enacted now, unless what it does is done, its
                    // making's dark minutes counted over when it would have been worked
                    // in the day: within its part, as its block is, so an afternoon's
                    // making that its shares round past sunset, or an evening's that
                    // they round past turning in, burns no lamp the observer is not
                    // shown. The whole repetitions come first, then the shortened one.
                    let whole = one * f64::from(planned);
                    let each = whole / f64::from(planned.max(1));
                    let (cut, cut_lasts) = share.part.unzip();
                    let cut_lasts = cut_lasts.unwrap_or(0.0);
                    let reps_of = planned + u32::from(cut.is_some());
                    let offset = |n: u32| {
                        if n <= planned {
                            each * f64::from(n)
                        } else {
                            whole + cut_lasts
                        }
                    };
                    let (mut reps, mut worked) = (0, 0);
                    let at = |n: u32| (start + offset(n).round() as i64).min(to);
                    // A field's task done before the block's repetitions are all lived
                    // (by an earlier one, or a member lived before) leaves the member to
                    // weigh again, as a Detailed member who finishes a field decides
                    // again: the rest go to the same task on the household's next field
                    // that needs it, in the block's time, and only with none to the
                    // part's next block (ADR-0032 §2, amended 2026-12-23; plan §9, "The
                    // household day's field block goes on"). Each run of repetitions on
                    // one field, from which repetition and where it is worked.
                    let mut doing = cand.clone();
                    let mut runs: Vec<(u32, (f32, f32))> = vec![(0, work_place(cand, hh.home))];
                    // The block's minutes from repetition `k` on, and minutes a trip to a
                    // mill was shorter than its repetition.
                    let rest = |k: u32| {
                        if k < planned {
                            each * f64::from(planned - k) + cut_lasts
                        } else {
                            cut_lasts
                        }
                    };
                    let mut unlived = 0u32;
                    for k in 0..reps_of {
                        // New ground a home was begun on since it was weighed is not
                        // marked out: the parts after this one weigh it afresh.
                        let taken = doing.scored.target == Target::NewField
                            && part.site.is_some_and(|s| built_on(&ctx.land.plots, s));
                        if taken || task_done(ctx, &doing) {
                            let when = midnight.plus_minutes(at(k));
                            let Some(next) = self.next_field(ctx, h, &doing, when) else {
                                spare += rest(k);
                                break;
                            };
                            let place = work_place(&next, hh.home);
                            match runs.last_mut() {
                                Some(run) if run.0 == k => run.1 = place,
                                _ => runs.push((k, place)),
                            }
                            doing = next;
                        }
                        // Grain goes to a neighbour's mill only while its household still
                        // wants flour and the wheel's day still holds some, and for no
                        // longer than that (slice B29).
                        let grinding = self.mill_minutes(ctx, h, &doing);
                        if grinding == Some(0) {
                            spare += rest(k);
                            break;
                        }
                        // Work done at home is walked home to first from wherever the
                        // last repetition left them, as a Detailed day's next activity
                        // is.
                        if work_place(&doing, hh.home) == hh.home {
                            away += self.walk_home(ctx, h, doing.scored.def);
                        }
                        self.enact_span = Some((
                            midnight.plus_minutes(at(k)),
                            midnight.plus_minutes(at(k + 1)),
                        ));
                        // A shortened last repetition on another field works no longer
                        // than that field's session.
                        let work = if k < planned {
                            None
                        } else {
                            cut.map(|m| m.min(work_minutes(&doing)))
                        };
                        let work = grinding.map_or(work, |left| {
                            let full = work.unwrap_or_else(|| work_minutes(&doing));
                            unlived += full.saturating_sub(left);
                            Some(full.min(left))
                        });
                        let fields = ctx.land.fields.len();
                        self.enact(ctx, h, &doing, part.site, hh, work, true);
                        self.dealt.laid += u32::from(ctx.land.fields.len() > fields);
                        // As in a Detailed day, the household sees its options afresh.
                        if lays_claim(&doing).is_some() {
                            laid = true;
                            self.changed(id);
                        }
                        reps += 1;
                        worked += work.unwrap_or_else(|| work_minutes(&doing));
                    }
                    self.enact_span = None;
                    if reps == 0 {
                        continue;
                    }
                    let lasts = if reps == planned {
                        whole
                    } else if reps > planned {
                        whole + cut_lasts
                    } else {
                        each * f64::from(reps)
                    } - f64::from(unlived);
                    spare += f64::from(unlived);
                    self.dealt.lived += lasts;
                    let end = (t + lasts.round() as i64).min(to);
                    if end > t {
                        // A block for each field its repetitions were lived on.
                        for (j, &(k, place)) in runs.iter().enumerate() {
                            let from = if j == 0 { t } else { at(k).min(end) };
                            let until = runs.get(j + 1).map_or(end, |r| at(r.0).min(end));
                            if until > from {
                                blocks.push(DayBlock {
                                    from: minute(from),
                                    until: minute(until),
                                    def: cand.scored.def,
                                    at: place,
                                    asleep: false,
                                });
                            }
                        }
                        t = end;
                    }
                    let minutes = f64::from(worked);
                    let par = ctx
                        .catalog
                        .activities
                        .get(usize::from(cand.scored.def))
                        .map_or(rest_par, |a| a.par);
                    par_minutes += par * minutes;
                    active += minutes;
                    // Walks are kept alone, as a walk's step keeps them.
                    away += (lasts - minutes).max(0.0);
                    match behavior_of(ctx, cand).and_then(kept_among) {
                        Some(true) => at_hearth += minutes,
                        Some(false) => {}
                        None => away += minutes,
                    }
                    // Sitting at the hearth, or come to a gathering, a poll or a petition
                    // there: each is company, as an arrival there is in a Detailed day.
                    if behavior_of(ctx, cand).and_then(kept_among) == Some(true) {
                        let minutes = worked;
                        let session = ctx
                            .catalog
                            .activities
                            .get(usize::from(cand.scored.def))
                            .map_or(minutes, |a| a.min_minutes.max(1));
                        company.push((m, minutes, (minutes / session.max(1)).max(1)));
                        came |= behavior_of(ctx, cand) != Some(Behavior::Socialize);
                    }
                }
                // Home for the meal or the night from wherever the part's last block left
                // them, as a Detailed day's next activity walks home first.
                away += self.walk_home(ctx, h, home_def);
                if t < to {
                    blocks.push(DayBlock {
                        from: minute(t),
                        until: minute(to),
                        def: eat_def,
                        at: hh.home,
                        asleep: false,
                    });
                }
            }
            // Whoever came to a gathering, a poll or a petition and sat at the hearth
            // besides keeps one company for all of it: apart, each block would draw it by
            // the same key, and the second would meet the first's people over again.
            if came {
                let (minutes, sessions) = company[own_company..]
                    .iter()
                    .fold((0, 0), |sum, c| (sum.0 + c.1, sum.1 + c.2));
                company.truncate(own_company);
                company.push((m, minutes, sessions));
            }
            self.enacted_works = None;
            // They sleep where home is now: a first home begun today has moved it.
            let bed = self.household(id).map_or(hh.home, |x| x.home);
            blocks.push(DayBlock {
                at: bed,
                ..night(turn_in, MINUTES_PER_DAY)
            });
            self.day_blocks.insert(m, blocks);
            relating.push((m, away, at_hearth, (MINUTES_PER_DAY - sunrise) as f64));
            let awake = (MINUTES_PER_DAY - sunrise).max(1) as f64;
            let day_par = (par_minutes + (awake - active).max(0.0) * rest_par) / awake.max(active);
            if let Some(p) = self.people.get_mut(h) {
                p.burn_kcal_min = burn_rate(p, wake, params, day_par);
            }
            laps::lap(LIVING);
        }
        // Water the household uses in a day, by the trip a member would make for it.
        if let Some((h, mut cand)) = water_cand {
            let who = self.people.get(h).map(|p| p.id);
            // The fetcher's day was priced when it was lived (each block at its
            // activity's level, ADR-0032 §2); the trips' steps, lived through as a
            // Detailed step is, leave the idle level a step's end sets, which would burn
            // the whole day at it. The day's level is put back after them (plan §9, "The
            // household day's water fetcher keeps the day's energy level").
            let day_rate = self.people.get(h).map(|p| p.burn_kcal_min);
            self.enacted_works = Some(WATER_WORKS);
            for _ in 0..MAX_WATER_TRIPS {
                let short = self.household(id).map_or(0.0, |x| {
                    let day = x.members.len().max(1) as f64 * x.water_use(&params.household);
                    day - x.water_at_time(midnight, day)
                });
                if short <= 0.0 {
                    break;
                }
                // Each trip asks, as one set off would, whether the spring it goes to has
                // a load left (§9, "A spring counts the loads promised as well as
                // drawn"): once it has none, the trip is planned again from first light
                // and goes where the household's people would go now (the river or lake,
                // another spring, a well), or, with nowhere, no more are made.
                if self.spring_spent(ctx, cand.scored.target, who) {
                    let again = self.plan_evening(ctx, h, wake).and_then(|p| {
                        p.cands
                            .into_iter()
                            .find(|c| behavior_of(ctx, c) == Some(Behavior::FetchWater))
                    });
                    match again {
                        Some(c) if !self.spring_spent(ctx, c.scored.target, who) => {
                            cand = c;
                        }
                        _ => break,
                    }
                }
                self.enact(ctx, h, &cand, None, &hh, None, false);
            }
            self.enacted_works = None;
            if let (Some(rate), Some(p)) = (day_rate, self.people.get_mut(h)) {
                p.burn_kcal_min = rate;
            }
        }
        // The common work its members gave is paid for now, before the next household lives: left
        // to the next event, as it was, it was lost to a save made at this midnight.
        self.pay_for_work_given(ctx);
        // The view its weighings kept (ADR-0032's serial amendment) goes with its day: kept, it
        // was read by the household's first Detailed decision, if it moved into a Detailed place.
        self.views.remove(&id);
        self.resolving = false;
        laps::lap("household days: the household's water");
    }

    /// Closes a settlement's household-resolved day once its households have lived theirs, from
    /// what they left in `place`: its crews' machines run, those who worked beside a knower learn,
    /// and the company it kept is met.
    pub(super) fn close_place(&mut self, ctx: &mut Ctx, place: PlaceDay) {
        let PlaceDay { company, relating } = place;
        self.resolving = true;
        // The works' machines whose crews came today run (M10a slice DT).
        self.run_held_crews(ctx);
        // Those who worked beside a knower of their household learn by the hours both gave
        // (M10c slice EB).
        self.credit_alongside(ctx);
        // Company at the hearth: each who kept it meets those of the pool (ADR-0032 §2).
        let mut pool: Vec<PermanentId> = company.iter().map(|c| c.0).collect();
        pool.sort_unstable();
        pool.dedup();
        for (me, minutes, sessions) in company {
            self.keep_company(ctx, me, &pool, minutes, sessions);
        }
        // Relatedness eases toward the company the day kept (research 04-01 §2.3), as each
        // step's company would have it in a Detailed day: the hearth's for its hours, with
        // the day's pool there; the household's at home, at meals, for hours no block took
        // and for the night's start; none away or walking. Set once the day is lived, it is
        // settled from waking to the next midnight.
        let social = &ctx.params.social;
        let hearth_q =
            (social.quality_per_companion * pool.len().saturating_sub(1) as f64).min(1.0);
        for (who, away, at_hearth, span) in relating {
            let away = away.min(span);
            let at_hearth = at_hearth.min(span - away);
            let home = span - away - at_hearth;
            if let Some(p) = self.person_mut_by_id(who) {
                p.company = ((social.household_quality * home + hearth_q * at_hearth)
                    / span.max(1.0)) as f32;
            }
        }
        self.resolving = false;
        laps::lap("household days: closing a place");
    }

    /// Person `h` scored as they would stand at `at`, in the evening, with their needs then put
    /// back as they were: the evening's weighing changes nothing it only weighs.
    fn plan_evening(&mut self, ctx: &mut Ctx, h: Handle<Person>, at: SimTime) -> Option<Planned> {
        let kept = self.people.get(h).map(|p| {
            (
                p.energy_kcal,
                p.sleep_pressure,
                p.relatedness,
                p.needs_at,
                p.asleep,
            )
        })?;
        let plan = self.plan_day(ctx, h, at);
        if let Some(p) = self.people.get_mut(h) {
            (
                p.energy_kcal,
                p.sleep_pressure,
                p.relatedness,
                p.needs_at,
                p.asleep,
            ) = kept;
        }
        plan
    }

    /// The minute today that `person`'s evening is weighed at if they live it by household, and
    /// the options that weighing finds them, each with its minutes of work: for tests.
    #[doc(hidden)]
    pub fn evening_options_for_tests(
        &mut self,
        ctx: &mut Ctx,
        person: PermanentId,
    ) -> Option<(i64, Vec<(Behavior, u32)>)> {
        let &h = self.index.get(&person)?;
        let day = ctx.now.day_index();
        let doy = civ_land::day_of_year(day);
        let at = evening_weighed(needs::daylight(ctx.params.latitude_deg, doy));
        let midnight = SimTime::from_minutes(day * MINUTES_PER_DAY);
        let plan = self.plan_evening(ctx, h, midnight.plus_minutes(at))?;
        let options = plan
            .cands
            .iter()
            .filter_map(|c| Some((behavior_of(ctx, c)?, work_minutes(c))))
            .collect();
        Some((at, options))
    }

    /// The same field work as `done`, whose field's task is done, on the household's next field
    /// that needs it, as person `h` would weigh it again at `at` (a Detailed member who finishes
    /// a field decides again); `None` if no field needs it.
    fn next_field(
        &mut self,
        ctx: &mut Ctx,
        h: Handle<Person>,
        done: &decide::Candidate,
        at: SimTime,
    ) -> Option<decide::Candidate> {
        laps::lap(LIVING);
        let again = self.plan_evening(ctx, h, at);
        laps::lap(WEIGHING);
        again?.cands.into_iter().find(|c| {
            c.scored.def == done.scored.def
                && matches!(c.scored.target, Target::Field(_))
                && !task_done(ctx, c)
        })
    }

    /// Minutes of `b` counted in time use, as an event-driven day counts them at a step's end.
    fn count_time(&mut self, b: Behavior, minutes: f64) {
        if let Some(i) = Behavior::ALL.iter().position(|&x| x == b)
            && let Some(m) = self.time_use.work.get_mut(i)
        {
            *m += minutes;
        }
    }

    /// Person `h` scored as at their first decision of the day at `wake` (ADR-0032 §2): what
    /// [`Self::decide`] would weigh, with nothing chosen, drawn or begun.
    fn plan_day(&mut self, ctx: &mut Ctx, h: Handle<Person>, wake: SimTime) -> Option<Planned> {
        let at = ctx.now;
        ctx.now = wake;
        self.planning = true;
        self.decide(ctx, h, 0);
        self.planning = false;
        ctx.now = at;
        self.planned.take()
    }

    /// Person `h`, parked away from home between the blocks of a household-resolved day, walks
    /// home, the walk counted as activity `def`'s, as a Detailed day's next activity at home walks
    /// there first (`decide.rs`'s `walk_home_first`; plan §9, "The household day lives the
    /// fraction of a repetition"). With no way home they are set down there, as parking sets
    /// them. Parked at home after; the minutes walked.
    fn walk_home(&mut self, ctx: &mut Ctx, h: Handle<Person>, def: u16) -> f64 {
        let Some((pos, home)) = self.people.get(h).and_then(|p| {
            let x = self.household(p.household)?;
            Some((p.pos, x.home))
        }) else {
            return 0.0;
        };
        if (pos.0 - home.0).abs() < 1.0 && (pos.1 - home.1).abs() < 1.0 {
            return 0.0;
        }
        let Some(p) = self.people.get_mut(h) else {
            return 0.0;
        };
        p.act = Activity {
            def,
            target: Target::None,
            steps: vec![Step::Walk { to: home }],
            step: 0,
            started: ctx.now,
            step_started: ctx.now,
            step_ends: ctx.now,
            version: p.act.version.wrapping_add(1),
            agreed: None,
        };
        let mut took = 0.0;
        if self.walk_off(ctx, h, home) {
            if let Some(p) = self.people.get_mut(h) {
                let t = (p.act.step_ends.minutes() - ctx.now.minutes()).max(0);
                p.act.step_started = ctx.now.plus_minutes(-t);
                took = t as f64;
            }
            self.end_step(ctx, h);
        }
        self.park_where(ctx, h, true);
        took
    }

    /// Takes up `cand` for person `h` and lives it at once through its steps: walks are walked
    /// along their routes and end where they lead, work has its effect as at a step's end, loads
    /// are banked; the person is parked again after, at home, or where the steps left them if
    /// `stay` (a repetition of a part, whose next walk sets off from there). `work`, if given, is
    /// the minutes of its last work step (a repetition shortened to fit its part).
    #[allow(clippy::too_many_arguments)]
    fn enact(
        &mut self,
        ctx: &mut Ctx,
        h: Handle<Person>,
        cand: &decide::Candidate,
        site: Option<Site>,
        hh: &Household,
        work: Option<u32>,
        stay: bool,
    ) {
        self.take_up(ctx, h, cand, site, hh, work.map(|m| (m, false)), None);
        let Some(version) = self.people.get(h).map(|p| p.act.version) else {
            return;
        };
        let mut i = 0usize;
        loop {
            let Some(p) = self.people.get_mut(h) else {
                return;
            };
            if p.act.version != version {
                break;
            }
            let Some(step) = p.act.steps.get(i).copied() else {
                break;
            };
            p.act.step = i as u8;
            match step {
                // A walk is planned and walked as an event-driven one would be: its route
                // found (cached), the ground and ways along it worn, deposits looked for and the
                // trip counted. Only its end and the bottlenecks on it are not scheduled: it ends
                // here, before anyone could wait.
                Step::Walk { to } => {
                    if !self.walk_off(ctx, h, to) {
                        break;
                    }
                    // The walk took what it was planned to: its step is dated so.
                    if let Some(p) = self.people.get_mut(h) {
                        let took = (p.act.step_ends.minutes() - ctx.now.minutes()).max(0);
                        p.act.step_started = ctx.now.plus_minutes(-took);
                    }
                    self.end_step(ctx, h);
                }
                Step::Work { minutes } => {
                    // The work took its minutes: its step is dated so, as time use and practice
                    // read it.
                    p.act.step_started = ctx.now.plus_minutes(-i64::from(minutes));
                    // Coming to a gathering, a poll or a petition is counted as an arrival there
                    // is (ADR-0032 §2).
                    let me = p.id;
                    match behavior_of(ctx, cand) {
                        Some(Behavior::Attend) => self.attend(ctx, me),
                        Some(Behavior::Poll) => self.cast(ctx, me),
                        Some(Behavior::Petition) => self.join_petition(ctx, me),
                        _ => {}
                    }
                    self.end_step(ctx, h);
                    self.enacted_works = self.enacted_works.map(|n| n + 1);
                }
                Step::Deposit => self.deposit(ctx, h),
                // A ride (M10b slice DX, fourth part) takes its seat and fare on a run of the day's
                // timetable and ends at the line's end; with no train to take, it is left out and
                // the walk after it goes on from where the person stands.
                Step::Ride { to } => {
                    if !self.ride_in_block(ctx, h, to) {
                        if let Some(p) = self.people.get_mut(h) {
                            p.act.steps.remove(i);
                        }
                        continue;
                    }
                }
                Step::Wait { .. }
                | Step::Paddle { .. }
                | Step::Cross { .. }
                | Step::Haul { .. }
                | Step::Handle { .. } => {}
            }
            i += 1;
        }
        self.park_where(ctx, h, !stay);
    }
    /// What a switch of resolution must leave unchanged (ADR-0032 §3).
    pub fn switch_invariants(&self, land: &Land) -> SwitchInvariants {
        let mut people: Vec<_> = self
            .people
            .iter()
            .map(|(_, p)| (p.id, p.household))
            .collect();
        people.sort_unstable();
        let mut households: Vec<_> = self
            .households
            .iter()
            .map(|(_, x)| {
                let mut m = x.members.clone();
                m.sort_unstable();
                (x.id, x.settlement, m)
            })
            .collect();
        households.sort_unstable_by_key(|x| x.0);
        SwitchInvariants {
            people,
            households,
            fields: land
                .fields
                .iter()
                .map(|f| (f.id, f.household, f.holder))
                .collect(),
            buildings: land.buildings.iter().map(|b| (b.id, b.household)).collect(),
            firms: self.firms.iter().map(|f| (f.id, f.owner)).collect(),
        }
    }

    /// Anyone whose execution does not match their settlement's resolution: someone of a
    /// household-resolved settlement who is not parked, or someone parked elsewhere. Empty after
    /// every midnight (ADR-0032 §3).
    pub fn resolution_problems(&self) -> Vec<String> {
        self.people
            .iter()
            .filter_map(|(h, p)| match (self.resolved_person(h), self.parked(h)) {
                (true, false) => Some(format!(
                    "{} lives in a household-resolved settlement but is not parked",
                    p.id.get()
                )),
                (false, true) => Some(format!(
                    "{} is parked outside a household-resolved settlement",
                    p.id.get()
                )),
                _ => None,
            })
            .collect()
    }
}

/// Behaviours a household-resolved day lives apart from the shares: the night, meals and water.
#[cfg(test)]
const APART: [Behavior; 3] = [Behavior::Sleep, Behavior::Eat, Behavior::FetchWater];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_behaviour_is_shared_not_taken_or_lived_apart_and_only_one_of_them() {
        // ADR-0032 §2: each behaviour added names how a household-resolved day takes it.
        for b in Behavior::ALL {
            let n = usize::from(SHARED.contains(&b))
                + usize::from(NOT_TAKEN.contains(&b))
                + usize::from(APART.contains(&b));
            assert_eq!(n, 1, "{b:?} is in {n} of shared, not taken and lived apart");
        }
        for b in ONCE {
            assert!(SHARED.contains(&b), "{b:?} is once a day but not shared");
        }
    }

    #[test]
    fn what_is_had_once_leaves_the_rest_of_the_time_to_the_others() {
        let many = f64::INFINITY;
        // Nothing wanted past its bound: the hours of a run of decisions, as they always were.
        let want = wanted(&[0.5, 0.3, 0.2], &[60.0, 30.0, 90.0], &[many; 3], 360.0).expect("some");
        let per = 0.5 * 60.0 + 0.3 * 30.0 + 0.2 * 90.0;
        for (n, p) in want.iter().zip([0.5, 0.3, 0.2]) {
            assert!((n - 360.0 * p / per).abs() < 1e-12, "{want:?}");
        }
        // An hour chosen eight times in ten and had once: the other five hours are the others',
        // as often each as they are chosen, and none of the time is lost.
        let (probs, lengths) = ([0.8, 0.1, 0.1], [60.0, 30.0, 90.0]);
        let want = wanted(&probs, &lengths, &[1.0, many, many], 360.0).expect("some");
        assert_eq!(want[0], 1.0);
        assert!((want[1] - 2.5).abs() < 1e-12 && (want[2] - 2.5).abs() < 1e-12);
        // What the time it leaves brings to its own bound leaves the rest in its turn.
        let (probs, caps) = ([0.8, 0.15, 0.05], [1.0, 1.0, many]);
        let want = wanted(&probs, &[60.0; 3], &caps, 240.0).expect("some");
        assert_eq!(want[..2], [1.0, 1.0]);
        assert!((want[2] - 2.0).abs() < 1e-12, "{want:?}");
        // With nothing but things had once, the rest is spent at home.
        assert_eq!(wanted(&[1.0], &[60.0], &[1.0], 360.0), Some(vec![1.0]));
        assert_eq!(wanted(&[0.0], &[60.0], &[many], 360.0), None);
    }

    #[test]
    fn a_shared_behaviours_company_is_the_hearths_the_households_or_none_as_a_step_keeps_it() {
        // The company a household-resolved day keeps for a behaviour's work is the company
        // `start_work` gives the step (§9, "The household day keeps no company"): the hearth's
        // for sitting with others and gatherings at it, the household's for work at home, none
        // for work away from both.
        let hearth = [
            Behavior::Socialize,
            Behavior::Attend,
            Behavior::Petition,
            Behavior::Poll,
        ];
        let home = [
            Behavior::Eat,
            Behavior::Rest,
            Behavior::Play,
            Behavior::Make,
            Behavior::Try,
            Behavior::Tend,
            Behavior::Teach,
            Behavior::Write,
            Behavior::Read,
        ];
        for b in SHARED.into_iter().chain(APART) {
            let want = if hearth.contains(&b) {
                Some(true)
            } else if home.contains(&b) {
                Some(false)
            } else {
                None
            };
            assert_eq!(kept_among(b), want, "{b:?}");
        }
        for b in hearth.into_iter().chain(home) {
            assert!(
                SHARED.contains(&b) || APART.contains(&b),
                "{b:?} is lived by a household day"
            );
        }
        assert_eq!(
            kept_among(Behavior::Farm),
            None,
            "a field is away from both"
        );
    }

    /// Plan §9, "The household day lives the fraction of a repetition" (probe of 2026-12-17): an
    /// option whose fraction is lived as a shortened repetition does not change how the others
    /// are rounded. A once-a-day option wanted 0.4 times beside one wanted 1.3 times was taken as
    /// the shares rounded before the fraction was lived (2 of 1.7 repetitions, the 0.4 the larger
    /// remainder), and is taken still when the 0.3 is lived as a shortened repetition.
    #[test]
    fn a_fraction_lived_shortened_leaves_the_other_options_rounded_as_before() {
        let want = [1.3, 0.4];
        let cap = [f64::INFINITY, 1.0];
        assert_eq!(whole_counts(&want, &cap, &[false, false]), vec![1, 1]);
        assert_eq!(whole_counts(&want, &cap, &[true, false]), vec![1, 1]);
        // Three options, the one with the largest remainder shortened: it is no longer rounded up,
        // and its repetition is not handed to another.
        let want = [2.45, 0.35, 0.2];
        let cap = [f64::INFINITY, 1.0, f64::INFINITY];
        assert_eq!(
            whole_counts(&want, &cap, &[false, false, false]),
            vec![3, 0, 0]
        );
        assert_eq!(
            whole_counts(&want, &cap, &[true, false, false]),
            vec![2, 0, 0]
        );
    }

    /// New ground is built on once a plot lies over any of it, not when one lies beside it.
    #[test]
    fn new_ground_is_built_on_when_a_plot_lies_over_it() {
        let id = PermanentId::from_raw(1).expect("not zero");
        let square = |x: i32, side: i32| civ_land::RectCm {
            x,
            y: 0,
            w: side,
            h: side,
        };
        let site = Site {
            rect: square(0, 5_000),
            walk_min: 5.0,
            ground: 1.0,
            clear_h_per_ha: 0.0,
            placeholder: id,
        };
        let plot = |x: i32| Plot {
            id,
            household: id,
            rect: square(x, 800),
            use_: civ_land::PlotUse::Dwelling,
            since: SimTime::from_minutes(0),
            receipt: None,
            allotted: None,
        };
        assert!(!built_on(&[], site));
        assert!(!built_on(&[plot(5_000), plot(-800)], site), "beside it");
        assert!(built_on(&[plot(5_000), plot(4_900)], site));
    }

    /// Claims are counted by how much of one was wanted, so that a small wish lost is not hidden
    /// by a large one given.
    #[test]
    fn claims_wanted_and_dealt_are_counted_by_the_size_of_the_wish() {
        for (want, size) in [
            (0.0, 0),
            (0.32, 0),
            (0.34, 1),
            (0.66, 1),
            (0.67, 2),
            (0.99, 2),
            (1.0, 3),
        ] {
            assert_eq!(wish_size(want), size, "{want}");
        }
        let mut d = Dealt::default();
        assert_eq!(d, Dealt::default());
        d.claim(0, 0.25, 0);
        d.claim(0, 0.25, 0);
        d.claim(0, 0.75, 1);
        d.claim(0, 1.0, 1);
        d.claim(2, 0.5, 1);
        assert_eq!(d.parts, [[2, 0, 1, 1], [0; 4], [0, 1, 0, 0]]);
        assert_eq!(d.wanted[0], [0.5, 0.0, 0.75, 1.0]);
        assert_eq!(d.variance[0], [0.375, 0.0, 0.1875, 0.0]);
        assert_eq!(d.dealt, [[0, 0, 1, 1], [0; 4], [0, 1, 0, 0]]);
        assert_eq!((d.wanted[2][1], d.dealt[2][1]), (0.5, 1));
    }

    fn sleep_params() -> crate::params::SleepParams {
        crate::params::SleepParams {
            tau_awake_h: 18.0,
            tau_asleep_h: 4.0,
            wake_pressure: 0.1,
            min_hours: 6.0,
            max_hours: 10.0,
            nap_min_minutes: 10.0,
            nap_max_minutes: 60.0,
            day_factor: 0.3,
            bedtime_after_sunset_hours: 3.3,
        }
    }

    /// Coverage (backlog E; ADR-0032 §2): a household-resolved night runs from turning in to
    /// sunrise, within the content's sleep range: a winter's long night is cut to the longest
    /// sleep, a summer's short one raised to the shortest, a spring night kept whole. (The turns
    /// in are the old fixed two hours after sunset, now given: plan §9, "The household day turns
    /// in at the content's bedtime".)
    #[test]
    fn a_household_resolved_night_runs_from_turning_in_to_sunrise_in_range() {
        let sleep = sleep_params();
        // Spring: sunrise 06:00, in at 20:00, up at 06:00, ten hours.
        assert_eq!(night_minutes(&sleep, (360, 1080), 1200), 600.0);
        // Winter: sunrise 08:00, in at 18:00, fourteen hours, cut to ten.
        assert_eq!(night_minutes(&sleep, (480, 960), 1080), 600.0);
        // Summer: sunrise 04:00, in at 23:00, five hours, raised to six.
        assert_eq!(night_minutes(&sleep, (240, 1260), 1380), 360.0);
        // In at midnight, up at 04:00, raised to six.
        assert_eq!(night_minutes(&sleep, (240, 1410), MINUTES_PER_DAY), 360.0);
        // Late spring: sunrise 05:00, in at 21:30, seven and a half hours, kept.
        assert_eq!(night_minutes(&sleep, (300, 1170), 1290), 450.0);
    }

    /// Plan §9, "The household day turns in at the content's bedtime": a household-resolved
    /// member turns in at the first minute from sunset that the sleep pressure they woke with,
    /// risen awake, weighted by the circadian gate, reaches the pressure a sleeper wakes at (a
    /// Detailed day's sleep becomes an option there); found by halves, it is the minute a scan
    /// finds. The gate opens over the hour before the content's bedtime, so a later bedtime turns
    /// them in later, and one who wakes more tired turns in no later; one already past the
    /// threshold at sunset turns in at sunset, one never reaching it by midnight at midnight.
    #[test]
    fn a_household_resolved_member_turns_in_when_the_sleep_gate_opens() {
        let scan = |s: &crate::params::SleepParams, waking: f64, wake: i64, sun: (i64, i64)| {
            (sun.1..MINUTES_PER_DAY)
                .find(|&m| {
                    needs::sleep_pressure(s, waking, (m - wake) as f64, false)
                        * needs::circadian(s, m, sun)
                        >= s.wake_pressure
                })
                .unwrap_or(MINUTES_PER_DAY)
        };
        let mut sleep = sleep_params();
        sleep.day_factor = 0.15;
        sleep.wake_pressure = 0.12;
        for sun in [
            (360, 1080),
            (480, 960),
            (240, 1260),
            (240, 1410),
            (300, 1170),
        ] {
            for waking in [0.0, 0.05, 0.12, 0.18, 0.3, 0.6] {
                let at = turn_in_minute(&sleep, waking, sun.0, sun);
                assert_eq!(at, scan(&sleep, waking, sun.0, sun), "{sun:?} {waking}");
                assert!((sun.1..=MINUTES_PER_DAY).contains(&at));
            }
        }
        // Spring, waking at 0.18: the gate opens within the hour before the content's bedtime
        // (3.3 h after sunset), not two hours after sunset.
        let sun = (360, 1080);
        let at = turn_in_minute(&sleep, 0.18, sun.0, sun);
        let bedtime = sun.1 + (sleep.bedtime_after_sunset_hours * 60.0).round() as i64;
        assert!(at > bedtime - 60 && at <= bedtime, "in at {at}");
        assert_ne!(at, sun.1 + 120);
        // A bedtime two hours later turns them in about two hours later.
        let mut later = sleep.clone();
        later.bedtime_after_sunset_hours += 2.0;
        let late = turn_in_minute(&later, 0.18, sun.0, sun);
        assert!(
            late > at + 90 && late <= at + 120,
            "in at {late}, against {at}"
        );
        // More tired on waking, no later.
        assert!(turn_in_minute(&sleep, 0.4, sun.0, sun) <= at);
        // Past the threshold at sunset already: in at sunset.
        let mut weary = sleep.clone();
        weary.day_factor = 1.0;
        assert_eq!(turn_in_minute(&weary, 0.6, sun.0, sun), sun.1);
        // A sunset at 23:30 and a bedtime past midnight: in at midnight, not later.
        assert_eq!(
            turn_in_minute(&sleep, 0.0, 240, (240, 1410)),
            MINUTES_PER_DAY
        );
    }
}
