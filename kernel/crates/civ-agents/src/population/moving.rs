//! Moving between settlements (M5a slice AN, ADR-0018 §5). A household reviews where it lives once
//! a year on a day of its own, and when an event prompts it (it formed): it weighs joining each
//! settlement it knows against staying, in points as its other choices are, and moves only when
//! the same place has won the content's number of reviews running (research 10-01 §2.3: a
//! sustained advantage, so households do not swing back and forth). A household out of food that
//! gives up (`departures`) reconsiders among staying, the places and the exits it knows
//! (`giving_up`), and a move it makes changes its residence on arrival. Moving is a household's: its people go together, take what they hold, and make camp
//! beside the other settlement's hearth as a sent family does; the ground, home and workshop they
//! leave stand as a household's that left (ADR-0007 §2 decides who works the ground next), but a
//! crop they sowed there and have not brought in is still theirs to come back and reap.

use super::giving_up::Reach;
use super::*;
use crate::ResidenceWhy;
use crate::places::{Leaning, PlaceHow};
use crate::wants::WantKind;
use civ_core::time::DAYS_PER_YEAR;

/// Purpose tag for the day of the year a household reviews where it lives.
pub const PURPOSE_REVIEW: u64 = 0x7265_7669_6577_3031; // "review01"
/// A waking day, minutes: what a day's travel is weighed as a share of (a design prior).
const WAKING_DAY_MIN: f64 = 16.0 * 60.0;

/// The home a household moving whole to a settlement will have ([`Population::home_to_come`]):
/// the id of the household it becomes there and the site of its door, metres.
#[derive(Clone, Copy, Debug)]
pub(super) struct NewHome {
    pub(super) id: PermanentId,
    pub(super) home: (f32, f32),
}

/// A giving-up move's arrival at a settlement (brief §9.3(b), §9.4): the home fixed on arrival,
/// to whose door the vehicles pulled there were counted as coming, and those vehicles.
#[derive(Clone, Copy, Debug)]
pub(super) struct Arrival<'a> {
    pub(super) home: NewHome,
    pub(super) vehicles: &'a [PermanentId],
}

/// Why a household's people cannot be known to walk to a place today ([`Population::walk_today`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum NoWalk {
    /// No walk joins their home and it today.
    Route,
    /// The search for one ran out of its budget first.
    Unknown,
}

/// What a household's members find at a settlement: close kin living there (outside the
/// household) and the familiarity and warmth of those they know there, summed.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Draw {
    pub(super) kin: usize,
    pub(super) known: f64,
}

impl Population {
    /// Households whose day of the year it is, or whom an event prompted, review where they live
    /// (ADR-0018 §5).
    pub(super) fn residence_reviews(&mut self, ctx: &mut Ctx, day: i64) {
        // A world of one settlement has nowhere to move to, but its households may still found
        // one (M5a slice AO).
        let hh = &self.hh_index;
        self.leanings.retain(|h, _| hh.contains_key(h));
        // A coalition whose organizing household is no more (it moved, or its people died) ends.
        for c in &mut self.coalitions {
            if c.fate == crate::places::CoalitionFate::Gathering && !hh.contains_key(&c.organizer) {
                c.fate = crate::places::CoalitionFate::Dissolved;
                c.ended = Some(day);
            }
        }
        let mut ids: Vec<PermanentId> = self
            .households
            .iter()
            .filter(|(_, x)| x.settlement.is_some() && !x.members.is_empty())
            .map(|(_, x)| x.id)
            .filter(|&h| {
                self.review_due.contains(&h)
                    || Rng64::from_key(&[ctx.seed, PURPOSE_REVIEW, h.get()]).next_u64()
                        % DAYS_PER_YEAR as u64
                        == day.rem_euclid(DAYS_PER_YEAR) as u64
            })
            .collect();
        ids.sort_unstable();
        self.review_due.clear();
        if ids.is_empty() {
            return;
        }
        self.refresh_kin();
        for h in ids {
            self.review_residence(ctx, h, day);
        }
    }

