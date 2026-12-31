//! Where a household that gives up goes, slice 1 (`docs/briefs/giving-up-plans.md` §3.1–§3.5 with
//! the owner's choices of 2026-11-28, §9; ADR-0018 §3, §5 and ADR-0032 §1, §4 as amended that day).
//!
//! When its hazard of giving up fires (`departures`), a household reconsiders at midnight: it
//! weighs staying, going to each settlement it knows and leaving by each exit from the map it
//! knows. Every plan but staying passes a physical screen on today's walking grid (a route,
//! carrying its young and the walk's food and water, provisions, walkers who can make it); exits
//! are weighed only if no internal plan is believed viable; a survival screen drops plans far
//! worse than the best; and a fixed-temperature draw chooses among the rest. A move within a day's
//! light is walked the next day as an ordinary activity, *moving house*, and the household's
//! record, residence, land and carried goods change on arrival (§9.3(b)); one every member
//! abandoned on the way turns back. A move beyond a day's light is not made: the household stays,
//! held by the bound. Goods it cannot carry are left (§9.4(a)).

use super::*;
use crate::giving_up::{
    FoodBelief, MoveTo, Mover, MoverState, PendingMove, Pulled, ScreenFail, ScreenedOut, access,
    assign_pullers, carrying_kg, coverage, crop_year_start, food_belief, outside_belief,
    spare_belief, unknown_going,
};
use crate::places::ExitHow;
use crate::wants::WantKind;
use crate::word::{Claim, ClaimKind};
use seed_probe::{CfPlan, SEED_VARIANTS, SeedDecision};

/// Purpose tag for the draw among a reconsidering household's eligible plans.
pub const PURPOSE_PLAN: u64 = 0x706c_616e_7330_3031; // "plans001"
/// Purpose tag for the draw of whether an exit is told at the hearth.
pub const PURPOSE_EXIT: u64 = 0x6578_6974_7330_3031; // "exits001"
/// Purpose tag for a household's phase of the nights it may reconsider on its outlook.
pub const PURPOSE_OUTLOOK: u64 = 0x6f75_746c_6f6f_6b31; // "outlook1"

/// Whether household `household` may reconsider on its outlook on the night of day `day` (the
/// hungry-outlook brief, option (a)): only on the nights of its own phase of `period_days`
/// (`outlook_review_days`), a phase keyed on the world's seed and the household. The cool-down is
/// so a function of saved state and the day, with no date kept (ADR-0011 §4): a world loaded on
/// any night weighs alike, and nights it may weigh are `period_days` apart. A move makes a new
/// household and so a new phase: `departures` also waits `period_days` from when its people came
/// to live where they live (`lived_here_since`, from their saved residences).
pub fn outlook_night(seed: u64, household: PermanentId, day: i64, period_days: f64) -> bool {
    let period = period_days.round().max(1.0) as i64;
    let phase = (Rng64::from_key(&[seed, PURPOSE_OUTLOOK, household.get()]).next_u64()
        % period as u64) as i64;
    (day + phase).rem_euclid(period) == 0
}

/// Minutes a member who has arrived waits at the destination before looking again (a design
/// bound: the others come within the day).
const ARRIVED_WAIT_MIN: u32 = 30;

/// How far an exit known by sight may lie from another before it is a second one: the distance a
/// walk sees, in cells.
pub(super) fn exit_radius_cells(ctx: &Ctx) -> u32 {
    (f64::from(ctx.params.places.sight_m) / f64::from(ctx.map.cell_size_m).max(1e-3)).ceil() as u32
}

/// How far a plan's walk could be made today.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Reach {
    /// Routed, and within the day's bound.
    Within,
    /// Routed, beyond it.
    Beyond,
    /// The route search ran out of its budget: treated as beyond the bound (brief §3.2).
    Unknown,
}

/// A plan a reconsidering household weighed, once it passed the physical screen.
#[derive(Clone, Copy, Debug)]
struct Plan {
    /// Where it goes; none for staying.
    to: Option<MoveTo>,
    reach: Reach,
    /// Its walk at the slowest carrier's pace, minutes (none for staying).
    walk_min: f64,
    /// Its pessimistic coverage, its score (zero for staying) and whether it is believed viable.
    pess: f64,
    value: f64,
    viable: bool,
    /// Food it would carry first, kcal (the walk's and the horizon's), and water, kg.
    food_kcal: f64,
    water_kg: f64,
    /// The room it believes the place has for it (`R`, 1 for staying and an exit) and the worth
    /// of what it would leave, in shares of the horizon's need (`L`, 0 for staying): the
    /// destination-crowding calculation §2.2, §2.5.
    room: f64,
    left: f64,
    /// Seed it carries that the walk eats, kcal: where its food in hand falls short of the
    /// walk's food, after that food (§9, "The seed a move carries is walk food", 2026-12-18).
    walk_seed: f64,
}

/// A plan as a test sees it: where it goes (none for staying), whether it is within the day's
/// bound or of unknown reach, its pessimistic coverage, score and viability, and the chance the
/// draw gives it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlanView {
    pub to: Option<MoveTo>,
    pub within: bool,
    pub unknown: bool,
    pub walk_min: f64,
    pub pessimistic: f64,
    pub value: f64,
    pub viable: bool,
    pub share: f64,
    /// `R` and `L` (the destination-crowding calculation §2.2, §2.5).
    pub room: f64,
    pub left: f64,
    /// The seed its walk would eat, kcal (§9, "The seed a move carries is walk food").
    pub walk_seed: f64,
}

/// What a reconsidering household drew.
#[derive(Debug)]
pub(super) enum Drawn {
    /// Staying, and whether staying was its only feasible plan.
    Stay { trapped: bool },
    /// A plan beyond the day's bound: it stays tonight (brief §3.3, step 5).
    Held,
    /// A move within the bound, to a settlement or to an exit, with the seed its walk eats, kcal
    /// to each who goes.
    Go(PendingMove, Vec<(PermanentId, f64)>),
}

/// What a reconsidering weighed, for the counts reported.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Weighed {
    plans: u64,
    screened: ScreenedOut,
    exits_held_back: u64,
    survival_dropped: u64,
    /// Whether staying was its only feasible plan.
    trapped: bool,
}

/// Members of a household as a move would take them.
struct Party {
    /// Carriers: who, kcal a minute at the move's effort, energy now, body reserve, kcal.
    carriers: Vec<(PermanentId, f64, f64, f64)>,
    /// The carried: who, kcal a minute at rest, body mass, kg.
    carried: Vec<(PermanentId, f64, f64)>,
    /// The slowest carrier's walking-speed factor.
    pace: f64,
}

/// A motor cart's fuel for a trip, by good and kilograms; none for a vehicle pulled.
type Fuel = Option<(usize, f64)>;

/// A vehicle a moving household takes (brief §9.4): its id, its payload, kilograms, and a motor
/// cart's fuel for the trip.
type Taking = (PermanentId, f64, Fuel);

/// What a household holds for a move, read once.
struct Holding {
    /// Its food in hand (`F`: goods of purpose food not kept back, the set `stock_kcal` counts)
    /// by energy density, densest first: (good, kg, kcal a kg).
    food: Vec<(usize, f64, f64)>,
    /// Everything it holds, kilograms by good.
    stores: Vec<f64>,
    /// Whether each good is food in hand.
    in_hand: Vec<bool>,
    /// What each good costs it, hours of its own work a unit (`value.rs`: `own_costs_of`).
    costs: Vec<Option<f64>>,
    /// Its own food per hour of work, kcal (`r`: the best of its food goods' kcal a kilogram over
    /// their hours), 0 with none it can get by its own work.
    kcal_per_h: f64,
    /// Water it holds, litres.
    water_l: f64,
    members: usize,
    /// What its beasts would feed it killed, kcal (slice B20d): food it has wherever it goes, as
    /// they walk with it, but none on the way, as they are killed only where they are kept.
    herd_kcal: f64,
}

/// What a household believes of a settlement it weighs, beyond the share fed: what its hosts
/// could spare, kcal, and the claimants on it (`1 + Ĝ + Û`).
type Crowding = Option<(f64, f64)>;

/// The households going to settlements a household knows of (the destination-crowding
/// calculation §2.4): each by where it goes, the day it decided (none for kin who chose tonight)
/// and the one it is known by (its elder), and whether it lives in the household's settlement.
struct Going {
    to: PermanentId,
    day: Option<i64>,
    who: PermanentId,
    from_here: bool,
}

impl Population {
    /// The day household `household`'s people came to live where they live: the earliest of its
    /// members' latest residences (a member born or married in since does not move it), read from
    /// their saved records; none if no member is on record.
    pub(super) fn lived_here_since(&self, household: PermanentId) -> Option<i64> {
        let x = self.household(household)?;
        x.members
            .iter()
            .filter_map(|m| self.records.get(m)?.residence.last())
            .map(|s| s.since.day_index())
            .min()
    }

    /// The giving-up plans of tonight's households whose hazard fired, each with what staying
    /// covers of its need (`reach / wait`, as the hazard reckons it) and what its fields should
    /// bring over a year's need: reconsidered in id order, one that drew an exit weighed once
    /// more when the night's other choices are made (chain migration: kin who chose a move tonight
    /// count where they are going), and moves within the day's bound begun.
    pub(super) fn reconsider_all(&mut self, ctx: &Ctx, firing: &[(PermanentId, f64, f64)]) {
        let mut held: Vec<(PermanentId, f64, f64)> = Vec::new();
        for &(household, stay, stake) in firing {
            self.giving_up_tally.reconsidered += 1;
            self.refresh_kin();
            let (drawn, weighed) = self.reconsider(ctx, household, stay, stake, 0);
            self.count_weighed(weighed);
            match drawn {
                Drawn::Go(m, _) if matches!(m.to, MoveTo::Exit(_)) => {
                    held.push((household, stay, stake));
                }
                d => self.carry_out(ctx, household, d),
            }
        }
        for (household, stay, stake) in held {
            self.refresh_kin();
            let (drawn, _) = self.reconsider(ctx, household, stay, stake, 1);
            self.carry_out(ctx, household, drawn);
        }
    }

    fn count_weighed(&mut self, w: Weighed) {
        let t = &mut self.giving_up_tally;
        t.plans += w.plans;
        t.screened_out += w.screened.total();
        t.screened.add(&w.screened);
        // Trapped with nothing weighed: it knew no place to go and no exit.
        if w.trapped && w.plans == 0 {
            t.trapped_unaware += 1;
        }
        t.exits_held_back += w.exits_held_back;
        t.survival_dropped += w.survival_dropped;
    }

