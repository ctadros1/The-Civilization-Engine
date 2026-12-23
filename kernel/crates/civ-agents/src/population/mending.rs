//! Help with mending (research 11-04 §1.6: households "recruit relatives or neighbors", and
//! reciprocal help makes an obligation, not free labour; 11-01: communal work parties). A
//! household with a building to mend and nobody who may do the work, by a build activity's ages
//! or the building's technique, asks for help: its nearest kin household first, then a
//! neighbour its people hold a tie with, the best regarded first; failing all of its
//! settlement, its kin of another settlement whose walk reaches the work, the nearest first
//! (06-01: kinship is a claim over care, wherever the kin live). The one asked must have someone
//! who may do the work, and gives it as it gives food: unless it believes the asker took
//! from it or from those it regards ([`Population::refuses`]). Its people mend the building
//! through the same work as their own, with their household's materials, and once it is
//! mended the asker's household owes them the hours (`helped_mend`, `gave_mend`). A household
//! with no home, standing or begun, and nobody of an age to build asks the same way for help with
//! a first home: the one asked begins the asker's home, where and as the asker would, on the
//! asker's ground, and builds it with its own materials while it is unfinished, the asker owing
//! it each stage's work. Who asks whom is worked out afresh each day and not saved: it reads
//! everyone's age as at the day's start, and is worked out again once a household's members
//! change, so a world loaded that day finds the same (ADR-0011 §4, §8 25's first item).

use super::*;
use crate::ties::Act;

impl Population {
    /// Whether person `p` may do building work to `program` at `at`: of an age a build activity
    /// admits, and knowing its technique if it needs one.
    fn may_build(ctx: &Ctx, p: &Person, program: &str, at: SimTime) -> bool {
        let catalog = ctx.catalog;
        Self::of_building_age(ctx, p, at)
            && catalog
                .building_index(program)
                .and_then(|i| catalog.buildings.get(i))
                .is_some_and(|d| d.technique.is_none_or(|t| p.knows(t)))
    }

    /// Whether person `p` is of an age a build activity admits at `at`.
    fn of_building_age(ctx: &Ctx, p: &Person, at: SimTime) -> bool {
        let age = p.age_years(at);
        ctx.catalog.activities.iter().any(|a| {
            a.behavior == Behavior::Build && age >= a.min_age_years && age <= a.max_age_years
        })
    }

    /// Whether someone of `members` may do building work to `program` now
    /// ([`Population::may_build`]).
    pub(super) fn someone_may_build(
        &self,
        ctx: &Ctx,
        members: &[PermanentId],
        program: &str,
    ) -> bool {
        self.someone_may_build_at(ctx, members, program, ctx.now)
    }

    /// Whether someone of `members` may do building work to `program` at `at`.
    fn someone_may_build_at(
        &self,
        ctx: &Ctx,
        members: &[PermanentId],
        program: &str,
        at: SimTime,
    ) -> bool {
        members
            .iter()
            .filter_map(|m| self.person(*m))
            .any(|p| Self::may_build(ctx, p, program, at))
    }

    /// Whether someone of `members` may do building work on `b` now ([`Population::may_build`]).
    pub(super) fn someone_may_mend(
        &self,
        ctx: &Ctx,
        members: &[PermanentId],
        b: &Building,
    ) -> bool {
        self.someone_may_build_at(ctx, members, &b.spec.program, ctx.now)
    }

    /// The households asking household `helper` today to mend a building of theirs, worked out
    /// once a day ([`Population::mend_asks_today`]).
    pub(super) fn asking_to_mend(&mut self, ctx: &Ctx, helper: PermanentId) -> Vec<PermanentId> {
        self.mend_asks_today(ctx);
        self.mend_asks
            .asks
            .get(&helper)
            .cloned()
            .unwrap_or_default()
    }

    /// Whether household `helper` mends household `owner`'s buildings today.
    pub(super) fn mends_for(&mut self, ctx: &Ctx, helper: PermanentId, owner: PermanentId) -> bool {
        self.asking_to_mend(ctx, helper).contains(&owner)
    }

