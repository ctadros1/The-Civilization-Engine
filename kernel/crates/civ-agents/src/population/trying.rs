//! Trying toward a technique not known yet: which of a household's troubles makes an hour of trying
//! worth it, and how often (ADR-0008 §3; slice B06).

use civ_core::time::{DAYS_PER_YEAR, MINUTES_PER_DAY};
use civ_core::{Handle, Rng64, SimTime};

use super::{Ctx, LEAN_FUEL_DAYS, Population, energy_now, fuel_kg, fuel_per_day, stores_now};
use crate::history::Reason;
use crate::knowledge::{by_pressing, pressing};
use crate::params::{GoodUse, Hazard};
use crate::person::{Household, KnowSource, Person};
use crate::tallies::{LOOK_DAYS, Look};
use crate::{decide, make};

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

    /// What a look at household `x` finds today: each tool its work needs of which it has not one
    /// in working order, fuel when it has less than a day's, and the shares of its members ill and
    /// short of a day's food in their bodies.
    fn look_at(&self, ctx: &Ctx, x: &Household) -> Look {
        let (now, params, goods) = (ctx.now, ctx.params, &ctx.catalog.goods);
        let day = now.day_index();
        let stores = stores_now(x, now, params, goods);
        let members = || x.members.iter().filter_map(|&m| self.person(m));
        let ages: Vec<f64> = members().map(|p| p.age_years(now)).collect();
        let knows = |t: usize| members().any(|p| p.knows(t));
        let wants = make::tool_wants_for(ctx.catalog, &ages, params.family.independent_age, &knows);
        let held = |g: usize| stores.get(g).copied().unwrap_or(0.0);
        let mut lacked: Vec<u16> = (0..goods.len())
            .filter(|&g| wants[g] > 0.0 && make::tools_for(goods, g, &held) < 1.0)
            .map(|g| g as u16)
            .collect();
        let fuel_day = fuel_per_day(params, x.members.len(), day);
        if fuel_kg(&stores, goods) < LEAN_FUEL_DAYS * fuel_day
            && let Some(g) = goods.iter().position(|g| g.purpose == GoodUse::Fuel)
        {
            lacked.push(g as u16);
        }
        let share = |n: usize| n as f32 / x.members.len().max(1) as f32;
        let short = -params.household.daily_kcal_per_person;
        Look {
            lacked,
            ill: share(members().filter(|p| self.sickness.ill(p.id, day)).count()),
            hungry: share(
                members()
                    .filter(|p| energy_now(p, now, params) <= short)
                    .count(),
            ),
        }
    }

    /// Trying toward a technique that might ease a trouble at home (ADR-0008 §3; slice B06): the
    /// household `hh`, holding `stores` and eating `kcal_day` a day, tries at what presses it
    /// most of the troubles that something the person at `h` could find answers; which of those
    /// answers they happen on is a draw, since nobody who tries knows what there is to find. Some
    /// sessions are for curiosity's sake, at the work the household does, and some at what cannot
    /// come off yet; with no trouble and nothing they are curious about, none is held.
    /// `None` while they tried lately, the longer the less it presses.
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
        let knows = |t: usize| p.knows(t);
        let troubles = Troubles {
            hh,
            stores,
            kcal_day,
            day: now.day_index(),
        };
        // What this session is for, whatever the day brings: something tried for its own sake,
        // something that cannot come off yet, or a trouble with an answer they could find.
        let mut draw = session_draw(ctx.seed, p, now);
        let (curious, blind) = (draw.chance(t.curious_share), draw.chance(t.blind_share));
        let open: Vec<(usize, bool)> = (0..catalog.techniques.len())
            .filter(|&t| !p.knows(t))
            .map(|t| (t, crate::knowledge::could_find(catalog, t, &knows, stores)))
            .collect();
        let felt: Vec<(usize, bool, (Trouble, f64))> = open
            .iter()
            .filter_map(|&(t, can)| Some((t, can, troubles.eased_by(ctx, t)?)))
            .collect();
        // The trouble that presses most of those answered by what they could find (`can`) or not,
        // how hard, and its answers.
        let worst = |can: bool| {
            let among = || felt.iter().filter(|f| f.1 == can);
            let most = among()
                .map(|f| f.2)
                .reduce(|a, b| if b.1 > a.1 { b } else { a })?;
            let answers: Vec<usize> = among().filter(|f| f.2 == most).map(|f| f.0).collect();
            Some((most, answers))
        };
        let at_trouble = || {
            blind
                .then(|| worst(false))
                .flatten()
                .or_else(|| worst(true))
        };
        let pick = draw.next_f64();
        let (technique, pressing, why) = curious
            .then(|| troubles.curious_about(ctx, &open, pick))
            .flatten()
            .map(|t| {
                let presses = felt.iter().map(|f| f.2.1).fold(0.0, f64::max);
                (t, presses, Reason::Curiosity)
            })
            .or_else(|| {
                let ((trouble, pressing), answers) = at_trouble()?;
                let at = (pick * answers.len() as f64) as usize;
                let why = match trouble {
                    Trouble::Spoiling => Reason::Problem,
                    _ => Reason::Trouble,
                };
                Some((answers[at.min(answers.len() - 1)], pressing, why))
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

/// A trouble a household has, of those it could try to find a way out of.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Trouble {
    /// Food spoiling before it is eaten.
    Spoiling,
    /// The hours a work takes.
    Work(usize),
    /// Going without a good it needs.
    Lack(usize),
    /// A harm that comes on it.
    Harm(Hazard),
}

/// What a household's troubles are reckoned from: what it has and what it has been through, which
/// is all it knows. Nothing here asks what finding a way out would bring.
struct Troubles<'a> {
    hh: &'a Household,
    stores: &'a [f64],
    kcal_day: f64,
    day: i64,
}