    /// Household `household` does what it drew.
    fn carry_out(&mut self, ctx: &Ctx, household: PermanentId, drawn: Drawn) {
        let across = matches!(drawn, Drawn::Go(..)) && self.member_across(ctx, household);
        let t = &mut self.giving_up_tally;
        match drawn {
            Drawn::Stay { trapped } => {
                t.stayed += 1;
                t.trapped += u64::from(trapped);
                self.tell_stayed(ctx, household, trapped);
            }
            Drawn::Held => t.held_by_bound += 1,
            // A household does not set off with a member across the water (the ferry brief
            // §7.6.4): it stays for now and weighs the move again when it next reconsiders.
            Drawn::Go(..) if across => t.held_across += 1,
            Drawn::Go(m, ration) => {
                match m.to {
                    MoveTo::Settlement(_) => t.chose_move += 1,
                    MoveTo::Exit(_) => t.chose_exit += 1,
                }
                t.vehicles_pulled += m.pulled.len() as u64;
                if let MoveTo::Settlement(s) = m.to {
                    self.going_word(ctx, household, s, m.day);
                }
                self.eat_seed_for_the_walk(ctx, household, &ration);
                self.moves.insert(household, m);
            }
        }
    }

    /// Word that household `household` decided on `day` to move to settlement `to` (the
    /// destination-crowding calculation §3.3): a Going claim, its elder its subject, held at first
    /// hand by every member.
    pub(super) fn going_word(
        &mut self,
        ctx: &Ctx,
        household: PermanentId,
        to: PermanentId,
        day: i64,
    ) {
        let Some(members) = self.household(household).map(|x| x.members.clone()) else {
            return;
        };
        let Some(elder) = self.elder_of(household, ctx.now, ctx.params) else {
            return;
        };
        let claim = self.word.make(Claim {
            fire: None,
            event: None,
            id: 0,
            kind: ClaimKind::Going,
            settlement: to,
            day,
            subject: Some(elder),
            grievance: None,
            suspected: None,
        });
        for m in members {
            self.word.hear(m, claim, day, None, Some(elder));
        }
    }

    /// The households household `household` knows to be going to a settlement (the
    /// destination-crowding calculation §2.4): the Going claims its members hold, not its own,
    /// and, on the second look (`pending`), the households of its members' kin and ties that
    /// chose a move tonight, as `draws_toward(pending)` counts them for support, each once. On
    /// the first look it knows nothing of tonight's choices, for crowding as for support. A
    /// household both heard going and choosing tonight is listed twice, once undated: its readers
    /// count each subject once of those newer than their impression, so word too old to count
    /// does not hide tonight's choice (§8 37, twenty-ninth).
    fn going_known(&self, ctx: &Ctx, household: PermanentId, pending: bool) -> Vec<Going> {
        let Some(x) = self.household(household) else {
            return Vec::new();
        };
        let (day, home) = (ctx.now.day_index(), x.settlement);
        let lives_here = |who: PermanentId| {
            self.person(who)
                .and_then(|p| self.household(p.household))
                .is_some_and(|h| h.settlement == home && home.is_some())
        };
        let mut out: Vec<Going> = Vec::new();
        let mut seen: Vec<u32> = Vec::new();
        for &m in &x.members {
            for h in self.word.heard_by(m) {
                let Some(c) = self.word.claim(h.claim) else {
                    continue;
                };
                if c.kind != ClaimKind::Going || seen.contains(&c.id) {
                    continue;
                }
                seen.push(c.id);
                let Some(who) = c.subject.filter(|s| !x.members.contains(s)) else {
                    continue;
                };
                out.push(Going {
                    to: c.settlement,
                    day: Some(c.day),
                    who,
                    from_here: lives_here(who),
                });
            }
        }
        // Kin and ties whose households chose a move tonight, known on the second look.
        if !pending {
            return out;
        }
        let mut tonight: Vec<PermanentId> = Vec::new();
        for &m in &x.members {
            let ties = self.ties.of(m).iter().map(|t| t.to);
            for q in self.close_kin(m).into_iter().chain(ties) {
                if let Some(p) = self.person(q).filter(|p| p.household != household)
                    && !tonight.contains(&p.household)
                {
                    tonight.push(p.household);
                }
            }
        }
        tonight.sort_unstable();
        for hh in tonight {
            let Some(MoveTo::Settlement(to)) =
                self.moves.get(&hh).filter(|m| m.day == day).map(|m| m.to)
            else {
                continue;
            };
            let Some(who) = self.elder_of(hh, ctx.now, ctx.params) else {
                continue;
            };
            out.push(Going {
                to,
                day: None,
                who,
                from_here: lives_here(who),
            });
        }
        out
    }

    /// Tells of household `household` reconsidering and staying (`trapped`: staying was all it
    /// could do), unless the chronicle told of it doing so within `stayed_told_days`: one entry
    /// for a spell of hunger. The chronicle is saved and walked back only over that window, so a
    /// world loaded mid-spell tells alike (ADR-0011 §4).
    fn tell_stayed(&mut self, ctx: &Ctx, household: PermanentId, trapped: bool) {
        let Some(x) = self.household(household) else {
            return;
        };
        let settlement = x.settlement;
        let Some(elder) = self.elder_of(household, ctx.now, ctx.params) else {
            return;
        };
        let today = ctx.now.day_index();
        let since = today - ctx.params.giving_up.stayed_told_days.ceil() as i64;
        let members = &x.members;
        let told = self
            .chronicle
            .iter()
            .rev()
            .take_while(|e| e.at.day_index() > since)
            .any(|e| {
                e.kind == ChronicleKind::Stayed
                    && e.people.first().is_some_and(|p| members.contains(p))
            });
        if told {
            return;
        }
        let name = ctx
            .land
            .settlements
            .iter()
            .find(|s| Some(s.id) == settlement)
            .map(|s| s.name.clone())
            .unwrap_or_default();
        let number = if trapped { 2.0 } else { 1.0 };
        self.chronicle_push(
            ctx.now,
            ChronicleKind::Stayed,
            vec![elder],
            settlement,
            None,
            number,
            name,
        );
    }

    /// Household `household` weighs its plans (brief §3.2–§3.3), on pass `pass` (0, or 1 for a
    /// second look once the night's others have chosen): staying covers `stay` of its need over
    /// the wait to its harvest, and its fields should bring `stake` of a year's need. What it drew
    /// and what it weighed.
    pub(super) fn reconsider(
        &mut self,
        ctx: &Ctx,
        household: PermanentId,
        stay: f64,
        stake: f64,
        pass: u64,
    ) -> (Drawn, Weighed) {
        let gp = &ctx.params.giving_up;
        let day = ctx.now.day_index();
        // The outlook's seed probe weighs alongside for a household that reckoned tonight.
        let probing = self.seed_probe.night_of(household);
        self.seed_probe.current = probing;
        self.seed_probe.refused_now = [0; 2];
        let (eligible, trapped, weighed, party, _) =
            self.weigh_plans(ctx, household, stay, stake, pass);
        let values: Vec<f64> = eligible.iter().map(|p| p.value).collect();
        let u = Rng64::from_key(&[ctx.seed, PURPOSE_PLAN, household.get(), day as u64, pass])
            .next_f64();
        let (k, _) = decide::choose_eligible(&values, gp.plan_temperature, u);
        let chosen = eligible[k];
        let drawn = match (chosen.to, chosen.reach, party) {
            (None, ..) => Drawn::Stay { trapped },
            (Some(_), Reach::Beyond | Reach::Unknown, _) => Drawn::Held,
            (Some(to), Reach::Within, Some(party)) => {
                let pulled: Vec<Pulled> = self
                    .pulling(ctx, household, &party, to)
                    .into_iter()
                    .map(|p| p.0)
                    .collect();
                let mut movers: Vec<Mover> = party
                    .carriers
                    .iter()
                    .map(|c| (c.0, true))
                    .chain(party.carried.iter().map(|c| (c.0, false)))
                    .map(|(person, carrier)| Mover {
                        person,
                        state: MoverState::Waiting,
                        carrier,
                    })
                    .collect();
                movers.sort_by_key(|m| m.person);
                // The seed the walk eats, shared by each one's burn over it.
                let burns: Vec<(PermanentId, f64)> = party
                    .carriers
                    .iter()
                    .map(|c| (c.0, c.1))
                    .chain(party.carried.iter().map(|c| (c.0, c.1)))
                    .collect();
                let all: f64 = burns.iter().map(|b| b.1).sum();
                let ration: Vec<(PermanentId, f64)> = if chosen.walk_seed > 0.0 && all > 0.0 {
                    burns
                        .iter()
                        .map(|&(who, burn)| (who, chosen.walk_seed * burn / all))
                        .collect()
                } else {
                    Vec::new()
                };
                Drawn::Go(
                    PendingMove {
                        to,
                        day,
                        pace: party.pace as f32,
                        food_kcal: chosen.food_kcal,
                        water_kg: chosen.water_kg as f32,
                        movers,
                        pulled,
                    },
                    ration,
                )
            }
            (Some(_), Reach::Within, None) => Drawn::Stay { trapped },
        };
        if probing.is_some() {
            let rule = match &drawn {
                Drawn::Stay { trapped: true } => SeedDecision::Trapped,
                Drawn::Stay { trapped: false } => SeedDecision::Stayed,
                Drawn::Held => SeedDecision::Held,
                Drawn::Go(m, _) => match m.to {
                    MoveTo::Settlement(_) => SeedDecision::Place,
                    MoveTo::Exit(_) => SeedDecision::Exit,
                },
            };
            let cf = match self.seed_probe.eligible.take() {
                Some(e) => e.map(|(plans, trapped)| {
                    let values: Vec<f64> = plans.iter().map(|p| p.value).collect();
                    let (k, _) = decide::choose_eligible(&values, gp.plan_temperature, u);
                    match plans.get(k) {
                        Some(p) if p.staying && trapped => SeedDecision::Trapped,
                        Some(p) if p.staying => SeedDecision::Stayed,
                        Some(p) if !p.within => SeedDecision::Held,
                        Some(p) if p.exit => SeedDecision::Exit,
                        Some(_) => SeedDecision::Place,
                        None => SeedDecision::NotWeighed,
                    }
                }),
                None => [SeedDecision::NotWeighed; SEED_VARIANTS],
            };
            let refused = self.seed_probe.refused_now;
            self.seed_probe.decide(household, rule, cf, refused);
        }
        self.seed_probe.current = None;
        self.seed_probe.last = None;
        (drawn, weighed)
    }

