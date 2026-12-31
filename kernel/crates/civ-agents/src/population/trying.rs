//! Trying toward a technique not known yet: which of a household's troubles makes an hour of trying
//! worth it, and how often (ADR-0008 §3; slice B06).

use std::cell::OnceCell;

use civ_core::time::{DAYS_PER_YEAR, MINUTES_PER_DAY};
use civ_core::{Handle, PermanentId, Rng64, SimTime};

use super::learning::{Asking, Company};
use super::{Ctx, LEAN_FUEL_DAYS, Population, fuel_kg, fuel_per_day, may_eat_reserve, stores_now};
use crate::history::Reason;
use crate::knowledge::{
    AtHand, HANDFUL_STEPS, at_home, by_pressing, drawn, handful, has_route, one_of, pressing,
};
use crate::params::{Catalog, GoodDef, GoodUse, Hazard, PeopleParams, RecipeDef, TechniqueDef};
use crate::person::{Household, KnowSource, Person};
use crate::tallies::{LOOK_DAYS, Look, season_of};
use crate::{decide, make};

/// The ground a try is made on: the land, how it was made and its map.
pub type Ground<'a> = (
    &'a civ_land::Land,
    &'a civ_land::LandParams,
    &'a civ_world::WorldMap,
);

impl Ctx<'_> {
    /// The ground, for what asks whether something could be tried ([`Population::could_try`]).
    pub(super) fn ground(&self) -> Ground<'_> {
        (self.land, self.land_params, self.map)
    }
}

/// What one household could try with, each answer kept while it is asked about: every technique
/// nobody there knows is asked about whenever one of them weighs a session, and many stand on the
/// same few others and need the same few goods (iron, charcoal). It is made for one weighing and
/// dropped with it, so it cannot go stale.
struct ToTry<'a> {
    people: &'a Population,
    ground: Ground<'a>,
    catalog: &'a Catalog,
    x: &'a Household,
    /// Its members, who are asked of one technique after another.
    members: Vec<&'a Person>,
    stores: &'a [f64],
    /// By technique: someone at home knows it.
    known: Vec<OnceCell<bool>>,
    /// By good: some is at home, or theirs for the fetching.
    had: Vec<OnceCell<bool>>,
    /// By good: a handful of it could be come by.
    handfuls: Vec<OnceCell<bool>>,
}

impl<'a> ToTry<'a> {
    fn of(
        people: &'a Population,
        ground: Ground<'a>,
        catalog: &'a Catalog,
        x: &'a Household,
        stores: &'a [f64],
    ) -> ToTry<'a> {
        ToTry {
            people,
            ground,
            catalog,
            x,
            members: x.members.iter().filter_map(|&m| people.person(m)).collect(),
            stores,
            known: vec![OnceCell::new(); catalog.techniques.len()],
            had: vec![OnceCell::new(); catalog.goods.len()],
            handfuls: vec![OnceCell::new(); catalog.goods.len()],
        }
    }

    /// Whether one of them could come upon technique `t` ([`Population::could_try`]).
    fn could(&self, t: usize) -> bool {
        let def = &self.catalog.techniques[t];
        !self.knows(t)
            && has_route(def, &|u| self.knows(u))
            && self.lies_known(def)
            && def.needs.iter().all(|&g| self.a_handful(g))
    }

    /// Whether what technique `def` asks to be known of in the ground is.
    fn lies_known(&self, def: &TechniqueDef) -> bool {
        let (land, _, _) = self.ground;
        def.needs_known
            .iter()
            .all(|&g| self.people.knows_a_body_of(land, self.x.settlement, g))
    }

    /// Whether they could come by a handful of good `g` ([`handful`]).
    fn a_handful(&self, g: usize) -> bool {
        *self.handfuls[g].get_or_init(|| handful(self.catalog, self, g, HANDFUL_STEPS))
    }
}

