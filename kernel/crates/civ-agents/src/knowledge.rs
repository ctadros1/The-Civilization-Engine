//! What people know (ADR-0008): what founders bring, and each settlement's record of when it
//! came to know a technique and when it lost one. Knowledge itself is kept by each person
//! ([`crate::person::Know`]); what a settlement knows is derived from its people, never stored.

use civ_core::rng::Rng64;
use civ_core::{PermanentId, SimTime};

use crate::params::{Catalog, GoodDef, GoodUse, KnowledgeParams};
use crate::person::{Know, KnowSource};

/// What happened to a technique in a settlement. Numeric in saves: append only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnowledgeEventKind {
    /// Someone there came to know it while nobody there did: the first time, or again after it
    /// was lost.
    Known(KnowSource),
    /// The last person there who knew it died or left.
    Lost,
}

/// A learner enrolled to learn a technique from someone of another household (M10c slice EB,
/// second part; ADR-0035 §5): who teaches and who learns, the technique (by index), the food the
/// paying household gives for each day's lesson, kcal (none from kin), that household, the day
/// they enrolled and the last day a lesson was had, and paid for if it has a fee (-1 none yet;
/// slice B19). Saved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Enrolment {
    pub teacher: PermanentId,
    pub learner: PermanentId,
    pub technique: u16,
    pub fee_kcal: f32,
    pub payer: PermanentId,
    pub since: i64,
    pub paid: i64,
}

/// A household that found someone to teach a child of its a technique it lacked but could not
/// hold the fee, and the day (M10c slice EB, third part): what a school answers. Kept a year;
/// saved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Untaught {
    pub household: PermanentId,
    pub technique: u16,
    pub day: i64,
}

/// A written record of a technique (M10c slice EC; ADR-0035 §6; research 07-09 §5.1): a carrier
/// of it that is not a person, kept by the household that holds it, with who wrote it and the day,
/// and the building it is kept in, if any (second part), with which it burns. Saved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Record {
    pub id: PermanentId,
    pub technique: u16,
    pub holder: PermanentId,
    pub maker: PermanentId,
    pub made: i64,
    pub building: Option<PermanentId>,
}

/// Minutes someone gave a technique today in sessions, teaching it or studying it (M10c slice
/// EB, second part): credited to the learners at midnight. Saved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Session {
    pub person: PermanentId,
    pub technique: u16,
    pub minutes: f32,
}

/// Adds `minutes` of person `person`'s sessions of technique `technique` to the day's `list`.
pub fn tally(list: &mut Vec<Session>, person: PermanentId, technique: u16, minutes: f32) {
    match list
        .iter_mut()
        .find(|s| s.person == person && s.technique == technique)
    {
        Some(s) => s.minutes += minutes,
        None => list.push(Session {
            person,
            technique,
            minutes,
        }),
    }
}

/// The minutes of person `person`'s sessions of technique `technique` in `list`.
pub fn tallied(list: &[Session], person: PermanentId, technique: u16) -> f32 {
    list.iter()
        .filter(|s| s.person == person && s.technique == technique)
        .map(|s| s.minutes)
        .sum()
}

/// One entry in a settlement's record of a technique (ADR-0008 §2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KnowledgeEvent {
    /// When.
    pub at: SimTime,
    /// Where.
    pub settlement: PermanentId,
    /// The technique, by index in the catalog's techniques.
    pub technique: u16,
    /// Who came to know it, or who knew it last.
    pub person: PermanentId,
    /// What happened.
    pub kind: KnowledgeEventKind,
    /// Another settlement it concerns (M5b slice AR): for its coming to be known, the one its
    /// knower came from; for its loss, one where it is still known that someone left here has
    /// kin or a tie in.
    pub elsewhere: Option<PermanentId>,
}

/// The age from which a founder can know technique `t`: the age at which a child learns it at
/// home ([`upbringing_ages`]), or for a craft not learnt in childhood, the youngest age of the
/// work it gates or adulthood (`grown_at`), whichever is later.
pub fn knowing_age(catalog: &Catalog, t: usize, grown_at: f64) -> Option<f64> {
    if let Some((from, _)) = upbringing_ages(catalog, t, grown_at) {
        return Some(from);
    }
    Some(work_age(catalog, t, grown_at)?.max(grown_at))
}