    /// The plans household `household` may draw among tonight (brief §3.2–§3.3, steps 1–3):
    /// staying and every plan that passed the physical screen, exits only if no internal plan is
    /// believed viable, less those the survival screen drops; whether staying was its only
    /// feasible plan; what it weighed; its members as a move would take them; and, of each plan
    /// that passed the physical screen, the kilograms of each good it would carry.
    #[allow(clippy::type_complexity)]
    fn weigh_plans(
        &mut self,
        ctx: &Ctx,
        household: PermanentId,
        stay: f64,
        stake: f64,
        pass: u64,
    ) -> (
        Vec<Plan>,
        bool,
        Weighed,
        Option<Party>,
        Vec<(MoveTo, Vec<f64>)>,
    ) {
        let gp = &ctx.params.giving_up;
        let (now, params) = (ctx.now, ctx.params);
        let day = now.day_index();
        let stay = stay.clamp(0.0, 1.0);
        let stake = stake.clamp(0.0, 1.0);
        let mut weighed = Weighed::default();
        let staying = Plan {
            to: None,
            reach: Reach::Within,
            walk_min: 0.0,
            pess: stay,
            value: 0.0,
            viable: stay >= gp.viable_coverage,
            food_kcal: 0.0,
            water_kg: 0.0,
            room: 1.0,
            left: 0.0,
            walk_seed: 0.0,
        };
        let mut loads: Vec<(MoveTo, Vec<f64>)> = Vec::new();
        // The outlook's seed probe's variants of each plan screened, in the plans' order.
        let mut cf: Vec<[Result<CfPlan, ScreenFail>; SEED_VARIANTS]> = Vec::new();
        let Some(x) = self.household(household) else {
            weighed.trapped = true;
            return (vec![staying], true, weighed, None, loads);
        };
        let (home, settlement) = (x.home, x.settlement);
        let move_def = ctx
            .catalog
            .activities
            .iter()
            .position(|a| a.behavior == Behavior::Move);
        let party = move_def.map(|d| self.party(ctx, household, ctx.catalog.activities[d].par));
        let holding = self.holding(ctx, household);
        let need_day = holding.members as f64 * params.household.daily_kcal_per_person;
        let horizon = self.horizon_days(ctx, household);
        let need = (need_day * horizon).max(1.0);
        // Support and safety, at home and at each place (kin and those known; raids believed).
        let sat = |s: f64| s / (1.0 + s);
        let draws = self.draws_toward(ctx, household, pass > 0);
        let draw_at = |s: PermanentId| {
            draws
                .iter()
                .find(|d| d.0 == s)
                .map_or((0, 0.0), |d| (d.1.kin, d.1.known))
        };
        let (support_home, raids_home) = match settlement {
            Some(s) => {
                let (kin, known) = draw_at(s);
                (
                    sat(kin as f64 + known),
                    sat(self.raids_believed(household, s) as f64),
                )
            }
            None => (0.0, 0.0),
        };
        let doy = civ_land::day_of_year(day);
        let sun = needs::daylight(params.latitude_deg, doy);
        let bound_min = (gp.walk_hours_day * 60.0).min((sun.1 - sun.0).max(0) as f64);
        let home_cell = cell_of(ctx.map, home) as u32;
        // The plans to go somewhere: each known settlement lived in, then (below) each known exit.
        let mut plans: Vec<Plan> = Vec::new();
        let places: Vec<crate::places::KnownPlace> = if settlement.is_some() {
            self.known_places.of(household).to_vec()
        } else {
            Vec::new()
        };
        // Who it believes is going where, and who it expects to go unheard (the
        // destination-crowding calculation §2.4): a share of the households short at home it has
        // not heard of, over the settlements it weighs.
        let lived_in = |s: PermanentId| {
            ctx.land
                .settlements
                .iter()
                .any(|x| x.id == s && x.abandoned.is_none())
        };
        let weighing = places.iter().filter(|k| lived_in(k.settlement)).count();
        let going = if weighing > 0 {
            self.going_known(ctx, household, pass > 0)
        } else {
            Vec::new()
        };
        let (short_home, own_homes) = settlement.map_or((0, 0), |s| {
            (
                self.village_food(ctx, s).1,
                self.households_in(s)
                    .filter(|x| !x.members.is_empty())
                    .count(),
            )
        });
        let own_short =
            stock_kcal(&holding.stores, &ctx.catalog.goods) + holding.herd_kcal < need_day;
        let mut heard_here: Vec<PermanentId> = going
            .iter()
            .filter(|g| g.from_here)
            .map(|g| g.who)
            .collect();
        heard_here.sort_unstable();
        heard_here.dedup();
        let unheard = unknown_going(gp, short_home, own_short, heard_here.len(), weighing);
        let year_start = ctx.catalog.crops.get(params.farm.crop).map(crop_year_start);
        let k_day = params.household.daily_kcal_per_person;
        for k in &places {
            let Some(hearth) = ctx
                .land
                .settlements
                .iter()
                .find(|s| s.id == k.settlement && s.abandoned.is_none())
                .map(|s| s.hearth_m)
            else {
                continue;
            };
            weighed.plans += 1;
            let (kin, known) = draw_at(k.settlement);
            let belief = food_belief(k, day, gp, year_start);
            let spare = spare_belief(k, day, gp, year_start, k_day, own_homes);
            // Those known to be going there since the newest impression of its spare: an earlier
            // party is in that impression already.
            let mut there: Vec<PermanentId> = going
                .iter()
                .filter(|g| g.to == k.settlement)
                .filter(|g| match (g.day, spare.newest) {
                    (Some(d), Some(t)) => d >= t - 1,
                    _ => true,
                })
                .map(|g| g.who)
                .collect();
            there.sort_unstable();
            there.dedup();
            let claimants = 1.0 + there.len() as f64 + unheard;
            let raids_there = sat(self.raids_believed(household, k.settlement) as f64);
            let worth = gp.w_support * (sat(kin as f64 + known) - support_home)
                + gp.w_safety * (raids_home - raids_there)
                - gp.w_stake * stake;
            let target = cell_of(ctx.map, hearth) as u32;
            let plan = self.screen(
                ctx,
                household,
                (home_cell, target, home, hearth),
                party.as_ref(),
                &holding,
                (
                    belief,
                    access(gp, kin, known),
                    Some((spare.kcal, claimants)),
                ),
                (stay, worth, need, bound_min),
                MoveTo::Settlement(k.settlement),
            );
            self.seed_screened(&plan, false, pass, &mut cf);
            match plan {
                Ok((p, load)) => {
                    loads.push((MoveTo::Settlement(k.settlement), load));
                    plans.push(p)
                }
                Err(why) => {
                    // No route there today: wanted across the water, if a river cuts the way (the
                    // ferry brief, stage 1).
                    if why == ScreenFail::Route && !self.seed_probe.dry {
                        self.want_across_now(ctx, household, hearth, WantKind::Move, 0.0);
                    }
                    weighed.screened.count(why)
                }
            }
        }
        // Off the map only when no internal plan is believed viable (brief §3.3, step 2): a place
        // beyond the bound, or one whose reachability is unknown, still counts.
        let internal_viable = staying.viable || plans.iter().any(|p| p.viable);
        let exits: Vec<u32> = self
            .known_places
            .exits_of(household)
            .iter()
            .map(|e| e.cell)
            .collect();
        if internal_viable {
            weighed.exits_held_back += exits.len() as u64;
        } else {
            let outside = outside_belief(gp);
            let worth =
                gp.w_support * (0.0 - support_home) + gp.w_safety * raids_home - gp.w_stake * stake;
            for cell in exits {
                weighed.plans += 1;
                let at = cell_centre(ctx.map, cell as usize);
                let plan = self.screen(
                    ctx,
                    household,
                    (home_cell, cell, home, at),
                    party.as_ref(),
                    &holding,
                    (outside, gp.stranger_access, None),
                    (stay, worth, need, bound_min),
                    MoveTo::Exit(cell),
                );
                self.seed_screened(&plan, true, pass, &mut cf);
                match plan {
                    Ok((p, load)) => {
                        loads.push((MoveTo::Exit(cell), load));
                        plans.push(p)
                    }
                    Err(why) => {
                        if why == ScreenFail::Route && !self.seed_probe.dry {
                            self.want_across_now(ctx, household, at, WantKind::Move, 0.0);
                        }
                        weighed.screened.count(why)
                    }
                }
            }
        }
        let trapped = plans.is_empty();
        weighed.trapped = trapped;
        // The survival screen, staying treated as any plan (brief §3.3, step 3), then the draw.
        let mut all = vec![staying];
        all.extend(plans);
        let facts: Vec<crate::giving_up::PlanFacts> = all
            .iter()
            .map(|p| crate::giving_up::PlanFacts {
                pessimistic: p.pess,
                viable: p.viable,
                exit: matches!(p.to, Some(MoveTo::Exit(_))),
            })
            .collect();
        let eligible: Vec<Plan> = crate::giving_up::eligible(&facts, gp.survival_margin)
            .into_iter()
            .map(|i| all[i])
            .collect();
        weighed.survival_dropped = (all.len() - eligible.len()) as u64;
        self.seed_weighed(ctx, household, pass, &cf, !internal_viable);
        (eligible, trapped, weighed, party, loads)
    }

    /// The route test of a plan's physical screen (brief §3.2): the walk people would take today
    /// from cell `from` to cell `to`, as its walking seconds at a speed factor of 1, whether it
    /// was found ([`Reach::Within`], the day's bound not yet weighed) or the search ran out of its
    /// budget first ([`Reach::Unknown`]), and whether it passes a river or a lake; or
    /// [`ScreenFail::Route`] where no walk joins them today. A household giving up screens each
    /// plan by it, one reviewing where it lives each settlement it weighs, and one reviewing its
    /// offers the door of each errand to sell it would run.
    pub(super) fn route_today(
        &mut self,
        ctx: &Ctx,
        (from, to): (u32, u32),
    ) -> Result<(f64, Reach, bool), ScreenFail> {
        if from == to {
            return Ok((0.0, Reach::Within, false));
        }
        self.sync_routes(ctx);
        let cache_max = ROUTE_CACHE_MAX.max(ROUTE_CACHE_PER_PERSON * self.people.len());
        let key = (from, to);
        let kept = self.routes.contains_key(&key) || self.routes_old.contains_key(&key);
        match self.route_between(ctx, key, cache_max) {
            (Some(route), _) => {
                let wet = route.0.iter().any(|&p| {
                    let w = ctx.map.water[cell_of(ctx.map, p)];
                    w == civ_world::WATER_RIVER || w == civ_world::WATER_LAKE
                });
                Ok((
                    f64::from(route.1.last().copied().unwrap_or(0.0)),
                    Reach::Within,
                    wet,
                ))
            }
            (None, true) => Ok((0.0, Reach::Unknown, false)),
            (None, false) if !kept => Err(ScreenFail::Route),
            (None, false) => {
                // A route kept as none says nothing of why. The search that found none ran out of
                // its budget where the two join, and learnt that no walk goes where they do not
                // ([`NavGrid::joined`]): the answer it gave then.
                let (from, to) = (from as usize, to as usize);
                if ctx.nav.joined(&ctx.map.elevation, from, to) {
                    Ok((0.0, Reach::Unknown, false))
                } else {
                    Err(ScreenFail::Route)
                }
            }
        }
    }