impl AtHand for ToTry<'_> {
    fn has(&self, g: usize) -> bool {
        *self.had[g].get_or_init(|| {
            at_home(self.stores, g)
                || self
                    .people
                    .could_fetch(self.ground, &self.catalog.goods, self.x, g)
        })
    }

    fn knows(&self, t: usize) -> bool {
        *self.known[t].get_or_init(|| self.members.iter().any(|p| p.knows(t)))
    }

    fn stands(&self, g: usize) -> bool {
        let held = |g: usize| self.stores.get(g).copied().unwrap_or(0.0);
        make::tools_for(&self.catalog.goods, g, &held) > 0.0
    }
}

/// What a household could try with in the company of people of another (slice B19): what it knows
/// itself, and what they know and would show it. The goods are its own, or theirs whose making it
/// is shown. Made and dropped with the [`ToTry`] it adds to.
struct Together<'a> {
    alone: &'a ToTry<'a>,
    company: &'a Company<'a>,
    /// By technique nobody at home knows: who of the company would show it.
    shown: Vec<OnceCell<Option<PermanentId>>>,
    /// By good: a handful of it could be come by.
    handfuls: Vec<OnceCell<bool>>,
}

impl<'a> Together<'a> {
    fn of(alone: &'a ToTry<'a>, company: &'a Company<'a>) -> Together<'a> {
        Together {
            alone,
            company,
            shown: vec![OnceCell::new(); alone.catalog.techniques.len()],
            handfuls: vec![OnceCell::new(); alone.catalog.goods.len()],
        }
    }

    /// Whether they could come upon technique `t` between them, which none of either knows: who
    /// knows it already has nothing to find, and is asked for lessons instead.
    fn could(&self, t: usize) -> bool {
        let catalog = self.alone.catalog;
        let def = &catalog.techniques[t];
        let handful_of =
            |g: usize| *self.handfuls[g].get_or_init(|| handful(catalog, self, g, HANDFUL_STEPS));
        !self.alone.knows(t)
            && !self.company.knows(t)
            && has_route(def, &|u| self.knows(u))
            && self.alone.lies_known(def)
            && def.needs.iter().all(|&g| handful_of(g))
    }

    /// Who of the company shows a part of what coming upon technique `t` takes, where they could
    /// between them: something it stands on, or else the making of something it is tried with.
    fn helper(&self, t: usize) -> Option<PermanentId> {
        if !self.could(t) {
            return None;
        }
        let shown = |u: usize| self.shown[u].get().copied().flatten();
        let routes = &self.alone.catalog.techniques[t].requires;
        let route = routes.iter().find(|r| r.iter().all(|&u| self.knows(u)));
        route
            .into_iter()
            .flatten()
            .find_map(|&u| shown(u))
            .or_else(|| (0..self.shown.len()).find_map(shown))
    }
}

impl AtHand for Together<'_> {
    fn has(&self, g: usize) -> bool {
        self.alone.has(g)
    }

    fn knows(&self, t: usize) -> bool {
        let shown = || self.shown[t].get_or_init(|| self.company.shows(t));
        self.alone.knows(t) || shown().is_some()
    }

    fn stands(&self, g: usize) -> bool {
        self.alone.stands(g)
    }
}

impl Population {
    /// The week's look at the households whose day it is ([`LOOK_DAYS`]): what each goes without
    /// that it needs, and who in it is ill or hungry, kept in its tallies (slice B06). It reads
    /// households one at a time, each by itself, and changes nothing else.
    pub(super) fn look_at_households(&mut self, ctx: &Ctx) {
        let day = ctx.now.day_index();
        let due: Vec<_> = self
            .households
            .iter()
            .filter(|(_, x)| {
                !x.members.is_empty() && (day + x.id.get() as i64).rem_euclid(LOOK_DAYS) == 0
            })
            .map(|(hd, x)| (hd, self.look_at(ctx, x)))
            .collect();
        for (hd, look) in due {
            if let Some(x) = self.households.get_mut(hd) {
                x.tallies.looked(day, &look);
            }
        }
    }