impl Troubles<'_> {
    /// The trouble that presses the household most of those technique `t` might ease, and how hard,
    /// 0 to 1; `None` where it feels none of them.
    fn eased_by(&self, ctx: &Ctx, t: usize) -> Option<(Trouble, f64)> {
        let def = &ctx.catalog.techniques[t];
        let k = &ctx.params.knowledge.trying;
        let felt = |trouble: Trouble, share: f64, least: f64| {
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
        (!def.answers_spoilage.is_empty())
            .then(|| {
                let share = self.spoiling_share(ctx, &def.answers_spoilage);
                felt(Trouble::Spoiling, share, k.least_share)
            })
            .flatten()
            .into_iter()
            .chain(work)
            .chain(lacks)
            .chain(harms)
            .reduce(|a, b| if b.1 > a.1 { b } else { a })
    }

    /// One of the techniques of `open` that could be found (`true` beside them) by practising work
    /// the household has done, by the hours it gave that work, where `pick` falls among them.
    fn curious_about(&self, ctx: &Ctx, open: &[(usize, bool)], pick: f64) -> Option<usize> {
        let hours = |t: usize| -> f64 {
            let at = &ctx.catalog.techniques[t].tried_in;
            at.iter()
                .map(|&a| self.hh.tallies.hours_at(self.day, a as u16))
                .sum()
        };
        let by: Vec<(usize, f64)> = open
            .iter()
            .filter(|o| o.1)
            .map(|&(t, _)| (t, hours(t)))
            .filter(|&(_, h)| h > 0.0)
            .collect();
        let mut left = pick * by.iter().map(|x| x.1).sum::<f64>();
        for &(t, h) in &by {
            left -= h;
            if left < 0.0 {
                return Some(t);
            }
        }
        by.last().map(|x| x.0)
    }

    /// The share of its food it would lose to `goods` spoiling: what would spoil against some days
    /// of eating.
    fn spoiling_share(&self, ctx: &Ctx, goods: &[usize]) -> f64 {
        let half = (ctx.params.decision.trip_half_worth_days * self.kcal_day).max(1.0);
        let kcal = crate::knowledge::spoiling_kcal(
            &ctx.catalog.goods,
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
        let worked =
            t.hours(self.day).max(LEAST_TALLIED_H) * DAYS_PER_YEAR as f64 / DAYS_OF_TWO_SEASONS;
        lost / (lost + worked)
    }
}

/// Hours of work a household must have behind it before a work's share of them is what it seems:
/// some weeks of one person's. Before that a day's chore would look like a life's.
const LEAST_TALLIED_H: f64 = 200.0;

/// Days a household's tallies run over, on average: the last season and half of this one.
const DAYS_OF_TWO_SEASONS: f64 = 1.5 * DAYS_PER_YEAR as f64 / 4.0;