    /// The outlook's seed probe weighs household `n.household`, which reconsiders tonight under a
    /// variant and not under the rule, as it would under that variant (read only): its plans
    /// screened with routes read without keeping them and no want recorded, the variant's plans
    /// eligible, and the draw keyed as tonight's first look would key it.
    pub(super) fn seed_dry_weigh(&mut self, ctx: &Ctx, n: seed_probe::SeedNight) {
        let gp = &ctx.params.giving_up;
        let day = ctx.now.day_index();
        self.seed_probe.current = Some(n);
        self.seed_probe.dry = true;
        let _ = self.weigh_plans(ctx, n.household, n.stay[0], n.stake, 0);
        let u =
            Rng64::from_key(&[ctx.seed, PURPOSE_PLAN, n.household.get(), day as u64, 0]).next_f64();
        if let Some(e) = self.seed_probe.eligible.take() {
            for (v, (plans, trapped)) in e.into_iter().enumerate() {
                let Some(why) = n.cf[v] else {
                    continue;
                };
                let values: Vec<f64> = plans.iter().map(|p| p.value).collect();
                let (k, _) = decide::choose_eligible(&values, gp.plan_temperature, u);
                let d = match plans.get(k) {
                    Some(p) if p.staying && trapped => SeedDecision::Trapped,
                    Some(p) if p.staying => SeedDecision::Stayed,
                    Some(p) if !p.within => SeedDecision::Held,
                    Some(p) if p.exit => SeedDecision::Exit,
                    Some(_) => SeedDecision::Place,
                    None => SeedDecision::NotWeighed,
                };
                self.seed_probe.variant_weighed.push((
                    v,
                    n.household,
                    why,
                    n.food_days,
                    n.seed_days,
                    d,
                ));
            }
        }
        self.seed_probe.dry = false;
        self.seed_probe.current = None;
        self.seed_probe.last = None;
    }

    /// The outlook's seed probe's variants of the plan just screened, `exit` or not, on pass
    /// `pass` (read only): what the screen found under each, the rule's failure where it failed
    /// before the variants differ; a refusal at the provisions screen that seed would pass is
    /// counted.
    fn seed_screened<T>(
        &mut self,
        rule: &Result<T, ScreenFail>,
        exit: bool,
        pass: u64,
        cf: &mut Vec<[Result<CfPlan, ScreenFail>; SEED_VARIANTS]>,
    ) {
        if self.seed_probe.current.is_none() {
            return;
        }
        let found = self.seed_probe.last.take();
        let v = match (rule, found) {
            (_, Some(v)) => v,
            (Err(why), None) => [Err(*why); SEED_VARIANTS],
            (Ok(_), None) => {
                self.seed_probe.mismatched += 1;
                [Err(ScreenFail::Walkers); SEED_VARIANTS]
            }
        };
        if let Err(ScreenFail::Provisions) = rule
            && !self.seed_probe.dry
        {
            let k = usize::from(exit);
            if pass == 0 {
                self.seed_probe.provisions_refused[k] += 1;
            }
            if v[0].is_ok() {
                if pass == 0 {
                    self.seed_probe.provisions_seed_pass[k] += 1;
                }
                self.seed_probe.refused_now[k] += 1;
            }
        }
        cf.push(v);
    }

    /// The outlook's seed probe's plans eligible under each variant (read only), as
    /// `weigh_plans` makes the rule's: staying at the variant's coverage, the settlements, and
    /// exits only if no internal plan is believed viable (`rule_exits`: the rule screened them),
    /// then the survival screen. A household first refused at the
    /// provisions screen for want of seed counted is kept to be followed.
    fn seed_weighed(
        &mut self,
        ctx: &Ctx,
        household: PermanentId,
        pass: u64,
        cf: &[[Result<CfPlan, ScreenFail>; SEED_VARIANTS]],
        rule_exits: bool,
    ) {
        let Some(night) = self.seed_probe.current else {
            return;
        };
        let exits_known = self.known_places.exits_of(household).len();
        let gp = &ctx.params.giving_up;
        let mut unscreened = 0;
        let eligible: [(Vec<CfPlan>, bool); SEED_VARIANTS] = std::array::from_fn(|v| {
            let stay = night.stay[v];
            let staying = CfPlan {
                staying: true,
                exit: false,
                within: true,
                pess: stay,
                value: 0.0,
                viable: stay >= gp.viable_coverage,
            };
            let ok = |exit: bool| {
                cf.iter()
                    .filter_map(move |c| c[v].ok())
                    .filter(move |p| p.exit == exit)
            };
            let mut plans: Vec<CfPlan> = ok(false).collect();
            let internal_viable = staying.viable || plans.iter().any(|p| p.viable);
            if !internal_viable {
                if rule_exits {
                    plans.extend(ok(true));
                } else if exits_known > 0 {
                    unscreened += 1;
                }
            }
            let trapped = plans.is_empty();
            let mut all = vec![staying];
            all.extend(plans);
            let facts: Vec<crate::giving_up::PlanFacts> = all
                .iter()
                .map(|p| crate::giving_up::PlanFacts {
                    pessimistic: p.pess,
                    viable: p.viable,
                    exit: p.exit,
                })
                .collect();
            let eligible = crate::giving_up::eligible(&facts, gp.survival_margin)
                .into_iter()
                .map(|i| all[i])
                .collect();
            (eligible, trapped)
        });
        self.seed_probe.exits_unscreened += unscreened;
        self.seed_probe.eligible = Some(eligible);
        if pass == 0
            && !self.seed_probe.dry
            && self.seed_probe.refused_now.iter().any(|&n| n > 0)
            && !self.seed_probe.refused.iter().any(|r| r.0 == household)
            && let Some(x) = self.household(household)
        {
            let members = x.members.clone();
            self.seed_probe
                .refused
                .push((household, ctx.now.day_index(), members));
        }
    }

    /// The physical screen of a plan to go from `home` (cell `from`) to `at` (cell `to`) and, if
    /// it passes, the plan, else the first test it failed (brief §3.2): a route today, then
    /// carrying, provisions and walkers fit for it; the household's `belief` of the share fed
    /// there, its access to others' spare and, at a settlement, the spare believed there and the
    /// claimants on it (the destination-crowding calculation §2.2; none for an exit); staying's
    /// coverage `stay`, the plan's other `worth`, the horizon's `need`, kcal, and the day's bound,
    /// minutes. With the plan, the kilograms of each good it would carry.
    #[allow(clippy::too_many_arguments)]
    fn screen(
        &mut self,
        ctx: &Ctx,
        household: PermanentId,
        (from, to, home, at): (u32, u32, (f32, f32), (f32, f32)),
        party: Option<&Party>,
        holding: &Holding,
        (belief, access, crowding): (FoodBelief, f64, Crowding),
        (stay, worth, need, bound_min): (f64, f64, f64, f64),
        dest: MoveTo,
    ) -> Result<(Plan, Vec<f64>), ScreenFail> {
        let gp = &ctx.params.giving_up;
        let party = party.ok_or(ScreenFail::Walkers)?;
        if party.carriers.is_empty() {
            return Err(ScreenFail::Walkers);
        }
        // The route: walking seconds at a speed factor of 1, and whether it passes water.
        let (seconds, reach, water_on_way) = if self.seed_probe.dry && from != to {
            // The outlook's seed probe weighing a household the rule did not: read only.
            match self.route_read_only(ctx, (from, to)) {
                (Some((seconds, wet)), _) => (seconds, Reach::Within, wet),
                (None, true) => (0.0, Reach::Unknown, false),
                (None, false) => return Err(ScreenFail::Route),
            }
        } else {
            self.route_today(ctx, (from, to))?
        };
        let pace = party.pace.max(0.05);
        let walk_min = match reach {
            // Reachability unknown: the straight line at the top speed, a lower bound.
            Reach::Unknown => {
                let metres = f64::from((at.0 - home.0).hypot(at.1 - home.1));
                metres / ctx.params.nav.top_speed_ms().max(0.1) / 60.0 / pace
            }
            _ => seconds / 60.0 / pace,
        };
        let reach = match reach {
            Reach::Within if walk_min > bound_min => Reach::Beyond,
            r => r,
        };
        // The walk's food: everyone's burn over it, carriers at the move's effort.
        let walk_kcal: f64 = party.carriers.iter().map(|c| c.1).sum::<f64>() * walk_min
            + party.carried.iter().map(|c| c.1).sum::<f64>() * walk_min;
        // Water for the walk, carried unless the way passes a river or a lake.
        let water_need =
            holding.members as f64 * ctx.params.household.water_l_per_person_day * walk_min
                / 1440.0;
        let water_kg = if water_on_way { 0.0 } else { water_need };
        if water_kg > holding.water_l + 1e-9 {
            return Err(ScreenFail::Water);
        }
        // Carrying: the carried, the water and a driven motor cart's fuel for the trip first,
        // then food, densest first; on the backs of those not pulling a vehicle and in the
        // vehicles pulled or driven (brief §9.4).
        let bodies: f64 = party.carried.iter().map(|c| c.2).sum();
        let pulling = self.pulling(ctx, household, party, dest);
        let payloads: Vec<f64> = pulling.iter().map(|p| p.1).collect();
        let fuel_kg: f64 = pulling.iter().filter_map(|p| p.2).map(|f| f.1).sum();
        let mut room = carrying_kg(
            party.carriers.len(),
            &payloads,
            ctx.params.household.carry_kg,
        ) - bodies
            - water_kg
            - fuel_kg;
        if room < 0.0 {
            return Err(ScreenFail::Carry);
        }
        // The load, as arrival keeps it (the destination-crowding calculation §4.1): a driven
        // motor cart's fuel; then food in hand, densest first, up to the walk's and the horizon's
        // need; then everything else, seed among it, by worth a kilogram, dearest first.
        let stores = &holding.stores;
        let mut kept = beasts_walk(&ctx.catalog.goods, stores);
        for (g, kg) in pulling.iter().filter_map(|p| p.2) {
            if let Some(&held) = stores.get(g) {
                kept[g] += kg.min(held - kept[g]).max(0.0);
            }
        }
        // The outlook's seed probe reloads from here (read only).
        let probe_from = self.seed_probe.current.map(|_| (room, kept.clone()));
        let mut carried_kcal = 0.0;
        let mut kcal_left = walk_kcal + need;
        for &(g, kg, kcal_kg) in &holding.food {
            if room <= 0.0 || kcal_left <= 0.0 {
                break;
            }
            let take = (kg - kept[g]).min(room).min(kcal_left / kcal_kg).max(0.0);
            kept[g] += take;
            carried_kcal += take * kcal_kg;
            kcal_left -= take * kcal_kg;
            room -= take;
        }
        let worth_kg = |g: usize| holding.costs.get(g).copied().flatten().unwrap_or(0.0);
        let mut rest: Vec<usize> = (0..stores.len())
            .filter(|&g| stores[g] - kept[g] > 0.0)
            .collect();
        rest.sort_by(|&a, &b| worth_kg(b).total_cmp(&worth_kg(a)).then(a.cmp(&b)));
        for g in rest {
            if room <= 0.0 {
                break;
            }
            let take = (stores[g] - kept[g]).min(room);
            kept[g] += take;
            room -= take;
        }
        // What it would leave of goods other than food in hand, at its own hours a kilogram and
        // its own food per hour, in shares of the horizon's need (§2.5); food in hand left counts
        // once, in coverage.
        let left: f64 = (0..stores.len())
            .filter(|&g| !holding.in_hand[g])
            .map(|g| (stores[g] - kept[g]).max(0.0) * worth_kg(g))
            .sum::<f64>()
            * holding.kcal_per_h
            / need;
        if let (Some(night), Some((room0, kept0))) = (self.seed_probe.current, probe_from) {
            let cf = seed_variants(
                ctx,
                holding,
                party,
                (room0, kept0),
                (&kept, carried_kcal, left),
                (walk_kcal, walk_min, need, reach, dest),
                (belief, access, crowding),
                (night, worth),
            );
            self.seed_probe.last = Some(cf);
        }
        // The seed it carries is walk food where its food in hand falls short, eaten after that
        // food, and counted nowhere else (§9, "The seed a move carries is walk food").
        let walk_seed = if carried_kcal + 1e-9 < walk_kcal {
            let goods = &ctx.catalog.goods;
            let seed: f64 = (0..stores.len())
                .filter_map(|g| {
                    let d = goods.get(g).filter(|d| is_seed(d))?;
                    Some(kept[g] * d.kcal_per_kg)
                })
                .sum();
            seed.min(walk_kcal - carried_kcal)
        } else {
            0.0
        };
        if carried_kcal + walk_seed + 1e-9 < walk_kcal {
            return Err(ScreenFail::Provisions);
        }
        // Walkers who can make it: none past `collapse_depletion` by the walk's end.
        let collapses = party.carriers.iter().any(|&(_, burn, energy, reserve)| {
            reserve > 0.0 && (burn * walk_min - energy) / reserve > gp.collapse_depletion
        });
        if collapses {
            return Err(ScreenFail::Collapse);
        }
        // Coverage, at the belief's mean and at its pessimistic reading, each times the room
        // believed there for its gap (the destination-crowding calculation §2.2); the walk's food
        // is charged once, here (brief §3.3).
        let own = (carried_kcal + walk_seed + holding.herd_kcal - walk_kcal) / need;
        let r_d = crowding.map_or(1.0, |(spare, claimants)| {
            crate::giving_up::room(spare, claimants, (1.0 - own).max(0.0) * need)
        });
        let expected = coverage(own, belief.mean * r_d, access);
        let pess = coverage(own, belief.quantile(gp.viable_quantile) * r_d, access);
        Ok((
            Plan {
                to: Some(dest),
                reach,
                walk_min,
                pess,
                value: expected - stay + worth - gp.w_left * left,
                viable: pess >= gp.viable_coverage,
                food_kcal: walk_kcal + need,
                water_kg,
                room: r_d,
                left,
                walk_seed,
            },
            kept,
        ))
    }