    /// What a look at household `x` finds today: each tool the work it knows needs of which it has
    /// not one in working order, by what lets work use one ([`decide::MIN_TOOL`]: a worn axe still
    /// fells); every fuel it knows how to burn, when all it holds is less than a
    /// day's; and the shares of its members ill and going hungry, by the measure the rest of the
    /// kernel has for that ([`may_eat_reserve`]). A body short of the day's meals is no measure:
    /// at midnight a day lived by household still owes them.
    fn look_at(&self, ctx: &Ctx, x: &Household) -> Look {
        let (now, params, goods) = (ctx.now, ctx.params, &ctx.catalog.goods);
        let day = now.day_index();
        let stores = stores_now(x, now, params, goods);
        let members = || x.members.iter().filter_map(|&m| self.person(m));
        let ages: Vec<f64> = members().map(|p| p.age_years(now)).collect();
        let knows = |t: usize| members().any(|p| p.knows(t));
        let wants = make::tool_wants_for(ctx.catalog, &ages, params.family.independent_age, &knows);
        let held = |g: usize| stores.get(g).copied().unwrap_or(0.0);
        // A tool no work needs (an engine, a dynamo) is not gone without: nobody misses it.
        let used = make::tool_ages(ctx.catalog, &knows);
        let no_tool = |g: usize| {
            wants[g] > 0.0
                && matches!(used[g], make::ToolAge::From(_))
                && make::tools_for(goods, g, &held) < decide::MIN_TOOL
        };
        let fuel_day = fuel_per_day(params, x.members.len(), day);
        let no_fire = fuel_kg(&stores, goods) < LEAN_FUEL_DAYS * fuel_day;
        let burnt = |g: &GoodDef| {
            g.purpose == GoodUse::Fuel && g.fuel.and_then(|f| f.technique).is_none_or(knows)
        };
        let lacked: Vec<u16> = (0..goods.len())
            .filter(|&g| no_tool(g) || (no_fire && burnt(&goods[g])))
            .map(|g| g as u16)
            .collect();
        let share = |n: usize| n as f32 / x.members.len().max(1) as f32;
        Look {
            lacked,
            ill: share(members().filter(|p| self.sickness.ill(p.id, day)).count()),
            hungry: share(
                members()
                    .filter(|p| may_eat_reserve(p, now, params))
                    .count(),
            ),
        }
    }