    /// Household `household` weighs moving to each settlement it knows, and founding one with
    /// others (M5a slice AO), against staying; a place that wins the content's number of reviews
    /// running is where it goes, and a plan to found that wins gathers its coalition.
    fn review_residence(&mut self, ctx: &mut Ctx, household: PermanentId, day: i64) {
        // Only places its people can walk to today are weighed (§9, "A residence move weighs
        // only places its people can walk to"): best first, each worth more than staying that no
        // walk can be known to reach is left out, and counted, until one can be walked to.
        let mut worth: Vec<(PermanentId, f64)> = self
            .move_worth(ctx, household)
            .into_iter()
            .filter(|&(_, v)| v > 0.0)
            .collect();
        worth.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        let mut best: Option<(PermanentId, f64)> = None;
        for (to, v) in worth {
            let Some(hearth) = ctx
                .land
                .settlements
                .iter()
                .find(|s| s.id == to)
                .map(|s| s.hearth_m)
            else {
                continue;
            };
            match self.walk_today(ctx, household, hearth) {
                Ok(()) => {
                    best = Some((to, v));
                    break;
                }
                Err(why) => {
                    if why == NoWalk::Route {
                        self.unwalked.moves_no_route += 1;
                        // Wanted across the water, if a river cuts the way (the ferry brief,
                        // stage 1), as a household giving up wants a move it cannot walk.
                        self.want_across_now(ctx, household, hearth, WantKind::Move, 0.0);
                    } else {
                        self.unwalked.moves_unknown += 1;
                    }
                }
            }
        }
        let best_move = best.map_or(0.0, |b| b.1);
        // A household going with another's coalition weighs no plan of its own to found, nor one
        // whose site its people cannot walk to today.
        let plan = (!self.going_with_another(household, household))
            .then(|| self.founding_plan(ctx, household, best_move))
            .flatten()
            .filter(|p| p.worth > best_move);
        let plan = match plan {
            Some(p) => match self.walk_today(ctx, household, p.site) {
                Ok(()) => Some(p),
                Err(NoWalk::Route) => {
                    self.unwalked.sites_no_route += 1;
                    None
                }
                Err(NoWalk::Unknown) => {
                    self.unwalked.sites_unknown += 1;
                    None
                }
            },
            None => None,
        };
        if let Some(plan) = plan {
            self.leanings.remove(&household);
            self.gather(ctx, household, plan, day);
            return;
        }
        self.give_up(ctx, household, day);
        let Some((to, _)) = best else {
            self.leanings.remove(&household);
            return;
        };
        let reviews = match self.leanings.get(&household) {
            Some(l) if l.settlement == to => l.reviews + 1,
            _ => 1,
        };
        if reviews >= ctx.params.moving.reviews.max(1) {
            self.leanings.remove(&household);
            // A move the raids heard of alone made worth it is flight (ADR-0023 §10).
            let pull = self.raid_pull(ctx, household, to);
            let why = if pull > 0.0 && best_move - pull <= 0.0 {
                ResidenceWhy::Fled
            } else {
                ResidenceWhy::Moved
            };
            // Word that it is going there (the destination-crowding calculation §3.3).
            self.going_word(ctx, household, to, day);
            self.relocate_as(ctx, household, to, why);
        } else {
            self.leanings.insert(
                household,
                Leaning {
                    settlement: to,
                    reviews,
                    day,
                },
            );
        }
    }

    /// What moving `household` to each settlement it knows would be worth against staying,
    /// points (ADR-0018 §5): kin and those known there against here, the food a member saw there
    /// against what they see at home, the grievances its members hold, the day's travel its
    /// members do against what a resident there does (M8b slice CR, second part), against the
    /// harvest its fields here should bring, the work of a new home and fields, and the walk
    /// there once.
    pub(super) fn move_worth(&self, ctx: &Ctx, household: PermanentId) -> Vec<(PermanentId, f64)> {
        let Some(x) = self.household(household) else {
            return Vec::new();
        };
        let Some(home) = x.settlement else {
            return Vec::new();
        };
        let mp = &ctx.params.moving;
        let draws = self.draws(ctx, household);
        let here = draws
            .iter()
            .find(|d| d.0 == home)
            .map_or(Draw::default(), |d| d.1);
        let fed_here = self.fed_share(ctx, home);
        let grievance = self.grievance_of(ctx, household);
        let sickness = self.sickness_believed(household, home);
        let stake = self
            .outlook(ctx, household)
            .map_or(0.0, |o| (o.harvest / o.year_need.max(1.0)).clamp(0.0, 1.0));
        let sat = |s: f64| s / (1.0 + s);
        let walk_here = self.travel.household_daily_minutes(household);
        let mut out = Vec::new();
        for k in self.known_places.of(household) {
            let Some(s) = ctx
                .land
                .settlements
                .iter()
                .find(|s| s.id == k.settlement && s.abandoned.is_none())
            else {
                continue;
            };
            let there = draws
                .iter()
                .find(|d| d.0 == s.id)
                .map_or(Draw::default(), |d| d.1);
            let fed = k.seen_food().map_or(0.0, |f| f64::from(f) - fed_here);
            let walk_h = self.walk_hours(ctx, home, s.id);
            let travel = walk_here
                .zip(self.travel.settlement_daily_minutes(s.id))
                .map_or(0.0, |(h, t)| (h - t) / WAKING_DAY_MIN);
            let worth = mp.w_kin * (there.kin as f64 - here.kin as f64)
                + mp.w_ties * (sat(there.known) - sat(here.known))
                + mp.w_fed * fed
                + mp.w_grievance * grievance
                + mp.w_sickness * sickness
                + self.raid_pull(ctx, household, s.id)
                + mp.w_walk * travel
                - mp.w_stake * stake
                - mp.cost
                - ctx.params.decision.w_walk_hour * walk_h;
            out.push((s.id, worth));
        }
        out
    }