    /// Household `household`, having decided to move, takes for the road the seed its walk eats
    /// (§9, "The seed a move carries is walk food", 2026-12-18): `ration`, kcal to each who goes,
    /// each no more than their body can yet hold, is taken from its seed, by good in catalogue
    /// order, eaten and credited to them. Nothing where its food in hand covers the walk. It is
    /// eaten as the household sets out, as `PendingMove` keeps no seed apart for the road.
    fn eat_seed_for_the_walk(
        &mut self,
        ctx: &Ctx,
        household: PermanentId,
        ration: &[(PermanentId, f64)],
    ) {
        let (now, params, goods) = (ctx.now, ctx.params, &ctx.catalog.goods);
        let most = params.energy.max_surplus_kcal;
        let eats: Vec<(PermanentId, f64)> = ration
            .iter()
            .map(|&(who, kcal)| {
                let room = self
                    .person(who)
                    .map_or(0.0, |p| (most - f64::from(p.energy_kcal)).max(0.0));
                (who, kcal.min(room).max(0.0))
            })
            .collect();
        let want: f64 = eats.iter().map(|e| e.1).sum();
        if want <= 0.0 {
            return;
        }
        let Some(&hh) = self.hh_index.get(&household) else {
            return;
        };
        let Some(x) = self.households.get_mut(hh) else {
            return;
        };
        let members = x.members.len().max(1);
        x.settle_stores(now, goods, &home_hearth(params, members));
        x.stores.resize(goods.len(), 0.0);
        let before = x.stores.clone();
        let mut left = want;
        for (g, d) in goods.iter().enumerate() {
            if left <= 0.0 || !is_seed(d) {
                continue;
            }
            let kg = x.stores[g].max(0.0).min(left / d.kcal_per_kg);
            x.stores[g] -= kg;
            left -= kg * d.kcal_per_kg;
        }
        x.flows
            .add_changes(&before, &x.stores, Flow::Eaten, Flow::Eaten);
        let eaten: Vec<(usize, f64, f64)> = before
            .iter()
            .zip(&x.stores)
            .enumerate()
            .filter(|(_, (b, a))| *b > *a)
            .map(|(g, (b, a))| (g, b - a, *b))
            .collect();
        let share = ((want - left) / want).clamp(0.0, 1.0);
        let loaded = self.contagion.food_loaded();
        let mut stock: Vec<(usize, f64, f64)> = eaten;
        for &(who, kcal) in &eats {
            if let Some(p) = self.person_mut(who) {
                p.energy_kcal = (f64::from(p.energy_kcal) + kcal * share).min(most) as f32;
            }
            // What of each seed each ate, and its stock before, for what the food carries.
            if loaded && kcal > 0.0 {
                let part = kcal / want;
                let theirs: Vec<(usize, f64, f64)> =
                    stock.iter().map(|&(g, kg, b)| (g, kg * part, b)).collect();
                self.food_eaten(who, household, &theirs);
                for (s, t) in stock.iter_mut().zip(&theirs) {
                    s.2 -= t.1;
                }
            }
        }
    }

    /// Household `household`'s members as a move would take them, carriers at `move_par`:
    /// carried if under the walking age, ill, hurt, or past the depletion a walker collapses at.
    fn party(&self, ctx: &Ctx, household: PermanentId, move_par: f64) -> Party {
        let (now, params) = (ctx.now, ctx.params);
        let gp = &params.giving_up;
        let day = now.day_index();
        let mut party = Party {
            carriers: Vec::new(),
            carried: Vec::new(),
            pace: 1.0,
        };
        let Some(x) = self.household(household) else {
            return party;
        };
        let mut slowest = f64::INFINITY;
        for p in x.members.iter().filter_map(|&m| self.person(m)) {
            let age = p.age_years(now);
            let laid_up = self.sickness.ill(p.id, day)
                || self.order.hurt_until(p.id).is_some_and(|d| d >= day);
            if age < gp.walking_age_years
                || laid_up
                || depleted(p, now, params) >= gp.collapse_depletion
            {
                let mass = needs::mass_kg(&params.energy, p.sex, age);
                let burn = f64::from(burn_rate(p, now, params, gp.carried_par));
                party.carried.push((p.id, burn, mass));
            } else {
                let burn = f64::from(burn_rate(p, now, params, move_par));
                party.carriers.push((
                    p.id,
                    burn,
                    energy_now(p, now, params),
                    reserve_kcal(p, now, params),
                ));
                slowest = slowest.min(interpolate(&params.walk_speed_by_age, age).max(0.05));
            }
        }
        if slowest.is_finite() {
            party.pace = slowest;
        }
        party
    }

    /// What household `household` holds for a move now.
    fn holding(&self, ctx: &Ctx, household: PermanentId) -> Holding {
        let (now, params, goods) = (ctx.now, ctx.params, &ctx.catalog.goods);
        let Some(x) = self.household(household) else {
            return Holding {
                food: Vec::new(),
                stores: Vec::new(),
                in_hand: Vec::new(),
                costs: Vec::new(),
                kcal_per_h: 0.0,
                water_l: 0.0,
                members: 0,
                herd_kcal: 0.0,
            };
        };
        let members = x.members.len();
        let stores: Vec<f64> = stores_now(x, now, params, goods)
            .into_iter()
            .map(|kg| kg.max(0.0))
            .collect();
        let in_hand: Vec<bool> = (0..stores.len())
            .map(|g| goods.get(g).is_some_and(in_hand))
            .collect();
        let mut food: Vec<(usize, f64, f64)> = stores
            .iter()
            .enumerate()
            .filter_map(|(g, &kg)| {
                let def = goods.get(g)?;
                (in_hand[g] && def.kcal_per_kg > 0.0 && kg > 0.0).then_some((
                    g,
                    kg,
                    def.kcal_per_kg,
                ))
            })
            .collect();
        food.sort_by(|a, b| b.2.total_cmp(&a.2).then(a.0.cmp(&b.0)));
        let costs = self.own_costs_of(ctx, x);
        let kcal_per_h = goods
            .iter()
            .enumerate()
            .filter(|(_, d)| d.purpose == crate::params::GoodUse::Food && d.kcal_per_kg > 0.0)
            .filter_map(|(g, d)| {
                let h = costs.get(g).copied().flatten().filter(|&h| h > 0.0)?;
                Some(d.kcal_per_kg / h)
            })
            .fold(0.0, f64::max);
        let water_day = members as f64 * x.water_use(&params.household);
        let herd_kcal = self.herd_kcal(ctx.catalog, params, x, &stores);
        Holding {
            herd_kcal,
            food,
            stores,
            in_hand,
            costs,
            kcal_per_h,
            water_l: x.water_at_time(now, water_day),
            members,
        }
    }

    /// Days to the first harvest household `household` could bring in at a new place, as founding
    /// reckons sowing and growing (its adults breaking the ground it needs before sowing ends, or
    /// next year's), at most a year (brief §3.3's horizon).
    fn horizon_days(&self, ctx: &Ctx, household: PermanentId) -> f64 {
        let (params, now) = (ctx.params, ctx.now);
        let Some(crop) = ctx.catalog.crops.get(params.farm.crop) else {
            return DAYS_PER_YEAR as f64;
        };
        let Some(x) = self.household(household) else {
            return DAYS_PER_YEAR as f64;
        };
        let people = x.members.len() as u32;
        let adults = x
            .members
            .iter()
            .filter_map(|&m| self.person(m))
            .filter(|p| p.age_years(now) >= params.family.independent_age)
            .count() as f64;
        let need_ha = Self::crop_need_ha(ctx, people, 1.0);
        let doy = now.day_index().rem_euclid(DAYS_PER_YEAR);
        let (sow_from, sow_until) = (i64::from(crop.sow_from_day), i64::from(crop.sow_until_day));
        let break_h = need_ha * crop.break_h_per_ha;
        let work = adults * params.founding.work_h_per_day;
        let this_year = doy <= sow_until && work * (sow_until - doy) as f64 >= break_h;
        let to_harvest = if this_year {
            sow_from.max(doy) + i64::from(crop.grow_days) - doy
        } else {
            DAYS_PER_YEAR - doy + sow_from + i64::from(crop.grow_days)
        };
        (to_harvest as f64).clamp(1.0, DAYS_PER_YEAR as f64)
    }