    /// Works out, once a day, who asks whom to mend: each household with a finished building
    /// standing whose wear shows, or with a repair begun, and nobody who may do the work, asks
    /// the first of its candidates ([`Population::mend_candidates`]) that has someone who may
    /// and does not refuse it. Failing all of them, it asks its kin of other settlements
    /// ([`Population::kin_afar`]) whose walking field reaches the work ([`Population::walks_to`]),
    /// in the same way. So does a household with no home standing or begun, or with one
    /// begun that nobody of it may work on, and nobody of an age to build: the one it asks must
    /// have someone of that age, and someone who may work on the home begun. Ages are read as at
    /// the day's start, so that whenever in the day the asks are worked out, in this world or in
    /// one loaded that day, they are the same; a change of a household's members has them worked
    /// out again ([`Population::members_changed`]). What else they read (ties, beliefs, where
    /// homes stand) may change during the day; the asks made stand until the next, and are saved,
    /// so a world loaded mid-day asks as the one saved did (ADR-0011 §4).
    fn mend_asks_today(&mut self, ctx: &Ctx) {
        let day = ctx.now.day_index();
        if self.mend_asks.worked_out == Some(day) {
            return;
        }
        let at = SimTime::from_minutes(day * MINUTES_PER_DAY);
        self.refresh_kin();
        let catalog = ctx.catalog;
        let mut asks: FastMap<PermanentId, Vec<PermanentId>> = FastMap::default();
        let mut ids: Vec<PermanentId> = self.households.iter().map(|(_, x)| x.id).collect();
        ids.sort_unstable();
        for id in ids {
            let Some(x) = self.household(id) else {
                continue;
            };
            if x.members.is_empty() {
                continue;
            }
            let wanting: Vec<&Building> = ctx
                .land
                .buildings
                .iter()
                .filter(|b| b.household == id && b.finished() && b.standing())
                .filter(|b| {
                    catalog
                        .building_index(&b.spec.program)
                        .and_then(|d| catalog.buildings.get(d))
                        .is_some_and(|d| {
                            b.repair.is_some() || condition::worst(b, &d.upkeep).is_some()
                        })
                })
                .filter(|b| !self.someone_may_build_at(ctx, &x.members, &b.spec.program, at))
                .collect();
            // A first home: none of its own standing or begun that someone of it may work on,
            // and nobody of it of an age to build one.
            let unhoused = !x
                .members
                .iter()
                .filter_map(|m| self.person(*m))
                .any(|p| Self::of_building_age(ctx, p, at))
                && !ctx.land.buildings.iter().any(|b| {
                    b.household == id
                        && catalog.is_dwelling(&b.spec.program)
                        && b.finished()
                        && b.standing()
                });
            let begun: Vec<&Building> = if unhoused {
                ctx.land
                    .buildings
                    .iter()
                    .filter(|b| {
                        b.household == id && !b.finished() && catalog.is_dwelling(&b.spec.program)
                    })
                    .collect()
            } else {
                Vec::new()
            };
            if wanting.is_empty() && !unhoused {
                continue;
            }
            let nothing_begun = begun.is_empty();
            let wanting: Vec<&Building> = wanting.into_iter().chain(begun).collect();
            let Some(elder) = self.elder_of(id, at, ctx.params) else {
                continue;
            };
            let candidates = self.mend_candidates(ctx, x, at);
            let afar = self.kin_afar(x);
            let wanted = Wanted {
                asker: id,
                buildings: &wanting,
                unhoused,
                nothing_begun,
                elder,
                at,
            };
            let mut helper = self.helper_among(ctx, &candidates, &wanted, false);
            // Failing everyone of its settlement it would ask, its kin of other settlements whose
            // walk reaches the work, the nearest first (research 11-04 §1.6: households recruit
            // relatives; 06-01: kinship is a claim over care, wherever the kin live).
            if helper.is_none() && !afar.is_empty() {
                helper = self.helper_among(ctx, &afar, &wanted, true);
            }
            if let Some(h) = helper {
                asks.entry(h).or_default().push(id);
            }
        }
        self.mend_asks = MendAsks {
            worked_out: Some(day),
            asks,
        };
    }

    /// The day's asks as kept, for a save: the day they were worked out (none until they are,
    /// or once let go) and, by the one asked in id order, those asking it.
    pub fn mend_asks_kept(&self) -> (Option<i64>, Vec<(PermanentId, Vec<PermanentId>)>) {
        let mut v: Vec<(PermanentId, Vec<PermanentId>)> = self
            .mend_asks
            .asks
            .iter()
            .map(|(h, a)| (*h, a.clone()))
            .collect();
        v.sort_unstable();
        (self.mend_asks.worked_out, v)
    }