    /// The raids `household`'s members heard of on settlement `at` (M6c slice BJ, ADR-0023
    /// §10): each a raid claim still news, counted once however many of them heard it.
    pub(super) fn raids_believed(&self, household: PermanentId, at: PermanentId) -> usize {
        let Some(x) = self.household(household) else {
            return 0;
        };
        let mut raids: Vec<u32> = x
            .members
            .iter()
            .flat_map(|&m| self.word.heard_by(m))
            .filter(|h| {
                self.word
                    .claim(h.claim)
                    .is_some_and(|c| c.kind == crate::word::ClaimKind::Raid && c.settlement == at)
            })
            .map(|h| h.claim)
            .collect();
        raids.sort_unstable();
        raids.dedup();
        raids.len()
    }

    /// What going from `household`'s home to `to` is worth for the raids its members heard of
    /// at each, points: `w_raids` for those at home against those there, each counted
    /// `n / (1 + n)`.
    fn raid_pull(&self, ctx: &Ctx, household: PermanentId, to: PermanentId) -> f64 {
        let Some(home) = self.household(household).and_then(|x| x.settlement) else {
            return 0.0;
        };
        let sat = |n: usize| n as f64 / (1.0 + n as f64);
        ctx.params.moving.w_raids
            * (sat(self.raids_believed(household, home)) - sat(self.raids_believed(household, to)))
    }

    /// What `household`'s members find at each settlement: close kin living there outside the
    /// household, and those they know there.
    fn draws(&self, ctx: &Ctx, household: PermanentId) -> Vec<(PermanentId, Draw)> {
        self.draws_toward(ctx, household, false)
    }

    /// [`Population::draws`]; with `pending`, those of a household that chose a move tonight
    /// count as living where it is going (the giving-up brief §3.3: chain migration, its residence
    /// changing only on arrival).
    pub(super) fn draws_toward(
        &self,
        ctx: &Ctx,
        household: PermanentId,
        pending: bool,
    ) -> Vec<(PermanentId, Draw)> {
        let Some(x) = self.household(household) else {
            return Vec::new();
        };
        let day = ctx.now.day_index();
        let lives_in = |q: PermanentId| {
            let p = self.person(q).filter(|p| p.household != household)?;
            if pending
                && let Some(crate::giving_up::MoveTo::Settlement(s)) =
                    self.moves.get(&p.household).map(|m| m.to)
            {
                return Some(s);
            }
            self.household(p.household).and_then(|h| h.settlement)
        };
        let mut out: Vec<(PermanentId, Draw)> = Vec::new();
        let mut add =
            |s: PermanentId, kin: usize, known: f64| match out.iter_mut().find(|e| e.0 == s) {
                Some(e) => {
                    e.1.kin += kin;
                    e.1.known += known;
                }
                None => out.push((s, Draw { kin, known })),
            };
        for &m in &x.members {
            for q in self.close_kin(m) {
                if let Some(s) = lives_in(q) {
                    add(s, 1, 0.0);
                }
            }
            for t in self.ties.of(m) {
                if let Some(s) = lives_in(t.to) {
                    add(s, 0, t.known_at(day, &ctx.params.ties));
                }
            }
        }
        out
    }