    /// Trying toward a technique that might ease a trouble at home (ADR-0008 §3; slice B06): the
    /// household `hh`, holding `stores` and eating `kcal_day` a day, tries at one of the troubles
    /// that something it could find answers, drawn by how hard each presses; which of its answers
    /// they happen on is a draw too, since nobody who tries knows what there is to find. Some
    /// sessions are for curiosity's sake, at the work the household does, and some at what cannot
    /// come off yet; with no trouble and nothing they are curious about, none is held. How often
    /// they try, and what an hour of it is worth to them, is set by the trouble that presses most.
    /// What they could find is what the household could by itself or in the company of one it has a
    /// tie with ([`Self::company_for`]). `None` while they tried lately, the longer the less it
    /// presses.
    pub(super) fn try_option(
        &self,
        ctx: &Ctx,
        h: Handle<Person>,
        hh: &Household,
        stores: &[f64],
        kcal_day: f64,
    ) -> Result<decide::TryOption, Reason> {
        let (now, catalog, k) = (ctx.now, ctx.catalog, &ctx.params.knowledge);
        let t = &k.trying;
        let p = self.people.get(h).ok_or(Reason::NoProblem)?;
        let rested = |gap_days: f64| {
            let gap = (gap_days * MINUTES_PER_DAY as f64) as i64;
            p.tried.is_none_or(|t| now.minutes() - t.minutes() >= gap)
        };
        if !rested(t.hard_gap_days.min(k.try_gap_days)) {
            return Err(self.after_trying(p));
        }
        let troubles = Troubles {
            people: self,
            hh,
            stores,
            kcal_day,
            day: now.day_index(),
        };
        // What this session is for, whatever the day brings: something tried for its own sake,
        // something that cannot come off yet, or a trouble with an answer they could find.
        let mut draw = session_draw(ctx.seed, p, now);
        let (curious, blind) = (draw.chance(t.curious_share), draw.chance(t.blind_share));
        let at_hand = ToTry::of(self, ctx.ground(), catalog, hh, stores);
        let asking = Asking::of(ctx);
        let company = self.company_for(asking, p, hh);
        let together: Vec<Together> = company.iter().map(|c| Together::of(&at_hand, c)).collect();
        let open: Vec<(usize, bool)> = (0..catalog.techniques.len())
            .filter(|&t| !at_hand.knows(t))
            .map(|t| {
                let could = at_hand.could(t) || together.iter().any(|w| w.could(t));
                (t, could)
            })
            .collect();
        // Each technique that might ease a trouble they feel, whether they could find it (`can`), the
        // trouble and how hard it presses.
        let felt: Vec<(usize, bool, Trouble, f64)> = open
            .iter()
            .flat_map(|&(t, can)| {
                let eased = troubles.eased_by(&asking, t).into_iter();
                eased.map(move |(trouble, presses)| (t, can, trouble, presses))
            })
            .collect();
        // The troubles answered by what they could find (`can`) or by what they could not, each
        // once however many answers it has: a trouble is no worse for having many.
        let among = |can: bool| {
            let mut all: Vec<(Trouble, f64)> = Vec::new();
            for f in felt.iter().filter(|f| f.1 == can) {
                if all.iter().all(|x| x.0 != f.2) {
                    all.push((f.2, f.3));
                }
            }
            (!all.is_empty()).then_some((can, all))
        };
        let at_trouble = || {
            blind
                .then(|| among(false))
                .flatten()
                .or_else(|| among(true))
        };
        // Whose turn it is, each choice by a draw of its own: which of what they are curious about,
        // which trouble, and which of its answers.
        let [pick, which, answer] = [draw.next_f64(), draw.next_f64(), draw.next_f64()];
        let (technique, pressing, why) = curious
            .then(|| one_of(&troubles.curious_about(ctx, &open), pick))
            .flatten()
            .map(|t| {
                let presses = felt.iter().map(|f| f.3).fold(0.0, f64::max);
                (t, presses, Reason::Curiosity)
            })
            .or_else(|| {
                let (can, all) = at_trouble()?;
                let presses: Vec<f64> = all.iter().map(|x| x.1).collect();
                let trouble = all[drawn(&presses, which)?].0;
                let answers: Vec<usize> = felt
                    .iter()
                    .filter(|f| f.1 == can && f.2 == trouble)
                    .map(|f| f.0)
                    .collect();
                let why = match trouble {
                    Trouble::Spoiling(_) => Reason::Problem,
                    _ => Reason::Trouble,
                };
                let most = presses.iter().copied().fold(0.0, f64::max);
                Some((one_of(&answers, answer)?, most, why))
            })
            .ok_or(Reason::NoProblem)?;
        if !rested(by_pressing(k.try_gap_days, t.hard_gap_days, pressing)) {
            return Err(self.after_trying(p));
        }
        Ok(decide::TryOption {
            technique: technique as u16,
            points: by_pressing(t.w_least, k.w_try, pressing),
            why,
        })
    }

    /// Whether anyone of household `x` knows technique `t`: a household tries with what its members
    /// know between them, each showing the others their part (slice B06). Everyday work is one
    /// person's, and finds by what they know themselves.
    fn known_at_home(&self, x: &Household, t: usize) -> bool {
        let members = x.members.iter().filter_map(|&m| self.person(m));
        members.into_iter().any(|p| p.knows(t))
    }