    /// Sets the day's asks as a save kept them ([`Population::mend_asks_kept`]).
    pub fn restore_mend_asks(
        &mut self,
        worked_out: Option<i64>,
        asks: Vec<(PermanentId, Vec<PermanentId>)>,
    ) {
        self.mend_asks = MendAsks {
            worked_out,
            asks: asks.into_iter().collect(),
        };
    }

    /// Whether household `h` may be asked to do the building work `wanting` for a household whose
    /// elder is `elder`: someone of it may work on each, someone of it is of an age to build if
    /// the one asking is `unhoused`, and it does not refuse that elder; ages as at `at`.
    fn may_be_asked(
        &self,
        ctx: &Ctx,
        h: PermanentId,
        wanting: &[&Building],
        unhoused: bool,
        elder: PermanentId,
        at: SimTime,
    ) -> bool {
        self.household(h).is_some_and(|hx| {
            wanting
                .iter()
                .all(|b| self.someone_may_build_at(ctx, &hx.members, &b.spec.program, at))
                && (!unhoused
                    || hx
                        .members
                        .iter()
                        .filter_map(|m| self.person(*m))
                        .any(|p| Self::of_building_age(ctx, p, at)))
        }) && !self.refuses_at(ctx, h, elder, at)
    }

    /// The first of `candidates` that may be asked for the work `w` wants
    /// ([`Population::may_be_asked`]). With no home begun, the one asked must also be able to
    /// build the home it would begin (§8 25, second; as [`Population::first_home_plan`] requires
    /// of it), or the same one is asked every day and builds nothing; the site is found only once
    /// someone may be asked, where that one's own plan would look for it. Candidates `afar`, of
    /// another settlement, must also reach the work by their walk: each building wanted, and the
    /// site of a home to begin ([`Population::walks_to`]).
    fn helper_among(
        &mut self,
        ctx: &Ctx,
        candidates: &[PermanentId],
        w: &Wanted<'_>,
        afar: bool,
    ) -> Option<PermanentId> {
        let first = candidates.iter().copied().find(|&h| {
            self.may_be_asked(ctx, h, w.buildings, w.unhoused, w.elder, w.at)
                && (!afar
                    || w.buildings
                        .iter()
                        .all(|b| self.walks_to(ctx, h, build::centre_m(&b.spec))))
        })?;
        if !(w.unhoused && w.nothing_begun) {
            return Some(first);
        }
        let Some(site) = self.first_home_site(ctx, w.asker) else {
            return Some(first);
        };
        let at_site = build::centre_m(&site.spec);
        let program = site.spec.program;
        candidates.iter().copied().find(|&h| {
            self.may_be_asked(ctx, h, w.buildings, w.unhoused, w.elder, w.at)
                && self
                    .household(h)
                    .is_some_and(|hx| self.someone_may_build_at(ctx, &hx.members, &program, w.at))
                && (!afar
                    || (w
                        .buildings
                        .iter()
                        .all(|b| self.walks_to(ctx, h, build::centre_m(&b.spec)))
                        && self.walks_to(ctx, h, at_site)))
        })
    }

    /// Household `x`'s people's close kin's households of other settlements, the nearest home
    /// first (ties: the lower id): whom it asks once nobody of its own settlement may be asked.
    fn kin_afar(&self, x: &Household) -> Vec<PermanentId> {
        let dist = |h: PermanentId| {
            self.household(h).map_or(f64::INFINITY, |o| {
                f64::from(o.home.0 - x.home.0).hypot(f64::from(o.home.1 - x.home.1))
            })
        };
        let mut afar: Vec<PermanentId> = self
            .kin_households(x)
            .into_iter()
            .filter(|&h| {
                self.household(h).is_some_and(|o| {
                    !o.members.is_empty() && o.settlement.is_some() && o.settlement != x.settlement
                })
            })
            .collect();
        afar.sort_by(|&a, &b| dist(a).total_cmp(&dist(b)).then(a.cmp(&b)));
        afar
    }