    /// The share of those living in `settlement` who are not going hungry (drawing on their
    /// body's reserve), as anyone living there sees.
    pub(super) fn fed_share(&self, ctx: &Ctx, settlement: PermanentId) -> f64 {
        let (mut all, mut fed) = (0u32, 0u32);
        for x in self.households_in(settlement) {
            for p in x.members.iter().filter_map(|&m| self.person(m)) {
                all += 1;
                if !may_eat_reserve(p, ctx.now, ctx.params) {
                    fed += 1;
                }
            }
        }
        if all == 0 {
            1.0
        } else {
            f64::from(fed) / f64::from(all)
        }
    }

    /// The most keenly felt grievance a member of `household` holds now, 0–1 (ADR-0016 §2).
    pub(super) fn grievance_of(&self, ctx: &Ctx, household: PermanentId) -> f64 {
        let Some(x) = self.household(household) else {
            return 0.0;
        };
        let (wp, day) = (&ctx.params.word, ctx.now.day_index());
        self.word
            .grievances
            .iter()
            // Outsiders who worked a place their polity claims are no reason to leave it.
            .filter(|g| x.members.contains(&g.holder) && g.wrong != crate::word::Wrong::Trespass)
            .map(|g| g.activation_on(day, wp.half_life(g.issue)))
            .fold(0.0, f64::max)
            .clamp(0.0, 1.0)
    }

    /// The share of settlement `home`'s households that household `household`'s members know had
    /// sickness lately, its own among them (M6a slice BA): the word of it they hold.
    pub(super) fn sickness_believed(&self, household: PermanentId, home: PermanentId) -> f64 {
        let Some(x) = self.household(household) else {
            return 0.0;
        };
        let mut sick: Vec<PermanentId> = x
            .members
            .iter()
            .flat_map(|&m| self.word.heard_by(m))
            .filter_map(|h| self.word.claim(h.claim))
            .filter(|c| c.kind == crate::word::ClaimKind::Sickness && c.settlement == home)
            .filter_map(|c| c.subject)
            .collect();
        if sick.is_empty() {
            return 0.0;
        }
        sick.sort_unstable();
        sick.dedup();
        let here = self
            .households
            .iter()
            .filter(|(_, y)| y.settlement == Some(home))
            .count()
            .max(1);
        (sick.len() as f64 / here as f64).clamp(0.0, 1.0)
    }

    /// Whether household `household`'s people can walk from its home to `at` today, by the route
    /// test a household giving up screens each plan by ([`Population::route_today`]); a walk of
    /// any length will do, as moving's weighing charges its length. One whose search runs out of
    /// its budget is not known to: giving up never makes such a move, but holds it.
    pub(super) fn walk_today(
        &mut self,
        ctx: &Ctx,
        household: PermanentId,
        at: (f32, f32),
    ) -> Result<(), NoWalk> {
        let Some(home) = self.household(household).map(|x| x.home) else {
            return Err(NoWalk::Route);
        };
        let key = (cell_of(ctx.map, home) as u32, cell_of(ctx.map, at) as u32);
        match self.route_today(ctx, key) {
            Ok((_, Reach::Unknown, _)) => Err(NoWalk::Unknown),
            Ok(_) => Ok(()),
            // The route test fails only for want of a route ([`crate::giving_up::ScreenFail::Route`]).
            Err(_) => Err(NoWalk::Route),
        }
    }

    /// Hours' walk from `from`'s hearth to `to`'s, as the straight line between them at the walking
    /// grid's top speed (`NavParams::top_speed_ms`): a lower bound on the walk, not a route. It
    /// reads an off-trail walk on the flat as about half as long as it is, and sees no water,
    /// flood or detour.
    fn walk_hours(&self, ctx: &Ctx, from: PermanentId, to: PermanentId) -> f64 {
        let at = |s: PermanentId| {
            ctx.land
                .settlements
                .iter()
                .find(|x| x.id == s)
                .map(|x| x.hearth_m)
        };
        let (Some(a), Some(b)) = (at(from), at(to)) else {
            return 0.0;
        };
        let metres = f64::from((a.0 - b.0).hypot(a.1 - b.1));
        metres / ctx.nav.params().top_speed_ms().max(0.1) / 3600.0
    }