    /// Whether person `p` could come upon technique `t` by a session of trying, their household's
    /// `stores` at hand: nobody at home knows it, or they would be taught it; a route to it is known
    /// to its members between them ([`Self::known_at_home`]), what must be known in
    /// the ground is, and of each good it needs a handful is at home, theirs for the fetching
    /// ([`Self::could_fetch`]) or made of such things in a few makings they know ([`handful`]).
    /// Everyday work, which uses what it is done with, asks for it at home
    /// ([`Self::could_find_now`]). What they could find with others is
    /// [`Self::could_try_with`]'s to say.
    pub fn could_try(
        &self,
        ground: Ground<'_>,
        catalog: &Catalog,
        p: &Person,
        t: usize,
        stores: &[f64],
    ) -> bool {
        self.household(p.household)
            .is_some_and(|x| ToTry::of(self, ground, catalog, x, stores).could(t))
    }

    /// Those of techniques `of` that person `p`, their household's `stores` at hand, could come
    /// upon by a session of trying only in the company of someone of another household (slice B19),
    /// each with who shows them what they lack: the first of the households they might ask
    /// ([`Self::company_for`]) with whom they could.
    pub fn could_try_with(
        &self,
        (params, catalog, now): (&PeopleParams, &Catalog, SimTime),
        ground: Ground<'_>,
        p: &Person,
        of: &[usize],
        stores: &[f64],
    ) -> Vec<(usize, PermanentId)> {
        let Some(x) = self.household(p.household) else {
            return Vec::new();
        };
        let a = Asking {
            params,
            catalog,
            land: ground.0,
            now,
        };
        let company = self.company_for(a, p, x);
        if company.is_empty() {
            return Vec::new();
        }
        let alone = ToTry::of(self, ground, catalog, x, stores);
        // Made anew for each technique, so that whoever is named showed something toward it.
        let helper = |t: usize| {
            company
                .iter()
                .find_map(|c| Together::of(&alone, c).helper(t))
        };
        of.iter()
            .copied()
            .filter(|&t| !alone.could(t))
            .filter_map(|t| Some((t, helper(t)?)))
            .collect()
    }

    /// Whether household `x` knows where a little of good `g`, a raw thing of the ground, is to be
    /// had for a try: a deposit its settlement knows with some left, a place someone there has
    /// gathered it, or ground of the kind that bears it which its people have walked over (stone,
    /// timber, loose ore, bog ore). What is fetched for a try is a handful, and neither its weight
    /// nor the walk for it is counted.
    pub(super) fn could_fetch(
        &self,
        (land, land_params, map): Ground<'_>,
        goods: &[GoodDef],
        x: &Household,
        g: usize,
    ) -> bool {
        if !matches!(goods[g].purpose, GoodUse::Material | GoodUse::Fuel) {
            return false;
        }
        if self.knows_a_body_of(land, x.settlement, g) {
            return true;
        }
        let bears: Vec<usize> = (0..land_params.resources.len())
            .filter(|&r| land_params.resources[r].good == g)
            .collect();
        if bears.is_empty() {
            return false;
        }
        if x.known.iter().any(|k| {
            bears.contains(&usize::from(k.resource))
                && k.rate > 0.0
                && land.patches.class.len() > k.patch as usize
        }) {
            return true;
        }
        let key = x.settlement.unwrap_or(x.id);
        let walked = self.ground_looked.blocks(key);
        // Whether any ground walked over bears it, kept while they walk over no more: what kind
        // of ground a place is does not change.
        let memo = (key, g as u16);
        let mut borne = self.ground_borne.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(&(blocks, found)) = borne.get(&memo)
            && (found || blocks == walked)
        {
            return found;
        }
        let found = self.ground_looked.places(map, key).any(|cell| {
            let p = land.patches.of_cell(cell, map.width);
            bears.iter().any(|&r| {
                let res = &land_params.resources[r];
                res.lives_in(usize::from(land.patches.class[p]))
                    && land.patches.resource_ha(res, p) > 0.0
            })
        });
        borne.insert(memo, (walked, found));
        found
    }