    /// At midnight, before households weigh giving up (brief §9.2(a), §9.3(b)): moves of
    /// households that are no more are let go and members no longer theirs dropped; of a move
    /// decided on an earlier day, those who never set off are no longer on it; and a move with
    /// nobody still to set off or on the way ends: it arrives if anyone did, else it turned back.
    pub(super) fn moves_at_midnight(&mut self, ctx: &mut Ctx, day: i64) {
        if self.moves.is_empty() {
            return;
        }
        let households: Vec<PermanentId> = self.moves.keys().copied().collect();
        for h in households {
            let members = match self.household(h) {
                Some(x) if !x.members.is_empty() => x.members.clone(),
                _ => {
                    self.moves.remove(&h);
                    continue;
                }
            };
            let Some(m) = self.moves.get_mut(&h) else {
                continue;
            };
            m.movers.retain(|v| members.contains(&v.person));
            if m.day < day {
                for v in &mut m.movers {
                    if v.state == MoverState::Waiting {
                        v.state = MoverState::Dropped;
                    }
                }
            }
            if !m.under_way() {
                self.end_move(ctx, h);
            }
        }
    }

    /// Whether person `h` takes up their household's move at this decision (brief §3.4): one who
    /// has not set off begins the walk, waiting for first light if it has not come; one who has
    /// arrived waits for the others; one on the way who decides again is no longer on the move
    /// (§9.2(a)), and a move nobody is still on ends. True when an activity was set.
    pub(super) fn take_the_move(&mut self, ctx: &mut Ctx, h: Handle<Person>) -> bool {
        if self.moves.is_empty() || self.planning {
            return false;
        }
        let Some(p) = self.people.get(h) else {
            return false;
        };
        let (who, household, laden) = (
            p.id,
            p.household,
            p.carrying.kg > 0.0 || p.carrying.water_l > 0.0,
        );
        let Some(m) = self.moves.get_mut(&household) else {
            return false;
        };
        let Some(i) = m.movers.iter().position(|v| v.person == who) else {
            return false;
        };
        let Some(def) = ctx
            .catalog
            .activities
            .iter()
            .position(|a| a.behavior == Behavior::Move)
        else {
            return false;
        };
        let now = ctx.now;
        let steps = match m.movers[i].state {
            MoverState::Dropped => return false,
            // A load in hand is taken home first.
            MoverState::Waiting if laden => return false,
            MoverState::Waiting => {
                m.movers[i].state = MoverState::Going;
                let to = match m.to {
                    MoveTo::Settlement(s) => ctx
                        .land
                        .settlements
                        .iter()
                        .find(|x| x.id == s)
                        .map(|x| x.hearth_m),
                    MoveTo::Exit(cell) => Some(cell_centre(ctx.map, cell as usize)),
                };
                let Some(to) = to else {
                    m.movers[i].state = MoverState::Dropped;
                    return false;
                };
                let sun = needs::daylight(
                    ctx.params.latitude_deg,
                    civ_land::day_of_year(now.day_index()),
                );
                let minute = now.minute_of_day();
                let mut steps = Vec::new();
                if minute < sun.0 {
                    steps.push(Step::Wait {
                        minutes: (sun.0 - minute) as u32,
                    });
                }
                steps.push(Step::Walk { to });
                steps.push(Step::Deposit);
                steps
            }
            MoverState::Going => {
                m.movers[i].state = MoverState::Dropped;
                if !m.under_way() {
                    self.end_move(ctx, household);
                }
                return false;
            }
            MoverState::Arrived => vec![Step::Wait {
                minutes: ARRIVED_WAIT_MIN,
            }],
        };
        let target = match self.moves.get(&household).map(|m| m.to) {
            Some(MoveTo::Settlement(s)) => Target::Hearth(s),
            _ => Target::None,
        };
        let Some(p) = self.people.get_mut(h) else {
            return false;
        };
        p.act = Activity {
            def: def as u16,
            target,
            steps,
            step: 0,
            started: now,
            step_started: now,
            step_ends: now,
            version: p.act.version.wrapping_add(1),
            agreed: None,
        };
        p.trip = None;
        true
    }

    /// Person `h`, on a move house, has reached where it goes (its deposit step): they have
    /// arrived, and the move ends if nobody else is still to come.
    pub(super) fn move_reached(&mut self, ctx: &mut Ctx, h: Handle<Person>) {
        let Some(p) = self.people.get(h) else {
            return;
        };
        let (who, household) = (p.id, p.household);
        let Some(m) = self.moves.get_mut(&household) else {
            return;
        };
        if let Some(v) = m.movers.iter_mut().find(|v| v.person == who) {
            v.state = MoverState::Arrived;
        }
        if !m.under_way() {
            self.end_move(ctx, household);
        }
    }

    /// Household `household`'s move ends (brief §9.3(b)): if anyone arrived, what they carried
    /// goes with the household and the rest is left (§9.4(a)), and the household moves to the
    /// settlement or leaves the map by the exit; else it turned back, at home with all it had.
    fn end_move(&mut self, ctx: &mut Ctx, household: PermanentId) {
        let Some(m) = self.moves.remove(&household) else {
            return;
        };
        if !m.arrived() {
            self.giving_up_tally.turned_back += 1;
            return;
        }
        self.settle_household(ctx, household);
        // Where it will live is fixed now, so that a vehicle is counted as carrying only where
        // it comes to that door, as moving then brings it (brief §9.4: `vehicles_move`'s test).
        let new_home = match m.to {
            MoveTo::Settlement(s) => self.home_to_come(ctx, household, s),
            MoveTo::Exit(_) => None,
        };
        let pulled =
            new_home.map_or_else(Vec::new, |n| self.pulled_there(ctx, household, &m, n.home));
        let payloads: Vec<f64> = pulled.iter().map(|p| p.1).collect();
        let fuel: Vec<(usize, f64)> = pulled.iter().filter_map(|p| p.2).collect();
        let abandoned = self.leave_what_cannot_be_carried(ctx, household, &m, &payloads, &fuel);
        self.giving_up_tally.abandoned_kg += abandoned;
        // What it could not carry, told as it goes (plan §8 30, fifth item): read where it was
        // booked, before the household moves.
        if abandoned >= 0.5
            && let Some(x) = self.household(household)
        {
            let (people, home) = (x.members.clone(), x.home);
            let to = match m.to {
                MoveTo::Settlement(s) => Some(s),
                MoveTo::Exit(_) => None,
            };
            let name = to
                .and_then(|s| ctx.land.settlements.iter().find(|x| x.id == s))
                .map_or_else(String::new, |s| s.name.clone());
            self.chronicle_push(
                ctx.now,
                ChronicleKind::LeftBehind,
                people,
                to,
                Some(home),
                abandoned,
                name,
            );
        }
        match m.to {
            MoveTo::Settlement(s) => {
                self.giving_up_tally.moved += 1;
                self.giving_up_tally.vehicles_came += pulled.len() as u64;
                // Only the vehicles pulled or driven there go with it (brief §9.4), a motor cart
                // burning the fuel kept for it; the rest stay where they stand, in the old
                // household's name, and what they would have carried was left above.
                let vehicles: Vec<PermanentId> = pulled.iter().map(|p| p.0).collect();
                self.relocate_seeing(
                    ctx,
                    household,
                    s,
                    crate::ResidenceWhy::Moved,
                    true,
                    new_home.map(|home| super::moving::Arrival {
                        home,
                        vehicles: &vehicles,
                    }),
                );
            }
            MoveTo::Exit(_) => {
                self.giving_up_tally.left_map += 1;
                self.leave(ctx, household);
            }
        }
    }

    /// Household `household`, at the end of move `m`, keeps what those of it who arrived carried
    /// and leaves the rest (brief §3.4, §9.4(a)): within the loads of the carriers not pulling a
    /// vehicle and the `payloads` of the vehicles pulled there ([`Population::pulled_there`]),
    /// less the carried, the water and the `fuel` the motor carts driven there burn (by good and
    /// kilograms: it rides in them and is kept first, to be burnt on arrival, never left), food
    /// first up to the walk's and the horizon's, then other goods by their worth in hours of its
    /// work a kilogram. Booked as abandoned. The kilograms left.
    fn leave_what_cannot_be_carried(
        &mut self,
        ctx: &Ctx,
        household: PermanentId,
        m: &PendingMove,
        payloads: &[f64],
        fuel: &[(usize, f64)],
    ) -> f64 {
        let (now, params, goods) = (ctx.now, ctx.params, &ctx.catalog.goods);
        let arrived: Vec<&Mover> = m
            .movers
            .iter()
            .filter(|v| v.state == MoverState::Arrived)
            .collect();
        let bodies: f64 = arrived
            .iter()
            .filter(|v| !v.carrier)
            .filter_map(|v| self.person(v.person))
            .map(|p| needs::mass_kg(&params.energy, p.sex, p.age_years(now)))
            .sum();
        let carriers = arrived.iter().filter(|v| v.carrier).count();
        let mut room = (carrying_kg(carriers, payloads, params.household.carry_kg)
            - bodies
            - f64::from(m.water_kg))
        .max(0.0);
        let Some(x) = self.household(household) else {
            return 0.0;
        };
        let costs = self.own_costs_of(ctx, x);
        let stores: Vec<f64> = x.stores.iter().map(|&kg| kg.max(0.0)).collect();
        let mut kept = beasts_walk(goods, &stores);
        // A driven motor cart's fuel for the trip first: it goes in the cart and is burnt there.
        for &(g, kg) in fuel {
            if let Some(&held) = stores.get(g) {
                let take = kg.min(held - kept[g]).max(0.0);
                kept[g] += take;
                room = (room - take).max(0.0);
            }
        }
        // Food in hand first (seed is not), densest first, up to what the walk and the horizon
        // need (the destination-crowding calculation §4.1: the load the plan was weighed by).
        let mut food: Vec<usize> = (0..stores.len())
            .filter(|&g| {
                goods
                    .get(g)
                    .is_some_and(|d| in_hand(d) && d.kcal_per_kg > 0.0)
            })
            .collect();
        food.sort_by(|&a, &b| {
            goods[b]
                .kcal_per_kg
                .total_cmp(&goods[a].kcal_per_kg)
                .then(a.cmp(&b))
        });
        let mut kcal_left = m.food_kcal;
        for g in food {
            if room <= 0.0 || kcal_left <= 0.0 {
                break;
            }
            let kcal_kg = goods[g].kcal_per_kg;
            let take = (stores[g] - kept[g])
                .min(room)
                .min(kcal_left / kcal_kg)
                .max(0.0);
            kept[g] += take;
            room -= take;
            kcal_left -= take * kcal_kg;
        }
        // Then everything else it holds, by worth a kilogram, dearest first.
        let mut rest: Vec<usize> = (0..stores.len())
            .filter(|&g| stores[g] - kept[g] > 0.0)
            .collect();
        let worth = |g: usize| costs.get(g).copied().flatten().unwrap_or(0.0);
        rest.sort_by(|&a, &b| worth(b).total_cmp(&worth(a)).then(a.cmp(&b)));
        for g in rest {
            if room <= 0.0 {
                break;
            }
            let take = (stores[g] - kept[g]).min(room);
            kept[g] += take;
            room -= take;
        }
        let mut left = 0.0;
        if let Some(x) = self.household_mut(household) {
            for (g, kg) in x.stores.iter_mut().enumerate() {
                let gone = (kg.max(0.0) - kept[g]).max(0.0);
                if gone > 0.0 {
                    x.flows.add(Flow::Abandoned, g, gone);
                    *kg -= gone;
                    left += gone;
                }
            }
        }
        left
    }