    /// Household `from` moves to settlement `to` (ADR-0018 §5): its people form a household there
    /// with what it holds, camped beside the hearth as a sent family, and the household they leave
    /// is no more: its ground, home and workshop stand as a household's that left, and a crop it
    /// sowed and has not brought in is still its people's to reap ([`Population::crops_go_with`]).
    /// A household that moves so gives up on its home for want of food (research 05-06 §1.4:
    /// famine migration follows expected access to food): what it last saw of the food there is
    /// that none of it was its to eat.
    pub(super) fn relocate(&mut self, ctx: &mut Ctx, from: PermanentId, to: PermanentId) {
        self.relocate_seeing(ctx, from, to, ResidenceWhy::Moved, true, None);
    }

    /// What household `household` finds each settlement it knows worth over staying now: for
    /// tests.
    #[doc(hidden)]
    pub fn move_worth_for_tests(
        &self,
        ctx: &Ctx,
        household: PermanentId,
    ) -> Vec<(PermanentId, f64)> {
        self.move_worth(ctx, household)
    }

    /// [`Population::relocate`], for tests that need a household to move on a given day.
    #[doc(hidden)]
    pub fn relocate_for_tests(&mut self, ctx: &mut Ctx, from: PermanentId, to: PermanentId) {
        self.relocate(ctx, from, to);
    }

    /// [`Population::relocate`], its people's residence histories saying `why`; a household that
    /// goes to found a settlement (M5a slice AO) is told of in the coalition's entry, not its own.
    pub(super) fn relocate_as(
        &mut self,
        ctx: &mut Ctx,
        from: PermanentId,
        to: PermanentId,
        why: ResidenceWhy,
    ) {
        self.relocate_seeing(ctx, from, to, why, false, None);
    }

    /// Where household `from` would live on moving whole to settlement `to`: the id of the
    /// household it becomes, allocated now, and its home site, moved a little away from the
    /// hearth ([`Population::new_home_site`]); none where it cannot move there (it lives in no
    /// settlement or in `to` already, or `to` has no hearth).
    pub(super) fn home_to_come(
        &self,
        ctx: &mut Ctx,
        from: PermanentId,
        to: PermanentId,
    ) -> Option<NewHome> {
        let left = self.household(from).and_then(|x| x.settlement)?;
        let hearth = ctx
            .land
            .settlements
            .iter()
            .find(|s| s.id == to)
            .map(|s| s.hearth_m)?;
        if left == to {
            return None;
        }
        let id = ctx.ids.allocate();
        let home = self.new_home_site(ctx, hearth, Some(hearth), id);
        Some(NewHome { id, home })
    }