    /// How many units of recipe `r`, which activity `activity` works, household `hh` would make to
    /// see what they are good for (slice B05), nothing else calling for them: a first lot of a
    /// material or fuel ([`made_to_see`]) nobody at home has any of (`held` of it) nor has worked at
    /// this season or last, when it is the one they are curious about this season
    /// (`curious`, [`Self::good_to_see`]) and nothing it takes is wanted for something (`spared`);
    /// or what of one is `waiting` in a batch begun. `None` for no such lot. What it makes lies at
    /// home for whoever comes to need it, so nobody makes it again while any is left.
    pub(super) fn lot_to_see(
        &self,
        ctx: &Ctx,
        hh: &Household,
        (activity, r): (usize, &RecipeDef),
        (held, waiting): (f64, f64),
        spared: &dyn Fn(usize) -> bool,
        curious: &OnceCell<Option<usize>>,
    ) -> Option<f64> {
        let &(out, per) = r.outputs.first()?;
        let share = ctx.params.knowledge.trying.curious_share;
        if share <= 0.0 || held > 0.0 || per <= 0.0 || !made_to_see(&ctx.catalog.goods, r) {
            return None;
        }
        if waiting > 0.0 {
            return Some(waiting);
        }
        let day = ctx.now.day_index();
        (hh.tallies.hours_at(day, activity as u16) <= 0.0
            && *curious.get_or_init(|| self.good_to_see(ctx, hh)) == Some(out)
            && r.inputs.iter().all(|&(g, _)| spared(g)))
        .then(|| LOT_KG / per)
    }

    /// The good household `hh` is curious about this season, of those its members know how to
    /// make: in the share of seasons that sessions of trying are for curiosity's sake, one drawn
    /// from them all, those it has seen among them, so that each is come to once in a while.
    fn good_to_see(&self, ctx: &Ctx, hh: &Household) -> Option<usize> {
        let season = season_of(ctx.now.day_index());
        let mut draw = Rng64::from_key(&[ctx.seed, PURPOSE_LOT, hh.id.get(), season as u64]);
        if !draw.chance(ctx.params.knowledge.trying.curious_share) {
            return None;
        }
        let mut known: Vec<usize> = ctx
            .catalog
            .recipes
            .iter()
            .filter(|r| made_to_see(&ctx.catalog.goods, r))
            .filter(|r| r.technique.is_some_and(|t| self.known_at_home(hh, t)))
            .filter_map(|r| r.outputs.first().map(|o| o.0))
            .collect();
        known.sort_unstable();
        known.dedup();
        one_of(&known, draw.next_f64())
    }

    /// Why someone who tried lately does not try again yet: nothing came of it, if they found
    /// nothing by it, else that they tried.
    fn after_trying(&self, p: &Person) -> Reason {
        let found = p
            .knows
            .iter()
            .any(|k| k.known && k.source == KnowSource::Found && Some(k.since) >= p.tried);
        if found {
            Reason::TriedLately
        } else {
            Reason::NothingFound
        }
    }
}

/// The draws of person `p`'s next session, from when they last tried and the week: the same however
/// often they are asked in it.
fn session_draw(seed: u64, p: &Person, now: SimTime) -> Rng64 {
    Rng64::from_key(&[
        seed,
        PURPOSE_TRY,
        p.id.get(),
        p.tried.map_or(u64::MAX, |t| t.minutes() as u64),
        now.day_index().div_euclid(7) as u64,
    ])
}

/// Its key in the world's draws.
const PURPOSE_TRY: u64 = 0x7472_7969_6e67; // "trying"

/// The key of a season's curiosity about a good in the world's draws.
const PURPOSE_LOT: u64 = 0x6669_7273_746c_6f74; // "firstlot"