/// The youngest age of technique `t`'s work; for one that gates no work but a law its sponsor
/// must know (M8c slice CT: laying out by cord and stake), the age of growing up `grown_at`.
fn work_age(catalog: &Catalog, t: usize, grown_at: f64) -> Option<f64> {
    catalog.techniques.get(t)?;
    Some(catalog.work_age(t).unwrap_or(grown_at))
}

/// Years before growing up in which a child learns at home the techniques of work first done
/// later (a tuning value): they have watched it all their childhood.
pub const UPBRINGING_LEAD_YEARS: f64 = 1.0;

/// The ages at which someone learns technique `t` at home (ADR-0008 §4), if it is learnt in
/// upbringing: from the youngest age of its work, or for work first done later than a year
/// before growing up ([`UPBRINGING_LEAD_YEARS`]), from then, until they are grown (`grown_at`).
/// So all of a household's work is learnt at home before anyone leaves it to keep their own.
pub fn upbringing_ages(catalog: &Catalog, t: usize, grown_at: f64) -> Option<(f64, f64)> {
    catalog.techniques.get(t).filter(|d| d.upbringing)?;
    let work = work_age(catalog, t, grown_at)?;
    Some((
        work.min(grown_at - UPBRINGING_LEAD_YEARS).max(0.0),
        grown_at,
    ))
}

/// The pace of finding in a world, in thousandths (slice B06): how many times over the hours
/// people spend toward a find count there. A setting of the world's, chosen by who watches it; 1
/// unless it is set. It changes the odds of a find and nothing else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Pace(u32);

impl Pace {
    /// The pace a world has unless it is set otherwise.
    pub const ONE: Pace = Pace(1_000);
    /// The slowest and the quickest it can be set to.
    pub const LEAST: Pace = Pace(100);
    pub const MOST: Pace = Pace(100_000);

    /// A pace of `thousandths`, if it is one that can be set.
    pub fn new(thousandths: u32) -> Option<Pace> {
        let pace = Pace(thousandths);
        (Pace::LEAST..=Pace::MOST).contains(&pace).then_some(pace)
    }

    /// In thousandths, as saves and the wire hold it.
    pub fn thousandths(self) -> u32 {
        self.0
    }

    /// In words, as a number of times: "1", "2.5", "100".
    pub fn words(self) -> String {
        let s = format!("{:.3}", self.times());
        s.trim_end_matches('0').trim_end_matches('.').to_owned()
    }

    /// The range it can be set in, in words, for one that cannot be: `asked` thousandths.
    pub fn refusal(asked: u32) -> String {
        format!(
            "the pace of finding may be set from {} to {} times, not {}",
            Pace::LEAST.words(),
            Pace::MOST.words(),
            Pace(asked).words()
        )
    }

    /// As a number of times.
    pub fn times(self) -> f64 {
        f64::from(self.0) / f64::from(Pace::ONE.0)
    }
}

impl Default for Pace {
    fn default() -> Pace {
        Pace::ONE
    }
}

/// How many times over every hour spent toward a find counts in a world: the content's
/// `find_scale` (`KnowledgeParams::find_scale`) and the world's own `pace`.
pub fn find_ease(find_scale: f64, pace: Pace) -> f64 {
    find_scale * pace.times()
}

/// The chance that `qualified_h` hours of experiment find a technique whose median find takes
/// `e50_h` qualified hours, where each hour counts `ease` times ([`find_ease`]; ADR-0008 §3;
/// research 07-01 §5.3): 1 − exp(−ln 2 · hours · ease / E50). The hazard is per hour, so splitting
/// the hours changes nothing, and however great the ease a find stays a chance. Whatever draws or
/// tells of a find reads it here or in [`mean_find_h`].
pub fn find_chance(qualified_h: f64, e50_h: f64, ease: f64) -> f64 {
    if !(qualified_h > 0.0 && e50_h > 0.0) {
        return 0.0;
    }
    1.0 - (-std::f64::consts::LN_2 * (qualified_h * ease) / e50_h).exp()
}

/// The qualified hours a find takes on average, by the same hazard: E50 / ln 2 / ease.
pub fn mean_find_h(e50_h: f64, ease: f64) -> f64 {
    e50_h / std::f64::consts::LN_2 / ease
}