    /// [`Population::relocate_as`]; a household that gives up on its home (`gave_up`) keeps of
    /// its food that there was none for it, until a member sees it again. Given `arrival` (a
    /// giving-up move's), it becomes the household and takes the home fixed on arrival, and of
    /// its vehicles a way would bring, only those pulled there go (brief §9.4).
    pub(super) fn relocate_seeing(
        &mut self,
        ctx: &mut Ctx,
        from: PermanentId,
        to: PermanentId,
        why: ResidenceWhy,
        gave_up: bool,
        arrival: Option<Arrival<'_>>,
    ) {
        let now = ctx.now;
        let Some(left) = self.household(from).and_then(|x| x.settlement) else {
            return;
        };
        let (NewHome { id, home }, vehicles) = match arrival {
            Some(a) => (a.home, Some(a.vehicles)),
            None => match self.home_to_come(ctx, from, to) {
                Some(n) => (n, None),
                None => return,
            },
        };
        if left == to {
            return;
        }
        self.open_fires_on_leaving(ctx, from);
        self.settle_household(ctx, from);
        let Some(old) = self.household(from).cloned() else {
            return;
        };
        // What they see of the place they leave, their own household among its people. Giving
        // up on it, they judged that what they hold, what its households could spare and its
        // common store would not see them to their harvest: none of its food is theirs to eat.
        // And what its hosts could spare and its homes (the destination-crowding calculation
        // §3.2): giving up, none of it theirs, among the homes they leave; else as anyone living
        // there sees.
        let seen_left = if gave_up {
            crate::places::Impression {
                fed: 0.0,
                spare: Some(0.0),
                homes: self
                    .households_in(left)
                    .filter(|x| x.id != from && !x.members.is_empty())
                    .count() as u32,
                day: now.day_index(),
            }
        } else {
            self.settlement_account(ctx, left)
        };
        self.insert_household(Household {
            id,
            members: Vec::new(),
            home,
            settlement: Some(to),
            stores: old.stores.clone(),
            stores_at: now,
            // The wood of the dishes it skipped goes with the wood it carries (§8 21, third).
            fuel_credit_kg: old.fuel_credit_kg,
            water_l: 0.0,
            water_at: now,
            water_use_l: 0.0,
            water_walk_min: 0.0,
            known: Vec::new(),
            sheltered: false,
            keeping: crate::person::Keeping::empty(ctx.params.household.raised_store_factor),
            flows: Flows::default(),
            offers: Vec::new(),
            taste: old.taste,
            admired: old.admired,
            midden: crate::person::Midden::begun(now),
            flood_memory: crate::person::FloodMemory::default(),
            flood_losses: Vec::new(),
            ditch_worth: 0.0,
            fire_losses: Vec::new(),
            gave_way: Vec::new(),
            batches: Vec::new(),
            mill_seen: None,
            tallies: Default::default(),
        });
        // Its people and what they know of other places go with it; where they lived is now a
        // place they know.
        for &m in &old.members {
            if let Some(p) = self.person_mut(m) {
                p.household = id;
            }
            self.note_residence(m, Some(to), now, why);
        }
        if let Some(x) = self.household_mut(id) {
            x.members = old.members.clone();
        }
        self.sort_members(id);
        self.known_places.bring(from, id, Some(to));
        self.reports.bring(from, id, Some(to));
        self.known_places.forget(from);
        self.reports.forget(from);
        let day = now.day_index();
        self.known_places
            .learn(id, left, day, PlaceHow::Lived, None);
        // They lived there and saw how its people ate as they left: a place they know (ADR-0018
        // §5), with what they last saw of its food, as one they visited is.
        self.known_places.saw_on_leaving_as(id, left, seen_left);
        self.leanings.remove(&from);
        // The crops they sowed and have not brought in are still theirs to reap (research 05-06
        // §1.4, §5.3: return, with surviving property rights), as a crop stays at a review with
        // the household that put the work into it.
        self.crops_go_with(ctx, from, id);
        // Its boats and carts that a way would bring to the new home go with it (backlog D,
        // twenty-fifth item); on a giving-up move, only those pulled there (brief §9.4).
        self.vehicles_move(ctx, from, id, vehicles);
        self.vehicles_left_follow(from, Some(id));
        // The household they leave: its workshops close and its ground and home stand empty.
        if let Some(gone) = self.take_household(from) {
            self.homes_moved += 1;
            self.flows_gone.absorb(&gone.flows);
        }
        self.hand_over_land(ctx, from, None, false);
        // Whose what it leaves behind in the old household's name had been: its elder, who goes
        // with it (backlog D, twenty-third item).
        let elder = self.elder_of(id, ctx.now, ctx.params);
        self.note_gone(ctx, from, elder);
        self.review_land(ctx, left);
        self.review_land(ctx, to);
        let people = old.members.len() as u32;
        self.contacts
            .moved(day.div_euclid(DAYS_PER_YEAR), left, to, people);
        // What only they knew is lost where they lived, and what they know comes with them
        // (M5b slice AR).
        self.knowledge_crossed(ctx, &old.members, Some(left), Some(to), Some(from), true);
        let kind = match why {
            ResidenceWhy::Moved => ChronicleKind::Moved,
            ResidenceWhy::Fled => ChronicleKind::Fled,
            _ => return,
        };
        let name = ctx
            .land
            .settlements
            .iter()
            .find(|s| s.id == to)
            .map_or_else(String::new, |s| s.name.clone());
        self.chronicle_push(
            now,
            kind,
            old.members.clone(),
            Some(to),
            Some(home),
            f64::from(people),
            name,
        );
    }