    /// Whether the walking field household `h` plans from, as its decisions do, reaches `at`:
    /// work there is open to its people, as a building's own work is to its builders.
    fn walks_to(&mut self, ctx: &Ctx, h: PermanentId, at: (f32, f32)) -> bool {
        let Some((settlement, home)) = self.household(h).map(|x| (x.settlement, x.home)) else {
            return false;
        };
        let (key, _) = self.walking_field_of(ctx, (h, settlement, home));
        self.homes
            .get(&key)
            .is_some_and(|f| f.reach.seconds_to(cell_of(ctx.map, at)).is_some())
    }

    /// Whom household `x` would ask to mend, in order: its people's close kin's households of
    /// its settlement, the nearest first, then the households of its settlement whose elders its
    /// people hold a tie with, the best regarded first (ties: the lower id). Elders by their ages
    /// at `at`.
    fn mend_candidates(&self, ctx: &Ctx, x: &Household, at: SimTime) -> Vec<PermanentId> {
        let params = ctx.params;
        let day = ctx.now.day_index();
        let near = |h: PermanentId| {
            self.household(h).is_some_and(|o| {
                !o.members.is_empty() && o.settlement.is_some() && o.settlement == x.settlement
            })
        };
        let dist = |h: PermanentId| {
            self.household(h).map_or(f64::INFINITY, |o| {
                f64::from(o.home.0 - x.home.0).hypot(f64::from(o.home.1 - x.home.1))
            })
        };
        let mut kin: Vec<PermanentId> = self
            .kin_households(x)
            .into_iter()
            .filter(|&h| near(h))
            .collect();
        kin.sort_by(|&a, &b| dist(a).total_cmp(&dist(b)).then(a.cmp(&b)));
        let mut tied: Vec<(f64, PermanentId)> = Vec::new();
        for &m in &x.members {
            for t in self.ties.of(m) {
                let Some(h) = self.person(t.to).map(|p| p.household) else {
                    continue;
                };
                if h == x.id || !near(h) || kin.contains(&h) {
                    continue;
                }
                if self.elder_of(h, at, params) != Some(t.to) {
                    continue;
                }
                let regard = t.regard_at(day, &params.ties);
                match tied.iter_mut().find(|(_, o)| *o == h) {
                    Some(e) => e.0 = e.0.max(regard),
                    None => tied.push((regard, h)),
                }
            }
        }
        tied.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        kin.extend(tied.into_iter().map(|(_, h)| h));
        kin
    }

    /// The day's asks for help with building work as kept, and as a world loaded now would work
    /// them out afresh, each as (the one asked, those asking it) by the one asked; the kept asks
    /// stay as they were: for tests.
    #[doc(hidden)]
    pub fn mend_asks_for_tests(&mut self, ctx: &Ctx) -> [Vec<(PermanentId, Vec<PermanentId>)>; 2] {
        self.mend_asks_today(ctx);
        let kept = self.mend_asks.clone();
        self.mend_asks.worked_out = None;
        self.mend_asks_today(ctx);
        let fresh = std::mem::replace(&mut self.mend_asks, kept);
        let listed = |asks: &FastMap<PermanentId, Vec<PermanentId>>| {
            let mut v: Vec<(PermanentId, Vec<PermanentId>)> =
                asks.iter().map(|(h, a)| (*h, a.clone())).collect();
            v.sort_unstable();
            v
        };
        [listed(&self.mend_asks.asks), listed(&fresh.asks)]
    }

    /// Household `owner`'s building `building` was mended by `who` of household `helper`, which
    /// it asked: `owner`'s elder sees `helper`'s give the help, and owes it `hours` of work.
    pub(super) fn mended_for(
        &mut self,
        ctx: &Ctx,
        owner: PermanentId,
        helper: PermanentId,
        hours: f64,
    ) {
        self.note_between(
            ctx,
            None,
            owner,
            helper,
            Act::HelpedMend,
            Act::GaveMend,
            hours,
        );
    }
}

/// The building work a household asks for help with ([`Population::helper_among`]): the asker,
/// the buildings wanting work, whether it has no home and none begun, its elder, and the day's
/// start at which ages are read.
struct Wanted<'a> {
    asker: PermanentId,
    buildings: &'a [&'a Building],
    unhoused: bool,
    nothing_begun: bool,
    elder: PermanentId,
    at: SimTime,
}