    /// How vehicle `v` would come today to a home at `at`, as moving brings it (backlog D,
    /// twenty-fifth item; `vehicles_move`'s test): `Some(None)` for a boat or cart a way would
    /// bring ([`Population::way_home`]); `Some(Some((fuel, kg)))` for a motor cart driven along
    /// the quickest way for its wheels ([`Population::drive_home`]) where `held` of the fuel, less
    /// what those before it in `spent` burn, covers the trip (M11b, second part: a household
    /// without a trip's fuel cannot take it), the trip then added to `spent`; none otherwise.
    fn comes_to(
        ctx: &Ctx,
        at: (f32, f32),
        v: &civ_land::boats::Boat,
        held: impl Fn(usize) -> f64,
        spent: &mut Vec<(usize, f64)>,
    ) -> Option<Fuel> {
        let def = ctx.catalog.vehicles.get(usize::from(v.vehicle))?;
        if def.engine.is_none() {
            return Self::way_home(ctx, at, v).map(|_| None);
        }
        let (_, (fuel, kg)) = Self::drive_home(ctx, at, v)?;
        let before = spent.iter().find(|f| f.0 == fuel).map_or(0.0, |f| f.1);
        if held(fuel) - before + 1e-9 < kg {
            return None;
        }
        match spent.iter_mut().find(|f| f.0 == fuel) {
            Some(f) => f.1 += kg,
            None => spent.push((fuel, kg)),
        }
        Some(Some((fuel, kg)))
    }

    /// What household `household` holds of good `g`, kilograms.
    fn held_of(&self, household: PermanentId, g: usize) -> f64 {
        self.household(household)
            .map_or(0.0, |x| x.stores.get(g).copied().unwrap_or(0.0).max(0.0))
    }

    /// The made boats and carts of household `household` that would come today to a home at
    /// `at`, as moving brings them ([`Population::comes_to`]: pulled along a way, or a motor cart
    /// driven where the household holds the trip's fuel), and that carry more than a back would
    /// (`carry_kg`), each with its payload, kilograms, and a motor cart's fuel for the trip.
    fn vehicles_to(&self, ctx: &Ctx, household: PermanentId, at: (f32, f32)) -> Vec<Taking> {
        let back = ctx.params.household.carry_kg;
        let mut spent = Vec::new();
        let mut out = Vec::new();
        for v in ctx
            .land
            .boats
            .made_of(household)
            .chain(ctx.land.carts.made_of(household))
        {
            let Some(def) = ctx.catalog.vehicles.get(usize::from(v.vehicle)) else {
                continue;
            };
            if def.payload_kg <= back {
                continue;
            }
            let held = |g: usize| self.held_of(household, g);
            if let Some(fuel) = Self::comes_to(ctx, at, v, held, &mut spent) {
                out.push((v.id, def.payload_kg, fuel));
            }
        }
        out
    }

    /// The vehicles of household `household` that members of `party` would pull (or drive) on a
    /// move to `to`, with their payloads and a motor cart's fuel for the trip (brief §3.2, §9.4):
    /// to a settlement, those that would come to its hearth ([`Population::vehicles_to`]),
    /// largest first, one carrier each; to an exit, none (slice 1).
    fn pulling(
        &self,
        ctx: &Ctx,
        household: PermanentId,
        party: &Party,
        to: MoveTo,
    ) -> Vec<(Pulled, f64, Fuel)> {
        let MoveTo::Settlement(s) = to else {
            return Vec::new();
        };
        if ctx.land.boats.made_of(household).next().is_none()
            && ctx.land.carts.made_of(household).next().is_none()
        {
            return Vec::new();
        }
        let Some(hearth) = hearth_of(ctx, s) else {
            return Vec::new();
        };
        let carriers: Vec<PermanentId> = party.carriers.iter().map(|c| c.0).collect();
        let could = self.vehicles_to(ctx, household, hearth);
        let payloads: Vec<(PermanentId, f64)> = could.iter().map(|c| (c.0, c.1)).collect();
        assign_pullers(&payloads, &carriers, ctx.params.household.carry_kg)
            .into_iter()
            .map(|(p, kg)| {
                let fuel = could.iter().find(|c| c.0 == p.vehicle).and_then(|c| c.2);
                (p, kg, fuel)
            })
            .collect()
    }

    /// The vehicles pulled or driven on move `m` of household `household` that come with it on
    /// arrival (brief §9.3(b), §9.4), with their payloads and a motor cart's fuel for the trip:
    /// those whose puller arrived, still the household's and made, and that would come to its
    /// new door at `home` ([`Population::comes_to`], as `vehicles_move` brings them; a motor
    /// cart, where the household still holds the drive's fuel besides that of those before it).
    /// The move was weighed by the way to the settlement's hearth, before the home was sited; a
    /// vehicle whose way reaches the hearth but not the door is not counted, and stays (§8 29,
    /// second item).
    fn pulled_there(
        &self,
        ctx: &Ctx,
        household: PermanentId,
        m: &PendingMove,
        home: (f32, f32),
    ) -> Vec<Taking> {
        if !matches!(m.to, MoveTo::Settlement(_)) || m.pulled.is_empty() {
            return Vec::new();
        }
        let land = &ctx.land;
        let mut spent = Vec::new();
        let mut out = Vec::new();
        for p in &m.pulled {
            let arrived = m
                .mover(p.by)
                .is_some_and(|v| v.carrier && v.state == MoverState::Arrived);
            if !arrived {
                continue;
            }
            let Some(v) = land
                .boats
                .list
                .iter()
                .chain(land.carts.list.iter())
                .find(|v| v.id == p.vehicle)
            else {
                continue;
            };
            if v.owner != household || !v.made() {
                continue;
            }
            let Some(def) = ctx.catalog.vehicles.get(usize::from(v.vehicle)) else {
                continue;
            };
            let held = |g: usize| self.held_of(household, g);
            if let Some(fuel) = Self::comes_to(ctx, home, v, held, &mut spent) {
                out.push((p.vehicle, def.payload_kg, fuel));
            }
        }
        out
    }

    /// The walking-speed factor person `p` walks at, if they are on a move house: the slowest
    /// carrier's, for everyone on it.
    pub(super) fn moving_pace(&self, ctx: &Ctx, p: &Person) -> Option<f64> {
        if self.moves.is_empty() {
            return None;
        }
        let def = ctx.catalog.activities.get(usize::from(p.act.def))?;
        if def.behavior != Behavior::Move {
            return None;
        }
        let m = self.moves.get(&p.household)?;
        m.mover(p.id)?;
        Some(f64::from(m.pace).max(0.05))
    }

    /// The physical activity ratio `who` of `household` walks at, if on a move house: the move's
    /// effort for a carrier, `carried_par` for one carried.
    pub(super) fn moving_par(
        &self,
        ctx: &Ctx,
        who: PermanentId,
        household: PermanentId,
    ) -> Option<f64> {
        if self.moves.is_empty() {
            return None;
        }
        let p = self.person(who)?;
        let def = ctx.catalog.activities.get(usize::from(p.act.def))?;
        if def.behavior != Behavior::Move {
            return None;
        }
        let v = self.moves.get(&household)?.mover(who)?;
        Some(if v.carrier {
            def.par
        } else {
            ctx.params.giving_up.carried_par
        })
    }

    /// The map's edge cell nearest the first point of a walk through `points` that comes within
    /// sight of it (the places' `sight_m`), if any does (brief §3.5: an edge its members walked).
    pub(super) fn edge_in_sight(&self, ctx: &Ctx, points: &[(f32, f32)]) -> Option<u32> {
        let sight = ctx.params.places.sight_m;
        let (w, h) = ctx.map.extent_m();
        let (w, h) = (w as f32, h as f32);
        let p = points
            .iter()
            .find(|p| p.0.min(p.1).min(w - p.0).min(h - p.1) <= sight)?;
        Some(nearest_edge_cell(ctx.map, *p))
    }

    /// Household `household`, set down at `at` from beyond the map (a sent family or a wave's),
    /// knows the edge it came in by: the one nearest where it was set down, as a wave's edge is
    /// (brief §3.5).
    pub(crate) fn came_in_by(&mut self, ctx: &Ctx, household: PermanentId, at: (f32, f32)) {
        let cell = nearest_edge_cell(ctx.map, at);
        self.known_places.learn_exit(
            household,
            cell,
            ctx.now.day_index(),
            ExitHow::CameBy,
            None,
            ctx.map.width,
            exit_radius_cells(ctx),
        );
    }

    /// `teller` tells `listener` at the hearth, each by the places' `share_told` chance, of the
    /// exits their household knows that the listener's does not (brief §3.5, §9.6(a)).
    pub(super) fn share_exits(&mut self, ctx: &Ctx, teller: PermanentId, listener: PermanentId) {
        let (Some(th), Some(lh)) = (
            self.person(teller).map(|p| p.household),
            self.person(listener).map(|p| p.household),
        ) else {
            return;
        };
        if th == lh || self.known_places.exits_of(th).is_empty() {
            return;
        }
        let (width, radius) = (ctx.map.width, exit_radius_cells(ctx));
        let told: Vec<u32> = self
            .known_places
            .exits_of(th)
            .iter()
            .filter(|e| !self.known_places.knows_exit_near(lh, e.cell, width, radius))
            .filter(|e| {
                let key = [
                    ctx.seed,
                    PURPOSE_EXIT,
                    teller.get(),
                    listener.get(),
                    u64::from(e.cell),
                    ctx.now.minutes() as u64,
                ];
                Rng64::from_key(&key).next_f64() < ctx.params.places.share_told
            })
            .map(|e| e.cell)
            .collect();
        let day = ctx.now.day_index();
        for cell in told {
            self.known_places
                .learn_exit(lh, cell, day, ExitHow::Told, Some(teller), width, radius);
        }
    }

    /// Whether a member of `household` stands across the water from home: with the household's
    /// boat, or stranded there (the ferry brief §7.6.4, §7.7).
    fn member_across(&self, ctx: &Ctx, household: PermanentId) -> bool {
        self.household(household).is_some_and(|x| {
            x.members.iter().any(|&m| {
                Self::holds_boat_across(ctx, m)
                    || self.person(m).is_some_and(|p| p.across.is_some())
            })
        })
    }

    /// The settlements held Detailed for the moves under way (ADR-0032 §1 as amended): the home of
    /// each moving household and the settlement it goes to.
    pub(super) fn moves_hold(&self) -> Vec<PermanentId> {
        let mut out = Vec::new();
        for (&h, m) in &self.moves {
            if let Some(s) = self.household(h).and_then(|x| x.settlement) {
                out.push(s);
            }
            if let MoveTo::Settlement(s) = m.to {
                out.push(s);
            }
        }
        out
    }