/// How much of a good is made to see what it is good for, kilograms: enough to work with, and no
/// more than a few armfuls of wood in the hungriest of them (a tuning value). Of what takes many
/// hours a kilogram, thread or cloth, one session makes what it can, and that is the lot: some is
/// then held, and it was worked at this season.
const LOT_KG: f64 = 1.0;

/// Whether recipe `r` makes a material or a fuel a small lot of could be made to see what it is
/// good for: by hand, of nothing eaten, with no setup that eats a kilnful of wood however little
/// is made, and not a money, which everyone knows the use of.
fn made_to_see(goods: &[GoodDef], r: &RecipeDef) -> bool {
    let eaten = |g: usize| goods[g].purpose == GoodUse::Food;
    r.tools.is_empty()
        && r.session_inputs.is_empty()
        && !r.inputs.iter().any(|&(g, _)| eaten(g))
        && r.outputs.first().is_some_and(|&(g, _)| {
            matches!(goods[g].purpose, GoodUse::Material | GoodUse::Fuel)
                && goods[g].money.is_none()
        })
}

/// A trouble a household has, of those it could try to find a way out of.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Trouble<'a> {
    /// Food spoiling before it is eaten: these goods.
    Spoiling(&'a [usize]),
    /// The hours a work takes.
    Work(usize),
    /// Going without a good it needs.
    Lack(usize),
    /// A harm that comes on it.
    Harm(Hazard),
    /// A want of theirs that nothing they have meets, or not for all of them (slice B05).
    Want(usize),
}

/// What a household's troubles are reckoned from: what it has and what it has been through, which
/// is all it knows. Nothing here asks what finding a way out would bring.
struct Troubles<'a> {
    people: &'a Population,
    hh: &'a Household,
    stores: &'a [f64],
    kcal_day: f64,
    day: i64,
}