/// Food energy, kcal, expected to spoil from a stock of `kcal` that keeps with a half-life of
/// `half_life_days` (0: it keeps), in a household that eats `eaten_per_day` kcal a day and first
/// eats `before_kcal` of foods that spoil sooner (people eat what spoils first). The stock decays
/// while the others are eaten, then is eaten as it decays: with λ = ln 2 / half-life and c the
/// rate, a stock S eaten from at once is gone after ln(1 + λS/c)/λ days, having lost
/// S − (c/λ)·ln(1 + λS/c) (dS/dt = −λS − c).
pub fn expected_spoilage_kcal(
    kcal: f64,
    half_life_days: f64,
    eaten_per_day: f64,
    before_kcal: f64,
) -> f64 {
    if kcal <= 0.0 || half_life_days <= 0.0 {
        return 0.0;
    }
    if eaten_per_day <= 0.0 {
        return kcal;
    }
    let lambda = std::f64::consts::LN_2 / half_life_days;
    let left = kcal * (-lambda * before_kcal.max(0.0) / eaten_per_day).exp();
    let k = eaten_per_day / lambda;
    let eaten = k * (left / k).ln_1p();
    (kcal - eaten).clamp(0.0, kcal)
}

/// Least of a good, kilograms or tools, that counts as holding it for a technique's `needs`.
pub const NEEDS_MIN: f64 = 0.01;

/// How pressing a trouble is that takes `share` of a household's life, 0 to 1, where one below
/// `least` is not felt (`None`) and one of `hard` or more is as pressing as any.
pub fn pressing(share: f64, least: f64, hard: f64) -> Option<f64> {
    (share >= least && share > 0.0)
        .then(|| ((share - least) / (hard - least).max(1e-9)).clamp(0.0, 1.0))
}

/// From `just_felt` to `hardest` as a trouble goes from just felt to as `pressing` as any.
pub fn by_pressing(just_felt: f64, hardest: f64, pressing: f64) -> f64 {
    just_felt + (hardest - just_felt) * pressing
}

/// One of `of`, each as likely, by a draw `pick` in 0 to 1; `None` of nothing.
pub fn one_of<T: Copy>(of: &[T], pick: f64) -> Option<T> {
    // The product may round up to the length itself.
    let at = (pick * of.len() as f64) as usize;
    of.get(at.min(of.len().saturating_sub(1))).copied()
}

/// Which of `weights`, none below 0, a draw `pick` in 0 to 1 falls on, each as likely as its share
/// of them all; each alike where all are 0, as troubles only just felt are; `None` of nothing.
pub fn drawn(weights: &[f64], pick: f64) -> Option<usize> {
    let all: f64 = weights.iter().sum();
    if all <= 0.0 {
        let every: Vec<usize> = (0..weights.len()).collect();
        return one_of(&every, pick);
    }
    let mut left = pick * all;
    for (i, w) in weights.iter().enumerate() {
        left -= w;
        if left < 0.0 {
            return Some(i);
        }
    }
    // By rounding alone: the last that weighs anything.
    weights.iter().rposition(|w| *w > 0.0)
}

/// Whether someone who knows what `knows` says could find technique `t` with the household's
/// `stores` (ADR-0008 §3): one of its routes is wholly known to them (or it needs none), and the
/// goods it needs are at home. Whether they know it already is for the caller.
pub fn could_find(
    catalog: &Catalog,
    t: usize,
    knows: &dyn Fn(usize) -> bool,
    stores: &[f64],
) -> bool {
    let Some(def) = catalog.techniques.get(t) else {
        return false;
    };
    has_route(def, knows) && def.needs.iter().all(|&g| at_home(stores, g))
}

/// Whether one of the routes to technique `def` is wholly known to someone who knows what `knows`
/// says, or it needs none.
pub fn has_route(def: &crate::params::TechniqueDef, knows: &dyn Fn(usize) -> bool) -> bool {
    def.requires.is_empty() || def.requires.iter().any(|r| r.iter().all(|&u| knows(u)))
}

/// Whether there is enough of good `g` in `stores` to try something with.
pub fn at_home(stores: &[f64], g: usize) -> bool {
    stores.get(g).copied().unwrap_or(0.0) >= NEEDS_MIN
}

/// Makings, one after another, by which a handful of a made good is reckoned for a try ([`handful`];
/// a tuning value, NUDGE, slice B30). Bar iron takes three from what the ground gives: its own, the
/// bloom's and the charcoal's. What takes more is tried with only where some of it, or of what it is
/// made of, is at home.
pub const HANDFUL_STEPS: usize = 3;