    /// What is wrong with the moves under way: a move of a household that is no more, or one
    /// naming someone who is not of it.
    pub fn move_problems(&self) -> Vec<String> {
        let mut out = Vec::new();
        for (&h, m) in &self.moves {
            let Some(x) = self.household(h) else {
                out.push(format!("a move of missing household {h}"));
                continue;
            };
            for v in &m.movers {
                if !x.members.contains(&v.person) {
                    out.push(format!("household {h}'s move names {} not of it", v.person));
                }
            }
        }
        out
    }

    /// The plans household `household` may draw among tonight on pass `pass` (1: the second look,
    /// moves chosen tonight counted where they go), staying covering `stay` and its fields
    /// bringing `stake`, each with the chance the draw gives it: for tests.
    #[doc(hidden)]
    pub fn give_up_plans_for_tests(
        &mut self,
        ctx: &Ctx,
        household: PermanentId,
        stay: f64,
        stake: f64,
        pass: u64,
    ) -> Vec<PlanView> {
        let (eligible, ..) = self.weigh_plans(ctx, household, stay, stake, pass);
        let values: Vec<f64> = eligible.iter().map(|p| p.value).collect();
        let shares = decide::eligible_shares(&values, ctx.params.giving_up.plan_temperature);
        eligible
            .iter()
            .zip(shares)
            .map(|(p, share)| PlanView {
                to: p.to,
                within: p.reach == Reach::Within,
                unknown: p.reach == Reach::Unknown,
                walk_min: p.walk_min,
                pessimistic: p.pess,
                value: p.value,
                viable: p.viable,
                share,
                room: p.room,
                left: p.left,
                walk_seed: p.walk_seed,
            })
            .collect()
    }

    /// What household `household` keeps of each good, kilograms, if every member of its pending
    /// move arrived now, pulling nothing: what arrival leaves is booked as it would be. For tests.
    #[doc(hidden)]
    pub fn kept_on_arrival_for_tests(&mut self, ctx: &Ctx, household: PermanentId) -> Vec<f64> {
        let Some(mut m) = self.moves.get(&household).cloned() else {
            return Vec::new();
        };
        for v in &mut m.movers {
            v.state = MoverState::Arrived;
        }
        self.leave_what_cannot_be_carried(ctx, household, &m, &[], &[]);
        self.household(household)
            .map_or_else(Vec::new, |x| x.stores.clone())
    }

    /// The kilograms of each good household `household` would carry on each plan that passed the
    /// physical screen tonight (the load the plan is weighed by; the destination-crowding
    /// calculation §4.1): for tests.
    #[doc(hidden)]
    pub fn give_up_loads_for_tests(
        &mut self,
        ctx: &Ctx,
        household: PermanentId,
    ) -> Vec<(MoveTo, Vec<f64>)> {
        self.weigh_plans(ctx, household, 0.0, 0.0, 0).4
    }

    /// Household `household` reconsiders as the hazard would have it (staying covering `stay`, its
    /// fields bringing `stake`), on pass `pass`: what it drew, as a pending move or none, and
    /// whether it was held by the bound. For tests: draws keyed as tonight's.
    #[doc(hidden)]
    pub fn give_up_plan_for_tests(
        &mut self,
        ctx: &Ctx,
        household: PermanentId,
        stay: f64,
        stake: f64,
        pass: u64,
    ) -> (Option<PendingMove>, bool) {
        match self.reconsider(ctx, household, stay, stake, pass).0 {
            Drawn::Go(m, _) => (Some(m), false),
            Drawn::Held => (None, true),
            Drawn::Stay { .. } => (None, false),
        }
    }
}

/// The outlook's seed probe's side reckoning of one plan that passed the route, water and carrying
/// tests (read only): the screen's load and coverage again, first with the seed held counted as
/// food in hand (loaded with the food, densest first, and walk food), then with the seed the rule's
/// load carries counted at the crop it would sow (not walk food), then with that seed eaten on the
/// walk where food in hand falls short (walk food only). Each against staying's coverage under the
/// same food set. `from`: the room and load before food is loaded; `rule`: the rule's
/// load, food carried and `L`.
#[allow(clippy::too_many_arguments)]
fn seed_variants(
    ctx: &Ctx,
    holding: &Holding,
    party: &Party,
    (room0, mut kept_s): (f64, Vec<f64>),
    (kept, carried_kcal, left): (&[f64], f64, f64),
    (walk_kcal, walk_min, need, reach, dest): (f64, f64, f64, Reach, MoveTo),
    (belief, access, crowding): (FoodBelief, f64, Crowding),
    (night, worth): (super::seed_probe::SeedNight, f64),
) -> [Result<super::seed_probe::CfPlan, ScreenFail>; super::seed_probe::SEED_VARIANTS] {
    let gp = &ctx.params.giving_up;
    let goods = &ctx.catalog.goods;
    let stores = &holding.stores;
    let seed = |g: usize| {
        goods
            .get(g)
            .is_some_and(|d| d.purpose == crate::params::GoodUse::Food && d.kept_back())
    };
    let mut food = holding.food.clone();
    food.extend(
        (0..stores.len())
            .filter(|&g| seed(g) && stores[g] > 0.0)
            .filter_map(|g| {
                let d = goods.get(g)?;
                (d.kcal_per_kg > 0.0).then_some((g, stores[g], d.kcal_per_kg))
            }),
    );
    food.sort_by(|a, b| b.2.total_cmp(&a.2).then(a.0.cmp(&b.0)));
    let mut room = room0;
    let mut carried_s = 0.0;
    let mut kcal_left = walk_kcal + need;
    for &(g, kg, kcal_kg) in &food {
        if room <= 0.0 || kcal_left <= 0.0 {
            break;
        }
        let take = (kg - kept_s[g]).min(room).min(kcal_left / kcal_kg).max(0.0);
        kept_s[g] += take;
        carried_s += take * kcal_kg;
        kcal_left -= take * kcal_kg;
        room -= take;
    }
    let worth_kg = |g: usize| holding.costs.get(g).copied().flatten().unwrap_or(0.0);
    let mut rest: Vec<usize> = (0..stores.len())
        .filter(|&g| stores[g] - kept_s[g] > 0.0)
        .collect();
    rest.sort_by(|&a, &b| worth_kg(b).total_cmp(&worth_kg(a)).then(a.cmp(&b)));
    for g in rest {
        if room <= 0.0 {
            break;
        }
        let take = (stores[g] - kept_s[g]).min(room);
        kept_s[g] += take;
        room -= take;
    }
    let left_s: f64 = (0..stores.len())
        .filter(|&g| !holding.in_hand[g] && !seed(g))
        .map(|g| (stores[g] - kept_s[g]).max(0.0) * worth_kg(g))
        .sum::<f64>()
        * holding.kcal_per_h
        / need;
    let crop_kcal: f64 = (0..stores.len())
        .filter(|&g| seed(g))
        .map(|g| kept.get(g).copied().unwrap_or(0.0) * night.crop_kcal_per_kg)
        .sum();
    let collapses = party.carriers.iter().any(|&(_, burn, energy, reserve)| {
        reserve > 0.0 && (burn * walk_min - energy) / reserve > gp.collapse_depletion
    });
    let plan = |carried: f64, crop: f64, left: f64, stay: f64| {
        if carried + 1e-9 < walk_kcal {
            return Err(ScreenFail::Provisions);
        }
        if collapses {
            return Err(ScreenFail::Collapse);
        }
        let own = (carried - walk_kcal + crop + holding.herd_kcal) / need;
        let r_d = crowding.map_or(1.0, |(spare, claimants)| {
            crate::giving_up::room(spare, claimants, (1.0 - own).max(0.0) * need)
        });
        let expected = coverage(own, belief.mean * r_d, access);
        let pess = coverage(own, belief.quantile(gp.viable_quantile) * r_d, access);
        Ok(super::seed_probe::CfPlan {
            staying: false,
            exit: matches!(dest, MoveTo::Exit(_)),
            within: reach == Reach::Within,
            pess,
            value: expected - stay + worth - gp.w_left * left,
            viable: pess >= gp.viable_coverage,
        })
    };
    // Walk food only: the seed the rule's load carries, eaten on the walk once food in hand is
    // (the rule itself since 2026-12-18, reckoned here as the probe built it).
    let seed_kcal: f64 = (0..stores.len())
        .filter(|&g| seed(g))
        .filter_map(|g| Some(kept.get(g)? * goods.get(g)?.kcal_per_kg))
        .sum();
    let walk_seed = seed_kcal.min((walk_kcal - carried_kcal).max(0.0));
    [
        plan(carried_s, 0.0, left_s, night.stay[0]),
        plan(carried_kcal, crop_kcal, left, night.stay[1]),
        plan(carried_kcal + walk_seed, 0.0, left, night.stay[2]),
    ]
}

/// What a move keeps of `stores` before anything is loaded: its beasts, all of them, as they walk
/// and take no room in any load (slice B20d); nothing of any other good.
fn beasts_walk(goods: &[crate::params::GoodDef], stores: &[f64]) -> Vec<f64> {
    let walks = |g: usize| {
        goods
            .get(g)
            .is_some_and(|d| d.purpose == crate::params::GoodUse::Beast)
    };
    stores
        .iter()
        .enumerate()
        .map(|(g, &heads)| if walks(g) { heads } else { 0.0 })
        .collect()
}

/// Whether good `d` is seed: of purpose food and kept back.
fn is_seed(d: &crate::params::GoodDef) -> bool {
    d.purpose == crate::params::GoodUse::Food && d.kept_back() && d.kcal_per_kg > 0.0
}

/// Whether good `d` is food in hand (`F`, the destination-crowding calculation §4.1): of purpose
/// food and not kept back, the set `stock_kcal` counts.
fn in_hand(d: &crate::params::GoodDef) -> bool {
    d.purpose == crate::params::GoodUse::Food && !d.kept_back()
}

/// The hearth of settlement `s`.
fn hearth_of(ctx: &Ctx, s: PermanentId) -> Option<(f32, f32)> {
    ctx.land
        .settlements
        .iter()
        .find(|x| x.id == s)
        .map(|x| x.hearth_m)
}

/// The map's edge cell nearest `p`.
fn nearest_edge_cell(map: &WorldMap, p: (f32, f32)) -> u32 {
    let cell = cell_of(map, p) as u32;
    let (w, h) = (map.width, map.height);
    let (x, y) = (cell % w, cell / w);
    let (to_w, to_e, to_n, to_s) = (x, w - 1 - x, y, h - 1 - y);
    let least = to_w.min(to_e).min(to_n).min(to_s);
    let (ex, ey) = if least == to_w {
        (0, y)
    } else if least == to_e {
        (w - 1, y)
    } else if least == to_n {
        (x, 0)
    } else {
        (x, h - 1)
    };
    ey * w + ex
}