impl Troubles<'_> {
    /// The troubles the household feels of those technique `t` might ease, and how hard each
    /// presses, 0 to 1.
    fn eased_by<'c>(&self, a: &Asking<'c>, t: usize) -> Vec<(Trouble<'c>, f64)> {
        let (params, catalog): (&PeopleParams, &'c Catalog) = (a.params, a.catalog);
        let def = &catalog.techniques[t];
        let k = &params.knowledge.trying;
        let felt = |trouble: Trouble<'c>, share: f64, least: f64| {
            Some((trouble, pressing(share, least, k.hard_share)?))
        };
        let work = def
            .answers
            .activities
            .iter()
            .filter_map(|&a| felt(Trouble::Work(a), self.hours_share(a), k.least_work_share));
        let lacks = def.answers.goods.iter().filter_map(|&g| {
            let share = k.lack_share * self.hh.tallies.lacked(self.day, g as u16);
            felt(Trouble::Lack(g), share, k.least_share)
        });
        let harms = def
            .answers
            .hazards
            .iter()
            .filter_map(|&z| felt(Trouble::Harm(z), self.harm_share(z), k.least_share));
        let wants = def.answers.wants.iter().filter_map(|&w| {
            let hours = self.people.unmet_hours(a, self.hh, self.stores, w);
            felt(Trouble::Want(w), self.beside_work(hours), k.least_share)
        });
        (!def.answers_spoilage.is_empty())
            .then(|| {
                let share = self.spoiling_share(params, catalog, &def.answers_spoilage);
                felt(
                    Trouble::Spoiling(&def.answers_spoilage),
                    share,
                    k.least_share,
                )
            })
            .flatten()
            .into_iter()
            .chain(work)
            .chain(lacks)
            .chain(harms)
            .chain(wants)
            .collect()
    }

    /// The techniques of `open` that could be found (`true` beside them) by practising work the
    /// household has done, however much of it: a few hours at one work give as much to wonder at as
    /// many at another, and by the hours all wonder would go to the day's longest chores.
    fn curious_about(&self, ctx: &Ctx, open: &[(usize, bool)]) -> Vec<usize> {
        let does = |t: usize| {
            let at = &ctx.catalog.techniques[t].tried_in;
            at.iter()
                .any(|&a| self.hh.tallies.hours_at(self.day, a as u16) > 0.0)
        };
        open.iter()
            .filter(|&&(t, can)| can && does(t))
            .map(|o| o.0)
            .collect()
    }

    /// The share of its food it would lose to `goods` spoiling: what would spoil against some days
    /// of eating.
    fn spoiling_share(&self, params: &PeopleParams, catalog: &Catalog, goods: &[usize]) -> f64 {
        let half = (params.decision.trip_half_worth_days * self.kcal_day).max(1.0);
        let kcal = crate::knowledge::spoiling_kcal(
            &catalog.goods,
            self.stores,
            self.hh.sheltered,
            self.kcal_day,
            goods,
        );
        kcal / (kcal + half)
    }

    /// The share of its hours of work that activity `a` takes, this season and last.
    fn hours_share(&self, a: usize) -> f64 {
        let t = &self.hh.tallies;
        t.hours_at(self.day, a as u16) / t.hours(self.day).max(LEAST_TALLIED_H)
    }

    /// The share of its life `hazard` takes: for illness and hunger, of its members' time; for fire
    /// and flood, what the year's losses cost it in work, against the work it does.
    fn harm_share(&self, hazard: Hazard) -> f64 {
        let t = &self.hh.tallies;
        let year = |day: i64| self.day - day < DAYS_PER_YEAR;
        let lost: f64 = match hazard {
            Hazard::Illness => return t.ill(self.day),
            Hazard::Hunger => return t.hungry(self.day),
            Hazard::Fire => {
                let losses = self.hh.fire_losses.iter();
                losses
                    .filter(|l| l.own && year(l.day))
                    .map(|l| f64::from(l.hours))
                    .sum()
            }
            Hazard::Flood => {
                let losses = self.hh.flood_losses.iter().filter(|l| year(l.day));
                // Food lost as the days of work it took to get: a day's food a day's work.
                let day_h = t.hours(self.day) / DAYS_OF_TWO_SEASONS;
                losses
                    .map(|l| {
                        f64::from(l.hours) + f64::from(l.kcal) / self.kcal_day.max(1.0) * day_h
                    })
                    .sum()
            }
        };
        self.beside_work(lost)
    }

    /// The share `hours` a year are of them and the household's own work of a year together.
    fn beside_work(&self, hours: f64) -> f64 {
        let worked = self.hh.tallies.hours(self.day).max(LEAST_TALLIED_H) * DAYS_PER_YEAR as f64
            / DAYS_OF_TWO_SEASONS;
        hours / (hours + worked)
    }
}

/// The techniques that might ease a trouble household `x`, holding `stores`, feels on `day`, each
/// with how hard the hardest of those troubles presses: what moves it to ask to be taught one
/// (slice B19), by the one measure that moves its people to try for one.
pub(super) fn might_ease(
    people: &Population,
    a: &Asking,
    x: &Household,
    stores: &[f64],
) -> Vec<(f64, usize)> {
    let (params, catalog, day) = (a.params, a.catalog, a.now.day_index());
    let troubles = Troubles {
        people,
        hh: x,
        stores,
        kcal_day: x.members.len() as f64 * params.household.daily_kcal_per_person,
        day,
    };
    (0..catalog.techniques.len())
        .filter_map(|t| {
            let presses = troubles.eased_by(a, t);
            let most = presses.into_iter().map(|e| e.1).reduce(f64::max)?;
            Some((most, t))
        })
        .collect()
}

/// Hours of work a household must have behind it before a work's share of them is what it seems:
/// some weeks of one person's. Before that a day's chore would look like a life's.
const LEAST_TALLIED_H: f64 = 200.0;

/// Days a household's tallies run over, on average: the last season and half of this one.
const DAYS_OF_TWO_SEASONS: f64 = 1.5 * DAYS_PER_YEAR as f64 / 4.0;