/// What a handful of a good is reckoned from ([`handful`]): what one household has and knows, or
/// what the reach report says of people who know all they could.
pub trait AtHand {
    /// Some of good `g` is at home, or lies where they can fetch it.
    fn has(&self, g: usize) -> bool;
    /// Someone at home knows technique `t`.
    fn knows(&self, t: usize) -> bool;
    /// Tool `g`, one that stays where it is made, stands ready at home.
    fn stands(&self, g: usize) -> bool;
}

/// Whether those `at` home could come by a handful of good `g` to try something with (slice B30):
/// they have it, or it is made in at most `steps` makings, one after another, whose recipes they
/// know, of things they have and with whatever fixed tool each asks standing there. Without it
/// nobody could try at anything done with a bloom but people who had blooms already, which nobody
/// makes before they are good for something. The handful itself is not made, nor its hours counted,
/// as those of what is fetched for a try are not; and a tool they can carry is thought borrowed.
pub fn handful(catalog: &Catalog, at: &dyn AtHand, g: usize, steps: usize) -> bool {
    if at.has(g) {
        return true;
    }
    // Nobody makes a handful of an engine, a pot or a meal.
    let stuff = matches!(catalog.goods[g].purpose, GoodUse::Material | GoodUse::Fuel);
    if steps == 0 || !stuff {
        return false;
    }
    let fixed = |t: usize| catalog.goods[t].tool.as_ref().is_some_and(|d| d.fixed);
    catalog.recipes.iter().any(|r| {
        // What a recipe only leaves over, as smelting does slag, is not what anyone works it for.
        r.outputs.first().is_some_and(|&(o, _)| o == g)
            && r.technique.is_none_or(|t| at.knows(t))
            && r.tools.iter().all(|&t| !fixed(t) || at.stands(t))
            && r.inputs
                .iter()
                .chain(&r.session_inputs)
                .all(|&(i, _)| handful(catalog, at, i, steps - 1))
    })
}

/// Food energy, kcal, expected to spoil from a household's `stores` of the `answered` goods
/// before it is eaten ([`expected_spoilage_kcal`]): each is eaten at the household's daily need,
/// `kcal_day`, after the foods ready to eat that keep less long. Under a roof (`sheltered`) goods
/// keep by their sheltered half-lives.
pub fn spoiling_kcal(
    goods: &[GoodDef],
    stores: &[f64],
    sheltered: bool,
    kcal_day: f64,
    answered: &[usize],
) -> f64 {
    let keeps = |g: &GoodDef| {
        if sheltered && g.sheltered_half_life_days > 0.0 {
            g.sheltered_half_life_days
        } else {
            g.half_life_days
        }
    };
    answered
        .iter()
        .filter_map(|&g| goods.get(g).map(|d| (g, d)))
        .map(|(g, d)| {
            let life = keeps(d);
            let kcal = stores.get(g).copied().unwrap_or(0.0).max(0.0) * d.kcal_per_kg;
            if kcal <= 0.0 || life <= 0.0 {
                return 0.0;
            }
            let before: f64 = goods
                .iter()
                .zip(stores)
                .filter(|(o, _)| o.edible() && !o.kept_back())
                .filter(|(o, _)| keeps(o) > 0.0 && keeps(o) < life)
                .map(|(o, kg)| kg.max(0.0) * o.kcal_per_kg)
                .sum();
            expected_spoilage_kcal(kcal, life, kcal_day, before)
        })
        .sum()
}