    /// Where `id`, exiled from `home` and of household `household`, goes (M5a slice AN): the
    /// settlement their household knows whose kin, those they know and fed look draw them most,
    /// if any does.
    pub(super) fn exile_refuge(
        &self,
        ctx: &Ctx,
        id: PermanentId,
        household: PermanentId,
        home: PermanentId,
    ) -> Option<PermanentId> {
        let mp = &ctx.params.moving;
        let day = ctx.now.day_index();
        let fed_here = self.fed_share(ctx, home);
        let lives_in = |q: PermanentId| {
            self.person(q)
                .and_then(|p| self.household(p.household))
                .and_then(|h| h.settlement)
        };
        let kin = self.close_kin(id);
        let sat = |s: f64| s / (1.0 + s);
        self.known_places
            .of(household)
            .iter()
            .filter(|k| {
                k.settlement != home
                    && ctx
                        .land
                        .settlements
                        .iter()
                        .any(|s| s.id == k.settlement && s.abandoned.is_none())
            })
            .map(|k| {
                let kin_there = kin
                    .iter()
                    .filter(|&&q| lives_in(q) == Some(k.settlement))
                    .count();
                let known: f64 = self
                    .ties
                    .of(id)
                    .iter()
                    .filter(|t| lives_in(t.to) == Some(k.settlement))
                    .map(|t| t.known_at(day, &ctx.params.ties))
                    .sum();
                let fed = k.seen_food().map_or(0.0, |f| f64::from(f) - fed_here);
                let pull = mp.w_kin * kin_there as f64 + mp.w_ties * sat(known) + mp.w_fed * fed;
                (k.settlement, pull)
            })
            .filter(|&(_, pull)| pull > 0.0)
            .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))
            .map(|(s, _)| s)
    }

    /// `id`, exiled from household `from` (already out of the world's tables, as `p`), lives on
    /// in settlement `to` in a household of their own beside its hearth, with nothing but what
    /// their household knew of other places.
    pub(super) fn exile_to(
        &mut self,
        ctx: &mut Ctx,
        id: PermanentId,
        p: &Person,
        from: PermanentId,
        to: PermanentId,
    ) {
        let now = ctx.now;
        let Some(hearth) = ctx
            .land
            .settlements
            .iter()
            .find(|s| s.id == to)
            .map(|s| s.hearth_m)
        else {
            return;
        };
        let left = self.household(from).and_then(|x| x.settlement);
        let (taste, admired) = self
            .household(from)
            .map_or((Default::default(), None), |x| (x.taste, x.admired));
        let hh = ctx.ids.allocate();
        let home = self.new_home_site(ctx, hearth, Some(hearth), hh);
        self.insert_household(Household {
            id: hh,
            members: vec![id],
            home,
            settlement: Some(to),
            stores: vec![0.0; ctx.catalog.goods.len()],
            stores_at: now,
            fuel_credit_kg: 0.0,
            water_l: 0.0,
            water_at: now,
            water_use_l: 0.0,
            water_walk_min: 0.0,
            known: Vec::new(),
            sheltered: false,
            keeping: crate::person::Keeping::empty(ctx.params.household.raised_store_factor),
            flows: Flows::default(),
            offers: Vec::new(),
            taste,
            admired,
            midden: crate::person::Midden::begun(now),
            flood_memory: crate::person::FloodMemory::default(),
            flood_losses: Vec::new(),
            ditch_worth: 0.0,
            fire_losses: Vec::new(),
            gave_way: Vec::new(),
            batches: Vec::new(),
            mill_seen: None,
            tallies: Default::default(),
        });
        let mut person = p.clone();
        person.household = hh;
        person.partner = None;
        person.carrying = Default::default();
        person.pos = p.position_at(now.minutes() as f64);
        person.trip = None;
        self.insert_person(person);
        self.note_residence(id, Some(to), now, ResidenceWhy::Exiled);
        // What they know comes with them (M5b slice AR); its loss where they lived was noted as
        // they were sent away.
        self.knowledge_crossed(ctx, &[id], left, Some(to), None, false);
        self.known_places.bring(from, hh, Some(to));
        self.reports.bring(from, hh, Some(to));
        let day = now.day_index();
        if let Some(left) = left {
            self.known_places
                .learn(hh, left, day, PlaceHow::Lived, None);
            self.contacts
                .moved(day.div_euclid(DAYS_PER_YEAR), left, to, 1);
        }
        let name = ctx
            .land
            .settlements
            .iter()
            .find(|s| s.id == to)
            .map_or_else(String::new, |s| s.name.clone());
        self.chronicle_push(
            now,
            ChronicleKind::Moved,
            vec![id],
            Some(to),
            Some(home),
            1.0,
            name,
        );
        // They set out from where they stand, deciding afresh what to do.
        self.begin(ctx, id);
    }
}