/// The techniques a founder of `age` brings (ADR-0008 §1): for each technique in the people
/// profile's founders' list, they know it if they are old enough for it and a draw falls within
/// its share. One draw is made per technique whatever the age, so the draws stay aligned.
pub fn founder_knowledge(
    catalog: &Catalog,
    params: &KnowledgeParams,
    grown_at: f64,
    age: f64,
    rng: &mut Rng64,
    now: SimTime,
) -> Vec<Know> {
    let mut out: Vec<Know> = Vec::new();
    for &(t, share) in &params.founders {
        let u = rng.next_f64();
        let old_enough = knowing_age(catalog, t, grown_at).is_some_and(|a| age >= a);
        if old_enough && u < share && !out.iter().any(|k| usize::from(k.technique) == t) {
            out.push(Know {
                technique: t as u16,
                known: true,
                hours: catalog.techniques.get(t).map_or(0.0, |d| d.learn_h) as f32,
                since: now,
                source: KnowSource::Founder,
                used: now,
            });
        }
    }
    out.sort_by_key(|k| k.technique);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::params::{ActivityDef, Behavior, Eaten, RecipeDef, TechniqueDef, ToolDef};

    fn catalog() -> Catalog {
        let activity = |id: &str, min_age: f64, technique: usize| ActivityDef {
            id: id.into(),
            name: id.into(),
            doing: id.into(),
            behavior: Behavior::Farm,
            resource: None,
            task: Some(civ_land::FieldTask::Sow),
            recipe: None,
            digs: None,
            picks: None,
            tools: Vec::new(),
            rate: 1.0,
            par: 3.0,
            min_age_years: min_age,
            max_age_years: 70.0,
            min_minutes: 30,
            max_minutes: 120,
            daylight_only: true,
            max_walk_minutes: 30,
            technique: Some(technique),
        };
        let technique = |id: &str, upbringing: bool| TechniqueDef {
            id: id.into(),
            name: id.into(),
            can: "do it".into(),
            domain: None,
            requires: Vec::new(),
            tried_in: Vec::new(),
            needs: Vec::new(),
            needs_known: Vec::new(),
            e50_h: 1000.0,
            learn_h: 50.0,
            upbringing,
            answers_spoilage: Vec::new(),
            answers: Default::default(),
            birth: [0.0; 3],
            group: 3,
            codified: 0.0,
            spares_births: 0.0,
            better: None,
        };
        Catalog {
            activities: vec![activity("sow", 10.0, 0), activity("weave", 12.0, 1)],
            techniques: vec![technique("sowing", true), technique("weaving", false)],
            ..Catalog::default()
        }
    }

    fn params() -> KnowledgeParams {
        KnowledgeParams {
            founders: Vec::new(),
            max_learners: 2,
            w_learn: 2.0,
            experiment_share: 0.01,
            aware_try_factor: 3.0,
            w_try: 2.0,
            try_gap_days: 7.0,
            trying: Default::default(),
            watch_m: 100.0,
            record_h: 20.0,
            start_skills: Vec::new(),
            find_scale: 1.0,
        }
    }

    fn stuff(id: &str, purpose: GoodUse, fixed: Option<bool>) -> GoodDef {
        GoodDef {
            id: id.into(),
            name: id.into(),
            purpose,
            kcal_per_kg: 0.0,
            half_life_days: 0.0,
            sheltered_half_life_days: 0.0,
            eaten: Eaten::Never,
            cook_wood_kg: 0.0,
            shared: false,
            reserve_for: None,
            tool: fixed.map(|fixed| ToolDef {
                life_h: 100.0,
                per_worker: 0.1,
                fixed,
                serves: None,
                crew: 1,
                scrap: None,
            }),
            timber: None,
            store: None,
            money: None,
            fire: None,
            fuel: None,
            power: None,
            light: None,
            holder: None,
            telegraph: None,
            lift: None,
            beast: None,
        }
    }

    /// People of a test: what they have, by good, what they know, by technique, and the fixed tools
    /// that stand at home.
    struct Home<'a> {
        has: &'a [usize],
        knows: &'a [usize],
        stands: &'a [usize],
    }

    impl AtHand for Home<'_> {
        fn has(&self, g: usize) -> bool {
            self.has.contains(&g)
        }

        fn knows(&self, t: usize) -> bool {
            self.knows.contains(&t)
        }

        fn stands(&self, g: usize) -> bool {
            self.stands.contains(&g)
        }
    }

    #[test]
    fn a_handful_is_come_by_where_its_making_is_known_and_what_it_is_made_of_is_had() {
        let goods = [
            ("wood", GoodUse::Fuel, None),
            ("ore", GoodUse::Material, None),
            ("charcoal", GoodUse::Material, None),
            ("bloom", GoodUse::Material, None),
            ("bar", GoodUse::Material, None),
            ("wire", GoodUse::Material, None),
            ("brick", GoodUse::Material, None),
            ("slag", GoodUse::Material, None),
            ("kiln", GoodUse::Tool, Some(true)),
            ("hammer", GoodUse::Tool, Some(false)),
        ];
        let at = |id: &str| goods.iter().position(|g| g.0 == id).expect(id);
        let of =
            |ids: &[&str]| -> Vec<(usize, f64)> { ids.iter().map(|id| (at(id), 1.0)).collect() };
        let recipe = |t: usize, inputs: &[&str], tools: &[&str], outputs: &[&str]| RecipeDef {
            id: outputs[0].into(),
            name: outputs[0].into(),
            inputs: of(inputs),
            outputs: of(outputs),
            session_inputs: Vec::new(),
            unit_h: 1.0,
            session_h: 0.0,
            max_units: 0.0,
            tools: tools.iter().map(|id| at(id)).collect(),
            skill: None,
            technique: Some(t),
            elapsed_days: 0.0,
            kwh_per_unit: 0.0,
        };
        let (charring, smelting, forging, firing) = (0, 1, 2, 3);
        let mut catalog = catalog();
        catalog.goods = goods
            .iter()
            .map(|&(id, purpose, fixed)| stuff(id, purpose, fixed))
            .collect();
        catalog.recipes = vec![
            recipe(charring, &["wood"], &[], &["charcoal"]),
            recipe(smelting, &["ore", "charcoal"], &[], &["bloom", "slag"]),
            recipe(forging, &["bloom", "charcoal"], &["hammer"], &["bar"]),
            recipe(forging, &["bar"], &["hammer"], &["wire"]),
            recipe(firing, &["ore", "wood"], &["kiln"], &["brick"]),
            recipe(firing, &["ore"], &[], &["kiln"]),
        ];
        let could = |id: &str, has: &[&str], knows: &[usize], stands: &[&str]| {
            let had = |ids: &[&str]| -> Vec<usize> { ids.iter().map(|id| at(id)).collect() };
            let (has, stands) = (had(has), had(stands));
            let home = Home {
                has: &has,
                knows,
                stands: &stands,
            };
            handful(&catalog, &home, at(id), HANDFUL_STEPS)
        };
        let ground = ["wood", "ore"];
        let all = [charring, smelting, forging, firing];
        // What is had is had, whatever anyone knows.
        assert!(could("wood", &ground, &[], &[]));
        assert!(could("charcoal", &["charcoal"], &[], &[]));
        // What is made is, by those who know how, of what they have.
        assert!(could("charcoal", &ground, &[charring], &[]));
        assert!(!could("charcoal", &ground, &[smelting], &[]));
        assert!(!could("charcoal", &["ore"], &all, &[]));
        assert!(could("bloom", &ground, &[charring, smelting], &[]));
        assert!(!could("bloom", &ground, &[smelting], &[]));
        assert!(could("bloom", &["ore", "charcoal"], &[smelting], &[]));
        assert!(!could("bloom", &["wood"], &all, &[]));
        // Three makings and no more; a hammer is thought borrowed.
        assert!(could("bar", &ground, &all, &[]));
        assert!(!could("wire", &ground, &all, &[]));
        assert!(could("wire", &["ore", "charcoal"], &all, &[]));
        // A kiln must stand there, and nobody makes a handful of one, or smelts for the slag.
        assert!(!could("brick", &ground, &all, &[]));
        assert!(could("brick", &ground, &all, &["kiln"]));
        assert!(!could("kiln", &ground, &all, &[]));
        assert!(!could("slag", &ground, &all, &[]));
    }

    #[test]
    fn a_draw_falls_on_each_as_often_as_it_weighs_and_on_all_alike_where_none_does() {
        let times = |weights: &[f64]| {
            let mut fell = vec![0; weights.len()];
            for i in 0..1_000 {
                let at = drawn(weights, (f64::from(i) + 0.5) / 1_000.0).expect("one of them");
                fell[at] += 1;
            }
            fell
        };
        assert_eq!(times(&[0.75, 0.0, 0.25]), [750, 0, 250]);
        assert_eq!(times(&[0.0, 0.0]), [500, 500]);
        assert_eq!(times(&[0.0, 0.3]), [0, 1_000]);
        let last = 1.0 - f64::EPSILON / 2.0;
        assert_eq!(drawn(&[0.1, 0.2, 0.0], last), Some(1));
        assert_eq!(drawn(&[], 0.5), None);
        assert_eq!(one_of(&['a', 'b', 'c'], last), Some('c'));
        assert_eq!(one_of(&['a', 'b', 'c'], 0.34), Some('b'));
        assert_eq!(one_of::<char>(&[], 0.0), None);
    }

    #[test]
    fn a_find_is_even_odds_at_the_median_hours_however_the_hours_are_split() {
        assert!((find_chance(1000.0, 1000.0, 1.0) - 0.5).abs() < 1e-12);
        assert_eq!(find_chance(0.0, 1000.0, 1.0), 0.0);
        let (a, b) = (
            find_chance(300.0, 1000.0, 1.0),
            find_chance(700.0, 1000.0, 1.0),
        );
        assert!((1.0 - (1.0 - a) * (1.0 - b) - 0.5).abs() < 1e-12);
        // Keyed draws at the median find half the time.
        let finds = (0..10_000u64)
            .filter(|&i| Rng64::from_key(&[3, i]).next_f64() < find_chance(500.0, 500.0, 1.0))
            .count();
        assert!((4850..=5150).contains(&finds), "{finds}");
    }

    #[test]
    fn a_pace_makes_every_hour_count_more_and_never_makes_a_find_certain() {
        // At the world's own pace and the hours as authored, nothing is changed at all.
        assert_eq!(find_ease(1.0, Pace::ONE), 1.0);
        for h in [0.01, 1.0, 40.0, 5_000.0] {
            let as_before = 1.0 - (-std::f64::consts::LN_2 * h / 700.0).exp();
            assert_eq!(find_chance(h, 700.0, find_ease(1.0, Pace::ONE)), as_before);
        }
        // Ten times the pace is ten times the hours, in one session or in ten.
        let ten = find_ease(1.0, Pace(10_000));
        assert!((find_chance(30.0, 700.0, ten) - find_chance(300.0, 700.0, 1.0)).abs() < 1e-12);
        let one = find_chance(3.0, 700.0, ten);
        assert!((1.0 - (1.0 - one).powi(10) - find_chance(30.0, 700.0, ten)).abs() < 1e-12);
        assert!((find_ease(6.0, Pace(2_500)) - 15.0).abs() < 1e-12);
        assert_eq!(Pace::new(99), None);
        assert_eq!(Pace::new(100_001), None);
        assert_eq!(Pace::new(100), Some(Pace::LEAST));
        // The quickest pace over the hardest find: a chance still.
        let most = find_chance(1.0, 1_000.0, find_ease(6.0, Pace::MOST));
        assert!(most > 0.3 && most < 0.5, "{most}");
        // What keyed draws find an hour at a time is what the hazard says, and the mean its own.
        for pace in [Pace::ONE, Pace(10_000)] {
            let ease = find_ease(1.0, pace);
            let chance = find_chance(1.0, 200.0, ease);
            let hours: u64 = (0..4_000u64)
                .map(|i| {
                    (1..)
                        .find(|&h| Rng64::from_key(&[11, i, h]).next_f64() < chance)
                        .expect("found")
                })
                .sum();
            let mean = hours as f64 / 4_000.0 - 0.5;
            let want = mean_find_h(200.0, ease);
            assert!((mean / want - 1.0).abs() < 0.05, "{mean} for {want}");
        }
    }

    #[test]
    fn a_find_needs_a_known_route_and_its_goods_at_home() {
        let mut c = catalog();
        // Weaving needs sowing known, and good 0 at home.
        c.techniques[1].requires = vec![vec![0]];
        c.techniques[1].needs = vec![0];
        let knows_sowing = |t: usize| t == 0;
        assert!(could_find(&c, 1, &knows_sowing, &[1.0]));
        assert!(
            !could_find(&c, 1, &knows_sowing, &[0.0]),
            "nothing to try with"
        );
        assert!(!could_find(&c, 1, &|_| false, &[1.0]), "no route known");
        // Alternative routes: either will do.
        c.techniques[1].requires = vec![vec![0, 1], vec![0]];
        assert!(could_find(&c, 1, &knows_sowing, &[1.0]));
        assert!(
            !could_find(&c, 9, &knows_sowing, &[1.0]),
            "no such technique"
        );
    }

    #[test]
    fn a_household_counts_what_would_spoil_of_the_goods_a_problem_names() {
        let food = |id: &str, kcal: f64, half_life: f64, sheltered: f64| GoodDef {
            fuel: None,
            power: None,
            light: None,
            holder: None,
            telegraph: None,
            lift: None,
            beast: None,
            money: None,
            id: id.into(),
            name: id.into(),
            purpose: crate::params::GoodUse::Food,
            kcal_per_kg: kcal,
            half_life_days: half_life,
            sheltered_half_life_days: sheltered,
            eaten: crate::params::Eaten::Cooked,
            cook_wood_kg: 0.0,
            shared: false,
            reserve_for: None,
            tool: None,
            timber: None,
            store: None,
            fire: None,
        };
        let goods = vec![
            food("fish", 600.0, 2.0, 0.0),
            food("meat", 1500.0, 3.0, 6.0),
        ];
        let stores = [10.0, 30.0];
        // The meat is eaten after the fish, which spoils sooner.
        let meat = spoiling_kcal(&goods, &stores, false, 10_000.0, &[1]);
        assert!((meat - expected_spoilage_kcal(45_000.0, 3.0, 10_000.0, 6_000.0)).abs() < 1e-6);
        // Under a roof it keeps longer, and less of it spoils.
        assert!(spoiling_kcal(&goods, &stores, true, 10_000.0, &[1]) < meat);
        // Both goods count together.
        let both = spoiling_kcal(&goods, &stores, false, 10_000.0, &[0, 1]);
        assert!(both > meat);
        assert_eq!(spoiling_kcal(&goods, &stores, false, 10_000.0, &[]), 0.0);
    }

    #[test]
    fn what_spoils_is_what_is_not_eaten_before_it_goes_off() {
        // Nothing eaten: all of it spoils; a good that keeps never does.
        assert_eq!(expected_spoilage_kcal(1000.0, 3.0, 0.0, 0.0), 1000.0);
        assert_eq!(expected_spoilage_kcal(1000.0, 0.0, 10.0, 0.0), 0.0);
        // A deer's meat (30 kg at 1,500 kcal) for five at 2,000 kcal a day, half-life 3 days:
        // S − (c/λ)·ln(1 + λS/c), about a third of it.
        let (s, c, l) = (45_000.0, 10_000.0, std::f64::consts::LN_2 / 3.0);
        let want = s - c / l * (1.0 + l * s / c).ln();
        assert!((expected_spoilage_kcal(s, 3.0, c, 0.0) - want).abs() < 1e-6);
        assert!((13_000.0..15_000.0).contains(&want), "{want}");
        // Eating others first leaves it longer to spoil.
        assert!(expected_spoilage_kcal(s, 3.0, c, 20_000.0) > want);
        // Plenty of mouths: little spoils.
        assert!(expected_spoilage_kcal(s, 3.0, 1e9, 0.0) < 1.0);
    }

    #[test]
    fn founders_know_what_their_age_and_share_allow() {
        let c = catalog();
        let all = KnowledgeParams {
            founders: vec![(0, 1.0), (1, 1.0)],
            ..params()
        };
        let now = SimTime::from_minutes(0);
        let mut rng = Rng64::from_key(&[1]);
        let adult = founder_knowledge(&c, &all, 16.0, 30.0, &mut rng, now);
        assert_eq!(adult.len(), 2);
        assert!(
            adult
                .iter()
                .all(|k| k.known && k.source == KnowSource::Founder)
        );
        // A child knows what it was brought up with from the work's age, and a craft only once
        // grown.
        let child = founder_knowledge(&c, &all, 16.0, 11.0, &mut rng, now);
        assert_eq!(child.iter().map(|k| k.technique).collect::<Vec<_>>(), [0]);
        assert!(founder_knowledge(&c, &all, 16.0, 8.0, &mut rng, now).is_empty());
        // A share of nothing gives nobody the technique.
        let none = KnowledgeParams {
            founders: vec![(0, 0.0), (1, 0.0)],
            ..all
        };
        assert!(founder_knowledge(&c, &none, 16.0, 30.0, &mut rng, now).is_empty());
        assert_eq!(knowing_age(&c, 1, 16.0), Some(16.0));
        assert_eq!(knowing_age(&c, 0, 16.0), Some(10.0));
    }

    #[test]
    fn work_learnt_at_home_is_learnt_before_growing_up() {
        let c = catalog();
        assert_eq!(upbringing_ages(&c, 0, 16.0), Some((10.0, 16.0)));
        // Work first done once grown is learnt at home in the last year before growing up.
        assert_eq!(upbringing_ages(&c, 0, 10.0), Some((9.0, 10.0)));
        assert_eq!(upbringing_ages(&c, 0, 8.0), Some((7.0, 8.0)));
        assert_eq!(knowing_age(&c, 0, 8.0), Some(7.0));
        // A craft is not learnt at home at all.
        assert_eq!(upbringing_ages(&c, 1, 16.0), None);
    }

    #[test]
    fn a_share_is_kept_on_average() {
        let c = catalog();
        let half = KnowledgeParams {
            founders: vec![(1, 0.5)],
            ..params()
        };
        let now = SimTime::from_minutes(0);
        let knowers = (0..2000u64)
            .filter(|&i| {
                let mut rng = Rng64::from_key(&[7, i]);
                !founder_knowledge(&c, &half, 16.0, 30.0, &mut rng, now).is_empty()
            })
            .count();
        assert!((900..1100).contains(&knowers), "{knowers}");
    }
}
