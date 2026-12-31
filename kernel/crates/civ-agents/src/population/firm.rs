//! Household workshops (slice J, ADR-0006 §5): a household that sets to work making a good to sell
//! sets up a workshop for it, an account with stores of its own. Its owners put in what the work
//! uses and draw out what it was paid; it posts terms for its stock on their review day, sells
//! through the ledger, keeps books, passes to the household its owners join, and closes when
//! nobody is left to keep it or it has sold nothing for months.

use civ_core::{Handle, PermanentId, SimTime};
use civ_land::PlotUse;

use super::payment_weight::TermsWeighed;
use super::{Ctx, Population, cell_of, home_hearth, stores_now};
use crate::decide::{JobOption, TradeWorth};
use crate::firm::{AT_ONCE_DAYS, BookKind, Entry, Exit, Firm, WageOffer};
use crate::history::ChronicleKind;
use crate::ledger::{Channel, Leg, WageKind};
use crate::make;
use crate::params::{ActivityDef, Behavior, GoodUse, interpolate};
use crate::person::{Agreed, Flow, Household, Person, Step, Target, stock_kcal};

/// A session at a works' machine that wants a crew, held in a household-resolved day (M10a slice
/// DT): the works, the make activity worked, the person and the minutes.
#[derive(Clone, Debug)]
pub(crate) struct HeldSession {
    pub(super) works: PermanentId,
    pub(super) def: ActivityDef,
    pub(super) who: Handle<Person>,
    pub(super) minutes: u32,
}

/// A held session set in the day of its machine: the machine and the crew it wants, and the
/// minutes after the bell at which the hand began and ended, within the shift (slice B11a).
struct Stint {
    machine: (usize, u8),
    begun: i64,
    end: i64,
    held: HeldSession,
}

/// Who worked for a workshop on the last household-resolved day anybody did, and the most
/// different people on one such day lately, with that day (slice B11a). For the record.
#[derive(Clone, Debug, Default)]
pub(crate) struct DayHands {
    day: i64,
    hands: Vec<Handle<Person>>,
    most: usize,
    most_day: i64,
}

impl DayHands {
    /// `who` worked for it on `day`. Its most is kept as [`Firm::saw_at_once`] keeps its own.
    pub(super) fn worked(&mut self, who: Handle<Person>, day: i64) {
        if self.day != day {
            self.day = day;
            self.hands.clear();
        }
        if !self.hands.contains(&who) {
            self.hands.push(who);
        }
        let n = self.hands.len();
        if n >= self.most || day.saturating_sub(self.most_day) > AT_ONCE_DAYS {
            self.most = n;
            self.most_day = day;
        }
    }

    /// Bytes its list of people holds.
    pub(super) fn heap_bytes(&self) -> usize {
        civ_core::heap::list(&self.hands)
    }
}

impl Population {
    /// The most different people who worked for firm `id` on one household-resolved day of the
    /// [`AT_ONCE_DAYS`] to `day`, 0 where nobody did. Such a day has no hours and each lives it
    /// alone, so how many were there at once ([`Firm::at_once`]) is not known of it.
    pub fn hands_in_a_day(&self, id: PermanentId, day: i64) -> u8 {
        self.day_hands
            .get(&id)
            .filter(|d| day.saturating_sub(d.most_day) <= AT_ONCE_DAYS)
            .map_or(0, |d| u8::try_from(d.most).unwrap_or(u8::MAX))
    }

    /// A firm, open or closed.
    pub fn firm(&self, id: PermanentId) -> Option<&Firm> {
        self.firms.get(self.firm_at(id)?)
    }

    pub(super) fn firm_mut(&mut self, id: PermanentId) -> Option<&mut Firm> {
        let i = self.firm_at(id)?;
        self.firms.get_mut(i)
    }

    /// The open workshop of household `owner` that makes `good`.
    pub fn workshop_of(&self, owner: PermanentId, good: usize) -> Option<PermanentId> {
        self.open_firms()
            .find(|f| f.owner == owner && f.lines.iter().any(|&g| usize::from(g) == good))
            .map(|f| f.id)
    }

    /// `minutes` of `who`'s work at make activity `def` for workshop `id`: for tests.
    #[doc(hidden)]
    pub fn firm_make_for_tests(
        &mut self,
        ctx: &mut Ctx,
        who: PermanentId,
        def: usize,
        minutes: u32,
        id: PermanentId,
    ) {
        let (Some(&h), Some(d)) = (self.index.get(&who), ctx.catalog.activities.get(def)) else {
            return;
        };
        let d = d.clone();
        self.firm_make(ctx, h, &d, minutes, id);
    }

    /// Person `who` has been at the work of make activity `def` for workshop `id` since `since`,
    /// one step of work: for tests of crews (M10a slice DT).
    #[doc(hidden)]
    pub fn at_work_for_tests(
        &mut self,
        who: PermanentId,
        def: usize,
        id: PermanentId,
        since: SimTime,
    ) {
        if let Some(&h) = self.index.get(&who)
            && let Some(p) = self.people.get_mut(h)
        {
            p.act.def = def as u16;
            p.act.target = Target::Firm(id);
            p.act.steps = vec![Step::Work { minutes: 60 }];
            p.act.step = 0;
            p.act.step_started = since;
        }
    }

    /// The wage workshop `id` would offer for its line `line` now, as its review would plan it:
    /// for tests of the bell (M10a slice DT).
    #[doc(hidden)]
    pub fn plan_wage_for_tests(
        &self,
        ctx: &Ctx,
        id: PermanentId,
        line: usize,
    ) -> Option<WageOffer> {
        let f = self.firm(id)?;
        let owner = self.household(f.owner)?;
        let costs = self.own_costs_of(ctx, owner);
        let stores = stores_now(owner, ctx.now, ctx.params, &ctx.catalog.goods);
        let holding = self.holding_of(ctx, owner, &stores);
        self.plan_wage_for(ctx, f, line, &costs, &holding, &stores)
    }

    /// Workshop `id` closes for `why`: for tests.
    #[doc(hidden)]
    pub fn close_firm_for_tests(&mut self, ctx: &Ctx, id: PermanentId, why: Exit) {
        self.close_firm(ctx, id, why);
    }

    /// How much of tool `t`'s work the stations workshop `id` holds can do: the fixed tools that
    /// serve for `t` in its own stores, each only when whole (M10a slice DQ; ADR-0033 §4: a firm
    /// holds its fixed tools and machines). Tools that are not fixed are never stations: a
    /// workshop's stock of axes is for sale, not for its work.
    pub(crate) fn station_for(
        &self,
        goods: &[crate::params::GoodDef],
        id: PermanentId,
        t: usize,
    ) -> f64 {
        let Some(f) = self.firm(id) else {
            return 0.0;
        };
        make::serving(goods, t)
            .filter(|&g| is_fixed(goods, g))
            .map(|g| make::in_use(goods, g, f.stores.get(g).copied().unwrap_or(0.0)))
            .sum()
    }

    /// Workshop `id`'s machines and fixed tools (M10a slice DT): each fixed tool among its
    /// stores, how much of it it holds, and the fewest hands it wants at it together.
    pub fn machines_of(
        &self,
        goods: &[crate::params::GoodDef],
        id: PermanentId,
    ) -> Vec<(usize, u8, f64)> {
        let Some(f) = self.firm(id) else {
            return Vec::new();
        };
        f.stores
            .iter()
            .enumerate()
            .filter(|&(g, &held)| is_fixed(goods, g) && held > 1e-9)
            .map(|(g, &held)| {
                let crew = goods[g].tool.as_ref().map_or(1, |t| t.crew.max(1));
                (g, crew, held)
            })
            .collect()
    }

    /// The people at work for workshop `id` now (M10a slice DT): its owners making for it and
    /// its hired hands, each in a step of work there.
    pub fn at_work_for(&self, catalog: &crate::params::Catalog, id: PermanentId) -> usize {
        self.people
            .iter()
            .filter(|(_, q)| {
                q.act.target == Target::Firm(id)
                    && matches!(
                        q.act.steps.get(usize::from(q.act.step)),
                        Some(Step::Work { .. })
                    )
                    && catalog
                        .activities
                        .get(usize::from(q.act.def))
                        .is_some_and(|a| matches!(a.behavior, Behavior::Make | Behavior::Hire))
            })
            .count()
    }

    /// Household `owner`'s fixed tool `good`, `amount` of it, put into its open workshop `id` as
    /// a station (the `owner` channel): the workshop's recipes wear it on its books from then on,
    /// and it is drawn back with the rest of its stores when it closes. False if it is not a
    /// fixed tool, not the owners' workshop, or they do not hold it.
    pub fn put_in_station(&mut self, ctx: &Ctx, id: PermanentId, good: usize, amount: f64) -> bool {
        let (now, params, goods) = (ctx.now, ctx.params, &ctx.catalog.goods);
        let Some(owner) = self.firm(id).filter(|f| f.is_open()).map(|f| f.owner) else {
            return false;
        };
        if !is_fixed(goods, good) || amount.is_nan() || amount <= 0.0 {
            return false;
        }
        let legs = [Leg {
            from: owner,
            to: id,
            good,
            amount,
        }];
        if !self.transfer(now, params, goods, &legs, Channel::Owner) {
            return false;
        }
        let keep = params.firm.book_entries;
        if let Some(f) = self.firm_mut(id) {
            f.books.record(
                Entry {
                    at: now,
                    kind: BookKind::PutIn,
                    good: good as u16,
                    amount: amount as f32,
                    other: Some(owner),
                },
                0.0,
                keep,
            );
        }
        true
    }

    /// Workshop `id`'s stations for `tools` worn by `hours` of its work, each tool's work done by
    /// the longest-lived of its stations in use ([`wears`]), as [`make::wear`] does a
    /// household's; the wear is a cost on its books at what the station is worth to its owners.
    pub(super) fn wear_stations(
        &mut self,
        ctx: &Ctx,
        id: PermanentId,
        tools: &[usize],
        hours: f64,
    ) {
        let goods = &ctx.catalog.goods;
        let keep = ctx.params.firm.book_entries;
        let Some(owner) = self.firm(id).map(|f| f.owner) else {
            return;
        };
        let worth = self.worth_to(ctx, owner);
        let Some(f) = self.firm_mut(id) else {
            return;
        };
        for &t in tools {
            let held = |g: usize| f.stores.get(g).copied().unwrap_or(0.0);
            let Some((g, life)) = make::serving(goods, t)
                .filter(|&g| is_fixed(goods, g) && wears(goods, g, held(g)))
                .filter_map(|g| Some((g, goods.get(g)?.tool.as_ref()?.life_h)))
                .filter(|&(_, life)| life > 0.0)
                .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))
            else {
                continue;
            };
            let worn = (hours.max(0.0) / life).min(held(g));
            if worn <= 0.0 {
                continue;
            }
            f.stores[g] -= worn;
            f.flows.add(Flow::Worn, g, worn);
            f.books.record(
                Entry {
                    at: ctx.now,
                    kind: BookKind::Used,
                    good: g as u16,
                    amount: worn as f32,
                    other: None,
                },
                worn * worth.get(g).copied().unwrap_or(0.0),
                keep,
            );
        }
    }

    /// Household `owner` sets up a workshop to make `good`, founded by `founder`, who is setting
    /// to work making it to sell. Its existing one if it has one.
    pub(super) fn found_firm(
        &mut self,
        ctx: &mut Ctx,
        owner: PermanentId,
        founder: PermanentId,
        good: usize,
    ) -> Option<PermanentId> {
        if let Some(id) = self.workshop_of(owner, good) {
            return Some(id);
        }
        let (settlement, home) = self.household(owner).map(|x| (x.settlement, x.home))?;
        let goods = &ctx.catalog.goods;
        let what = goods.get(good)?.name.to_lowercase();
        let id = ctx.ids.allocate();
        self.firms.push(Firm::new(
            id,
            owner,
            founder,
            settlement,
            good as u16,
            goods.len(),
            ctx.now,
        ));
        self.index_firms();
        self.chronicle_push_firm(
            ctx.now,
            ChronicleKind::WorkshopOpened,
            vec![founder],
            settlement,
            Some(home),
            0.0,
            what,
            id,
        );
        // A workshop building of its household whose firm closed, or that has none, goes to the
        // new one if no older firm of the household lacks one (ADR-0009 §7).
        self.hand_on_workshops(ctx.land, ctx.catalog);
        Some(id)
    }

    /// Every workshop building no open firm works in ([`Population::free_workshop`]) goes to an
    /// open firm of its household that has no building of its own, the oldest first (ADR-0009 §7:
    /// a closed firm's building stays, and the household's next firm works in it). Done when a
    /// firm is founded and each day, so a firm that closes passes its building on by the next.
    pub fn hand_on_workshops(&self, land: &mut civ_land::Land, catalog: &crate::params::Catalog) {
        for i in 0..land.buildings.len() {
            if !self.free_workshop(catalog, &land.buildings[i]) {
                continue;
            }
            let owner = land.buildings[i].household;
            let taker = self
                .open_firms()
                .filter(|f| {
                    f.owner == owner
                        && !land
                            .buildings
                            .iter()
                            .any(|b| b.firm == Some(f.id) && b.standing())
                })
                .map(|f| f.id)
                .min();
            if taker.is_some() {
                land.buildings[i].firm = taker;
            }
        }
    }

    /// Whether building `b` is a standing workshop no open firm works in: one whose firm closed,
    /// or that never had one. A house for drives is none (slice B21).
    pub fn free_workshop(&self, catalog: &crate::params::Catalog, b: &civ_land::Building) -> bool {
        catalog.use_of(&b.spec.program) == Some(PlotUse::Work)
            && !catalog.houses_drives(&b.spec.program)
            && b.standing()
            && b.firm
                .is_none_or(|f| self.firm(f).is_none_or(|f| !f.is_open()))
    }

    /// Where firm `id` works: the middle of its workshop building, once that has its roof on;
    /// `None` while it works in its owners' home.
    pub fn firm_site(
        &self,
        land: &civ_land::Land,
        catalog: &crate::params::Catalog,
        id: PermanentId,
    ) -> Option<(f32, f32)> {
        self.firm(id)?;
        land.buildings
            .iter()
            .find(|b| {
                b.firm == Some(id)
                    && b.roofed()
                    && catalog.use_of(&b.spec.program) == Some(PlotUse::Work)
            })
            .map(|b| crate::build::centre_m(&b.spec))
    }

    /// [`Self::firm_site`] of every firm that has a site, from one pass over the buildings: for a
    /// caller that asks of many firms (an exact cut, ADR-0028 §1: the first roofed workshop
    /// building of each, as `firm_site` finds it).
    fn firm_sites(
        &self,
        land: &civ_land::Land,
        catalog: &crate::params::Catalog,
    ) -> civ_core::FastMap<PermanentId, (f32, f32)> {
        let mut out: civ_core::FastMap<PermanentId, (f32, f32)> = Default::default();
        for b in &land.buildings {
            if let Some(id) = b.firm
                && !out.contains_key(&id)
                && b.roofed()
                && catalog.use_of(&b.spec.program) == Some(PlotUse::Work)
            {
                out.insert(id, crate::build::centre_m(&b.spec));
            }
        }
        out
    }

    /// How many are working for firm `id` now, owners and hired hands: those whose work is for it
    /// and under way.
    fn working_for(&self, ctx: &Ctx, id: PermanentId) -> usize {
        self.people
            .iter()
            .filter(|(_, q)| {
                q.act.target == Target::Firm(id)
                    && matches!(
                        q.act.steps.get(usize::from(q.act.step)),
                        Some(Step::Work { .. })
                    )
                    && ctx
                        .catalog
                        .activities
                        .get(usize::from(q.act.def))
                        .is_some_and(|a| matches!(a.behavior, Behavior::Make | Behavior::Hire))
            })
            .count()
    }

    /// Runs the machines of the sessions held in a household-resolved day (M10a slice DT;
    /// ADR-0032 §2, crews met in aggregate), by the rule of a day lived by the minute
    /// ([`make::machine_minutes`]; slice B11a). Such a day has no hours, so every hand is taken to
    /// begin at the bell and to work its own sessions one after another, to the shift's end: hands
    /// who would have followed each other through a day at one machine are at it together here, and
    /// one who gave a shift in each half of the day (each half is weighed for itself) is at the
    /// machine for one. All they gave is on the books, as they are paid for it.
    pub(super) fn run_held_crews(&mut self, ctx: &mut Ctx) {
        let held = std::mem::take(&mut self.crew_held);
        let catalog = ctx.catalog;
        let mut stints: Vec<Stint> = Vec::with_capacity(held.len());
        let todays = crew_shift(ctx).1;
        for s in held {
            let recipe = s.def.recipe.and_then(|r| catalog.recipes.get(r));
            let Some(machine) = recipe.and_then(|r| make::machine_of(&catalog.goods, r)) else {
                continue;
            };
            let own = stints.iter().filter(|x| x.held.who == s.who);
            let begun = own.map(|x| x.end).max().unwrap_or(0);
            // The shift it hires for, or with nobody hired the one it would.
            let hires = self.firm(s.works).and_then(|f| f.wage);
            let shift = hires.map_or(0, |w| w.shift_min);
            let shift = i64::from(if shift > 0 { shift } else { todays });
            stints.push(Stint {
                machine,
                begun,
                end: (begun + i64::from(s.minutes)).min(shift),
                held: s,
            });
        }
        // As they end, those who end together as they were held.
        stints.sort_by_key(|x| x.end);
        for (i, x) in stints.iter().enumerate() {
            let works = x.held.works;
            let still: Vec<i64> = stints[i + 1..]
                .iter()
                .filter(|y| {
                    y.held.works == works
                        && y.machine == x.machine
                        && y.held.who != x.held.who
                        && y.begun < x.end
                })
                .map(|y| y.begun)
                .collect();
            let (tool, crew) = x.machine;
            let machines = self.machines_standing(&catalog.goods, works, tool);
            let ran = make::machine_minutes(x.begun, &still, x.end, crew, machines);
            let mut hands: Vec<Handle<Person>> = stints
                .iter()
                .filter(|y| y.held.works == works)
                .map(|y| y.held.who)
                .collect();
            hands.sort_unstable();
            hands.dedup();
            self.firm_session(
                ctx,
                x.held.who,
                &x.held.def,
                (x.held.minutes, ran, hands.len()),
                works,
            );
        }
    }

    /// Sessions at works' machines that want a crew, as a household-resolved day would hold
    /// them (`on`), and their run: for tests.
    #[doc(hidden)]
    pub fn resolving_for_tests(&mut self, ctx: &mut Ctx, on: bool) {
        self.resolving = on;
        if !on {
            self.run_held_crews(ctx);
        }
    }

    /// How many machines `tool`, wanting a crew, `works` has standing to be worked: those in its
    /// stores, or if it has none its owners'. One worn below whole in its shift is worked to the
    /// shift's end, so a machine counts while no more than a tenth of it is worn away, and there is
    /// always the one its hands are at.
    fn machines_standing(
        &self,
        goods: &[crate::params::GoodDef],
        works: PermanentId,
        tool: usize,
    ) -> usize {
        let standing = |stores: &[f64]| -> usize {
            make::serving(goods, tool)
                .filter(|&g| is_fixed(goods, g))
                .map(|g| (stores.get(g).copied().unwrap_or(0.0).max(0.0) + 0.1).floor() as usize)
                .sum()
        };
        let Some(f) = self.firm(works) else {
            return 1;
        };
        let owners = || self.household(f.owner).map_or(0, |x| standing(&x.stores));
        match standing(&f.stores) {
            0 => owners().max(1),
            n => n,
        }
    }

    /// The machine wanting a crew that person `q`'s work is at (M10a slice DT): its activity's, or
    /// for a hired hand that of the work its works hires for.
    fn machine_at(&self, ctx: &Ctx, q: &Person) -> Option<usize> {
        let of = |def: usize| {
            let r = ctx.catalog.activities.get(def)?.recipe?;
            make::machine_of(&ctx.catalog.goods, ctx.catalog.recipes.get(r)?).map(|(t, _)| t)
        };
        let def = usize::from(q.act.def);
        match (ctx.catalog.activities.get(def)?.behavior, q.act.target) {
            (Behavior::Make, _) => of(def),
            (Behavior::Hire, Target::Firm(id)) => of(usize::from(self.firm(id)?.wage?.activity)),
            _ => None,
        }
    }

    /// Of the `minutes` person `h` has now been at `recipe`, for `works` or at home, those its
    /// machine's running answers for (slice B11a; [`make::machine_minutes`]): a machine that wants
    /// a crew runs while it has one, once however many hands are near it (M10a slice DT; ADR-0033
    /// §8). All of them where one hand works alone.
    ///
    /// The others at it are those in a step of work at the same machine, for the same works or at
    /// the same household's.
    pub(super) fn machine_ran(
        &self,
        ctx: &Ctx,
        h: Handle<Person>,
        recipe: &crate::params::RecipeDef,
        minutes: u32,
        works: Option<PermanentId>,
    ) -> u32 {
        let goods = &ctx.catalog.goods;
        let Some((tool, crew)) = make::machine_of(goods, recipe) else {
            return minutes;
        };
        let Some(p) = self.people.get(h) else {
            return 0;
        };
        let same = |q: &Person| match works {
            Some(id) => q.act.target == Target::Firm(id) && self.machine_at(ctx, q) == Some(tool),
            None => q.household == p.household && q.act.def == p.act.def,
        };
        let others: Vec<i64> = self
            .people
            .iter()
            .filter(|&(k, q)| {
                let step = q.act.steps.get(usize::from(q.act.step));
                k != h && matches!(step, Some(Step::Work { .. })) && same(q)
            })
            .map(|(_, q)| q.act.step_started.minutes())
            .collect();
        let machines = works.map_or(1, |id| self.machines_standing(goods, id, tool));
        let begun = p.act.step_started.minutes();
        make::machine_minutes(begun, &others, begun + i64::from(minutes), crew, machines)
    }

    /// Brings a firm's stores up to now, under its owners' roof when they have one.
    pub(super) fn settle_firm(&mut self, ctx: &Ctx, id: PermanentId) {
        let sheltered = self
            .firm(id)
            .and_then(|f| self.household(f.owner))
            .is_some_and(|x| x.sheltered);
        if let Some(f) = self.firm_mut(id) {
            f.settle_stores(ctx.now, &ctx.catalog.goods, sheltered);
        }
    }

    /// What a household's goods are worth to it, hours of its own work a unit (0 where it has no
    /// way to get a good: such a good is booked at no cost).
    fn worth_to(&self, ctx: &Ctx, household: PermanentId) -> Vec<f64> {
        match self.household(household).cloned() {
            Some(hh) => self
                .own_costs_of(ctx, &hh)
                .into_iter()
                .map(|c| c.unwrap_or(0.0))
                .collect(),
            None => vec![0.0; ctx.catalog.goods.len()],
        }
    }

    /// `minutes` of person `h`'s work at a session of make activity `def` for workshop `id`:
    /// its owners put in what the work uses (the `owner` channel), what is made is the
    /// workshop's, the owners' tools are worn, and the person's skill is practised. The books
    /// record it all, the inputs at what they cost the owners.
    pub(super) fn firm_make(
        &mut self,
        ctx: &mut Ctx,
        h: Handle<Person>,
        def: &ActivityDef,
        minutes: u32,
        id: PermanentId,
    ) {
        let Some(recipe) = def.recipe.and_then(|r| ctx.catalog.recipes.get(r)) else {
            return;
        };
        if self.resolving && self.firm(id).is_some_and(Firm::is_open) {
            let day = ctx.now.day_index();
            self.day_hands.entry(id).or_default().worked(h, day);
        }
        // In a household-resolved day the session at a machine wanting a crew is held, and the
        // machine run once the settlement's day is lived (ADR-0032 §2).
        if self.resolving && make::machine_of(&ctx.catalog.goods, recipe).is_some() {
            self.crew_held.push(HeldSession {
                works: id,
                def: def.clone(),
                who: h,
                minutes,
            });
            return;
        }
        let ran = self.machine_ran(ctx, h, recipe, minutes, Some(id));
        // Who works for it at once, this person among them (still at the work).
        let at_once = self.working_for(ctx, id);
        self.firm_session(ctx, h, def, (minutes, ran, at_once), id);
    }

    /// [`Self::firm_make`], once it is known how long what it is worked with ran: of the
    /// `minutes` person `h` gave, `ran` make, take power and wear its tools, and all are work on
    /// the works' books and practice of the hand's own (slice B11a). `at_once` worked there.
    fn firm_session(
        &mut self,
        ctx: &mut Ctx,
        h: Handle<Person>,
        def: &ActivityDef,
        (minutes, ran, at_once): (u32, u32, usize),
        id: PermanentId,
    ) {
        let (now, params) = (ctx.now, ctx.params);
        let Some(recipe) = def.recipe.and_then(|r| ctx.catalog.recipes.get(r)) else {
            return;
        };
        self.settle_yards(ctx, id, recipe);
        let Some(p) = self.people.get(h) else {
            return;
        };
        let Some(owner) = self.firm(id).filter(|f| f.is_open()).map(|f| f.owner) else {
            return;
        };
        let hired = p.household != owner;
        let who = p.id;
        let skill = recipe
            .skill
            .and_then(|k| ctx.catalog.skills.get(k).map(|s| (k, s)));
        let level = skill.map_or(0.0, |(k, _)| p.skill(k));
        // The works' place is its owners'.
        let place = self.household(owner).and_then(|x| x.settlement);
        let speed = self.pace_at(ctx.catalog, place, recipe, level)
            * interpolate(&params.capacity_by_age, p.age_years(now))
            * def.rate
            * self.work_factor_of(ctx, owner, def);
        let quality = skill.map_or(1.0, |(_, s)| interpolate(&s.quality, level));
        let hours = f64::from(minutes) / 60.0;
        let ran_h = f64::from(ran) / 60.0;
        let mut units = make::units_in(recipe, f64::from(ran), speed);
        // A powered recipe makes no more than its drives deliver over the session (M10a slice DR;
        // ADR-0033 §5; B17): its own, and its owners', as their tools.
        let session = self.session_at(ctx, id, recipe, ran_h, units);
        units = session.units;
        // What the recipe takes from the owners' stores for what can be made in the time (never
        // the seed: a workshop's work is not hunger's), and what it gives.
        let goods = &ctx.catalog.goods;
        let Some(hd) = self.hh_index.get(&owner).copied() else {
            return;
        };
        let Some(x) = self.households.get_mut(hd) else {
            return;
        };
        let members = x.members.len().max(1);
        x.settle_stores(now, goods, &home_hearth(params, members));
        x.stores.resize(goods.len(), 0.0);
        // Goods in progress (M10a slice DQ): what another of its lines made is taken from its own
        // stock before its owners put any in.
        let output = recipe.outputs.first().map_or(usize::MAX, |&(g, _)| g);
        let wip: Vec<f64> = match self.firm(id) {
            Some(f) => (0..goods.len()).map(|g| f.in_progress(g, output)).collect(),
            None => vec![0.0; goods.len()],
        };
        // A batch (ADR-0033 §2), as a household's: those of this recipe whose days are past are
        // opened into its stores, and another is started unless one is still under way.
        let today = now.day_index();
        let batch = def.recipe.filter(|_| recipe.elapsed_days > 0.0);
        let (opened, running): (Vec<(f64, f64)>, bool) = match (batch, self.firm(id)) {
            (Some(ri), Some(f)) => (
                f.batches
                    .iter()
                    .filter(|b| b.recipe == ri && b.ends_day <= today)
                    .map(|b| (b.units, b.quality))
                    .collect(),
                f.batches
                    .iter()
                    .any(|b| b.recipe == ri && b.ends_day > today),
            ),
            _ => (Vec::new(), false),
        };
        let Some(x) = self.households.get_mut(hd) else {
            return;
        };
        let before: Vec<f64> = x.stores.iter().zip(&wip).map(|(h, w)| h + w).collect();
        // What its engine will burn is set aside from what the recipe may take.
        let aside: Vec<f64> = before
            .iter()
            .enumerate()
            .map(|(g, kg)| session.aside(owner, g).min(kg.max(0.0)))
            .collect();
        let mut after: Vec<f64> = before.iter().zip(&aside).map(|(b, a)| b - a).collect();
        let mut started = 0.0;
        // The units its power turned.
        let turned;
        if batch.is_some() {
            for &(u, q) in &opened {
                make::give(recipe, &mut after, goods, u, q);
            }
            if !running {
                started = make::start(recipe, &mut after, goods, units, false, &[]);
            }
            turned = started;
        } else {
            turned = make::apply(recipe, &mut after, goods, units, quality, false, &[]);
        }
        for (kg, a) in after.iter_mut().zip(&aside) {
            *kg += a;
        }
        let used: Vec<(usize, f64)> = before
            .iter()
            .zip(&after)
            .enumerate()
            .filter(|(_, (b, a))| *b > *a)
            .map(|(g, (b, a))| (g, b - a))
            .collect();
        // What its owners put in: what was used beyond its own goods in progress.
        let taken: Vec<(usize, f64)> = used
            .iter()
            .map(|&(g, kg)| (g, kg - kg.min(wip[g])))
            .filter(|&(_, kg)| kg > 0.0)
            .collect();
        let made: Vec<(usize, f64)> = before
            .iter()
            .zip(&after)
            .enumerate()
            .filter(|(_, (b, a))| *a > *b)
            .map(|(g, (b, a))| (g, a - b))
            .collect();
        let legs: Vec<Leg> = taken
            .iter()
            .map(|&(good, amount)| Leg {
                from: owner,
                to: id,
                good,
                amount,
            })
            .collect();
        let put_in = legs.is_empty() || self.transfer(now, params, goods, &legs, Channel::Owner);
        let worth = self.worth_to(ctx, owner);
        let keep = params.firm.book_entries;
        if let Some(f) = self.firm_mut(id) {
            if put_in && let Some(ri) = batch {
                f.batches
                    .retain(|b| !(b.recipe == ri && b.ends_day <= today));
                if started > 0.0 {
                    f.batches.push(crate::person::Batch {
                        recipe: ri,
                        units: started,
                        quality,
                        ends_day: today + recipe.elapsed_days.ceil() as i64,
                    });
                }
            }
            if put_in && (!made.is_empty() || started > 0.0) {
                for &(g, amount) in &used {
                    let theirs = taken.iter().find(|t| t.0 == g).map_or(0.0, |t| t.1);
                    f.stores[g] -= amount;
                    f.flows.add(Flow::Used, g, amount);
                    let entry = |kind, amount: f64, other| Entry {
                        at: now,
                        kind,
                        good: g as u16,
                        amount: amount as f32,
                        other,
                    };
                    if theirs > 0.0 {
                        f.books
                            .record(entry(BookKind::PutIn, theirs, Some(owner)), 0.0, keep);
                    }
                    f.books.record(
                        entry(BookKind::Used, amount, (theirs > 0.0).then_some(owner)),
                        amount * worth[g],
                        keep,
                    );
                }
                for &(g, amount) in &made {
                    f.stores[g] += amount;
                    f.flows.add(Flow::Made, g, amount);
                    f.books.record(
                        Entry {
                            at: now,
                            kind: BookKind::Made,
                            good: g as u16,
                            amount: amount as f32,
                            other: None,
                        },
                        0.0,
                        keep,
                    );
                }
            }
            f.books.worked(now, hours, hired);
            f.saw_at_once(u8::try_from(at_once).unwrap_or(u8::MAX), now.day_index());
        }
        // Food made by someone shedding carries what they passed to it (ADR-0045).
        if put_in && !made.is_empty() {
            self.food_made(ctx, who, id, &made, hours);
        }
        // What turned it is taken from its drives, the fuel of its owners' stores on its books.
        if put_in {
            self.turn_works(ctx, (id, owner), recipe, &session, turned, &worth);
            let practised = make::practice_min(&ctx.catalog.goods, recipe, turned, speed);
            self.practised(ctx.catalog, owner, recipe, practised);
        }
        // Its stations do the work they can and wear on its books; the owners' tools do the rest.
        // They wear by the hours they ran, a machine's once however many hands were at it.
        let goods = &ctx.catalog.goods;
        let (stations, theirs): (Vec<usize>, Vec<usize>) =
            session.worn(goods, recipe).iter().partition(|&&t| {
                let whole = self.station_for(goods, id, t) >= crate::decide::MIN_TOOL;
                whole
                    || self
                        .firm(id)
                        .is_some_and(|f| machine_worked(goods, t, &f.stores))
            });
        if !stations.is_empty() {
            self.wear_stations(ctx, id, &stations, ran_h);
        }
        self.wear_tools(ctx, owner, &theirs, ran_h);
        if let (Some((k, s)), Some(p)) = (skill, self.people.get_mut(h)) {
            let next = s.practised(p.skill(k), hours);
            p.set_skill(k, next);
        }
    }

    /// What turned `made` units of `recipe` at workshop `id` of household `owner` is taken from the
    /// drives (slice B17), and the fuel its owners' stores gave is on its books as put in and used,
    /// at what it is `worth` to them.
    fn turn_works(
        &mut self,
        ctx: &mut Ctx,
        (id, owner): (PermanentId, PermanentId),
        recipe: &crate::params::RecipeDef,
        session: &super::drive::Session,
        made: f64,
        worth: &[f64],
    ) {
        let turn = self.settle_session(ctx, id, recipe, session, made);
        let (at, keep) = (ctx.now, ctx.params.firm.book_entries);
        let Some(f) = self.firm_mut(id) else {
            return;
        };
        for (whose, fuel, kg) in turn.gives.iter().filter_map(|g| g.burn) {
            if whose != owner || kg <= 0.0 {
                continue;
            }
            for (kind, cost) in [
                (BookKind::PutIn, 0.0),
                (BookKind::Used, kg * worth.get(fuel).copied().unwrap_or(0.0)),
            ] {
                let entry = Entry {
                    at,
                    kind,
                    good: fuel as u16,
                    amount: kg as f32,
                    other: Some(owner),
                };
                f.books.record(entry, cost, keep);
            }
        }
    }

    /// Workshop `id` on its owners' review day: it plans the work it would hire and its wage;
    /// its owners draw out what it was paid, beyond what it keeps to pay wages, and any of its
    /// goods they now need themselves, and put in what the wages will need; it posts terms for
    /// its stock as they would for theirs; its stock is valued for the month; and once it has
    /// sold nothing for `idle_close_days` it is given up.
    pub(super) fn review_firm(&mut self, ctx: &Ctx, id: PermanentId) {
        let (now, params) = (ctx.now, ctx.params);
        let Some(f) = self.firm(id).filter(|f| f.is_open()) else {
            return;
        };
        let (owner, settlement) = (f.owner, f.settlement);
        let since = f.last_sale.unwrap_or(f.founded);
        let Some(hh) = self.household(owner).cloned() else {
            self.close_firm(ctx, id, Exit::OwnerGone);
            return;
        };
        if (now.minutes() - since.minutes()) as f64 / 1440.0 > params.firm.idle_close_days {
            // Barred, when a licence binding its owners covers what it makes and it holds such
            // goods but offers none of them: its owners kept the licence (M7c slice BX).
            let goods = &ctx.catalog.goods;
            let purpose = |g: usize| goods.get(g).map(|d| d.purpose);
            let barred = self.firm(id).is_some_and(|f| {
                self.privileges_binding(ctx, owner).iter().any(|(_, _, d)| {
                    let covered = |g: usize| purpose(g) == Some(d.purpose);
                    d.grant == crate::polity::Grant::Licence
                        && f.lines.iter().any(|&g| covered(usize::from(g)))
                        && f.stores
                            .iter()
                            .enumerate()
                            .any(|(g, &kg)| covered(g) && kg >= 1.0)
                        && !f.offers.iter().any(|o| covered(usize::from(o.good)))
                })
            });
            self.close_firm(ctx, id, if barred { Exit::Barred } else { Exit::Idle });
            return;
        }
        self.settle_firm(ctx, id);
        let goods = &ctx.catalog.goods;
        let owner_stores = stores_now(&hh, now, params, goods);
        let holding = self.holding_of(ctx, &hh, &owner_stores);
        let costs = self.own_costs_of(ctx, &hh);
        let Some(f) = self.firm(id) else {
            return;
        };
        let wage = self.plan_wage(ctx, f, &costs, &holding, &owner_stores);
        // What the wages until the next review need of the good they are paid in.
        let reserve = wage.map_or((usize::MAX, 0.0), |w| {
            (
                usize::from(w.pay),
                f64::from(w.per_hour) * f64::from(w.hours),
            )
        });
        let mut draws = Vec::new();
        let mut put_in = Vec::new();
        for (g, &kg) in f.stores.iter().enumerate() {
            let take = if f.lines.iter().any(|&l| usize::from(l) == g) {
                // What its owners lack of it themselves.
                (holding.keep.get(g).copied().unwrap_or(0.0)
                    - owner_stores.get(g).copied().unwrap_or(0.0))
                .clamp(0.0, kg.max(0.0))
            } else if g == reserve.0 {
                (kg - reserve.1).max(0.0)
            } else {
                kg.max(0.0)
            };
            if take > 1e-9 {
                draws.push(Leg {
                    from: id,
                    to: owner,
                    good: g,
                    amount: take,
                });
            }
        }
        if reserve.1 > 0.0 {
            let short = reserve.1 - f.stores.get(reserve.0).copied().unwrap_or(0.0);
            if short > 1e-9 {
                put_in.push(Leg {
                    from: owner,
                    to: id,
                    good: reserve.0,
                    amount: short,
                });
            }
        }
        let keep = params.firm.book_entries;
        for (legs, kind) in [(draws, BookKind::Drawn), (put_in, BookKind::PutIn)] {
            if !legs.is_empty()
                && self.transfer(now, params, goods, &legs, Channel::Owner)
                && let Some(f) = self.firm_mut(id)
            {
                for l in &legs {
                    f.books.record(
                        Entry {
                            at: now,
                            kind,
                            good: l.good as u16,
                            amount: l.amount as f32,
                            other: Some(owner),
                        },
                        0.0,
                        keep,
                    );
                }
            }
        }
        // Terms for its stock, at its owners' costs, in what they want.
        let Some(f) = self.firm(id) else {
            return;
        };
        let stock: Vec<(usize, f64)> = f
            .lines
            .iter()
            .map(|&g| usize::from(g))
            .filter_map(|g| {
                let held = f.stores.get(g).copied().unwrap_or(0.0);
                let least = if goods.get(g).is_some_and(|d| d.tool.is_some()) {
                    super::market::MIN_OFFER_TOOL
                } else {
                    super::market::MIN_OFFER_KG
                };
                (held >= least).then_some((g, held))
            })
            .collect();
        let old = f.offers.clone();
        let mut weighed = TermsWeighed::default();
        let rows = match settlement {
            Some(s) => {
                let count = &mut weighed;
                self.post_terms(
                    ctx,
                    (owner, s),
                    &costs,
                    &costs,
                    &holding,
                    &stock,
                    &old,
                    count,
                )
            }
            None => Vec::new(),
        };
        let worth: f64 = stock
            .iter()
            .map(|&(g, units)| units * costs.get(g).copied().flatten().unwrap_or(0.0))
            .sum();
        // Its wage stays on record when it hires no one, so work under way is paid at it.
        let wage = wage.or_else(|| {
            self.firm(id).and_then(|f| f.wage).map(|w| WageOffer {
                hours: 0.0,
                taken: 0.0,
                ..w
            })
        });
        // A privilege that binds its owners, kept, withdraws the offers it covers (M7c slice BX).
        let rows = match self.firm(id).map(|f| f.owner) {
            Some(owner) => self.keep_privileges(ctx, owner, rows).0,
            None => rows,
        };
        self.terms_weighed.add(&weighed);
        if let Some(f) = self.firm_mut(id) {
            f.offers = rows;
            f.wage = wage;
            f.books.month_mut(now).stock_h = worth as f32;
        }
        self.watch_posted(id, now);
    }

    /// The work workshop `f` would hire until its next review, and its wage (ADR-0006 §5;
    /// research 08-10 §5.3): what buyers want of its line beyond its stock (wants nobody met,
    /// and a review's share of what sold lately), in hours of its recipe, no more than
    /// `max_hire_hours`. The wage starts at `wage_share` of what an hour's work adds at middling
    /// skill (its terms less the inputs, in hours of its owners' work) and rises by
    /// `wage_max_change` at each wage review while hours go untaken (08-10 §5.6), never above
    /// all of it: hired work always pays the workshop.
    /// It is paid in the settlement's money, or else in what neighbours most accept of what it or
    /// its owners can spare (never a tool), for as many hours as that covers.
    /// A workshop of several lines (M10a slice DQ) hires for the line with the most work wanted,
    /// the first on a tie.
    fn plan_wage(
        &self,
        ctx: &Ctx,
        f: &Firm,
        costs: &[Option<f64>],
        holding: &super::market::Holding,
        owner_stores: &[f64],
    ) -> Option<WageOffer> {
        let mut best: Option<WageOffer> = None;
        for &line in &f.lines {
            let offer = self.plan_wage_for(ctx, f, usize::from(line), costs, holding, owner_stores);
            if let Some(o) = offer
                && best.is_none_or(|b| o.hours > b.hours)
            {
                best = Some(o);
            }
        }
        best
    }

    /// The wage workshop `f` would offer for work on its line `line`, as [`Self::plan_wage`].
    fn plan_wage_for(
        &self,
        ctx: &Ctx,
        f: &Firm,
        line: usize,
        costs: &[Option<f64>],
        holding: &super::market::Holding,
        owner_stores: &[f64],
    ) -> Option<WageOffer> {
        let (params, catalog) = (ctx.params, ctx.catalog);
        let fp = &params.firm;
        let ways = || {
            catalog.activities.iter().enumerate().filter_map(|(i, a)| {
                let ri = a.recipe?;
                let r = catalog.recipes.get(ri)?;
                (a.behavior == Behavior::Make && r.outputs.first().is_some_and(|&(g, _)| g == line))
                    .then_some((i, ri, r))
            })
        };
        // A machine wanting a crew that the works holds, and a way its owners know that works it
        // (M10a slice DT).
        let goods = &catalog.goods;
        let owner = self.household(f.owner);
        let knows = |r: &crate::params::RecipeDef| {
            r.technique
                .is_none_or(|t| owner.is_some_and(|x| self.household_knows(&x.members, t)))
        };
        let machine = |r: &crate::params::RecipeDef| {
            make::crew_of(goods, r) > 1
                && knows(r)
                && r.tools.iter().all(|&t| {
                    goods[t].tool.as_ref().is_none_or(|x| x.crew <= 1)
                        || self.station_for(goods, f.id, t) >= crate::decide::MIN_TOOL
                })
        };
        let market = self.market(f.settlement?)?;
        let review = f64::from(params.market.review_days.max(1));
        let share = 1.0 - 0.5f64.powf(review / params.market.memory_days.max(1e-6));
        let wanted = market.unmet.get(line).copied().unwrap_or(0.0)
            + market.sold.get(line).copied().unwrap_or(0.0) * share
            - f.stores.get(line).copied().unwrap_or(0.0);
        if wanted <= 0.0 {
            return None;
        }
        // Of the ways its owners know that can be worked now, with its stations, their tools and
        // its power, the one that costs the fewest of their hours for what is wanted (slice B03);
        // a machine's first where they cost the same.
        let ready = |r: &crate::params::RecipeDef| {
            let held = |g: usize| owner_stores.get(g).copied().unwrap_or(0.0);
            knows(r)
                && (make::crew_of(goods, r) <= 1 || machine(r))
                && r.tools.iter().all(|&t| {
                    make::tools_for(goods, t, &held) >= crate::decide::MIN_TOOL
                        || self.station_for(goods, f.id, t) >= crate::decide::MIN_TOOL
                        || self.place_filled(ctx, f.id, r, t)
                })
                && self.turns(ctx, f.id, r)
        };
        let mut able: Vec<(usize, usize)> = ways()
            .filter(|&(_, _, r)| ready(r))
            .map(|(i, ri, _)| (i, ri))
            .collect();
        able.sort_by_key(|&(_, ri)| !machine(&catalog.recipes[ri]));
        let cheapest = owner.and_then(|hh| {
            let own = || costs.to_vec();
            let weigh = super::ways::Ways::new(self, ctx, hh, owner_stores, &own).at_works(f.id);
            make::cheapest(&able, &|_| true, &|(_, ri)| {
                make::Weigh::hours(&weigh, ri, line, wanted)
            })
        });
        // Where none can be worked yet, never a way wanting a crew at a machine it cannot work.
        let (activity, recipe) = cheapest
            .map(|(i, ri)| (i, &catalog.recipes[ri]))
            .or_else(|| ways().map(|(i, _, r)| (i, r)).find(|&(_, r)| machine(r)))
            .or_else(|| {
                ways()
                    .map(|(i, _, r)| (i, r))
                    .find(|&(_, r)| make::crew_of(goods, r) <= 1)
            })
            .or_else(|| ways().map(|(i, _, r)| (i, r)).next())?;
        if recipe.unit_h <= 0.0 {
            return None;
        }
        let ask = costs.get(line).copied().flatten()? * (1.0 + params.market.margin);
        let inputs: f64 = recipe
            .inputs
            .iter()
            .map(|&(g, a)| a * costs.get(g).copied().flatten().unwrap_or(0.0))
            .sum();
        // An hour of any hand's, all of a machine's crew at a unit (B11a), and as few hours as
        // its owners' place has come to need: what they ask for the good falls with those, and an
        // hour's pay would fall too, though each hour makes more (slice B14a).
        let place = owner.and_then(|x| x.settlement);
        let hands_h = make::hands_h(goods, recipe) * self.hours_share_at(catalog, place, recipe);
        let adds = (ask - inputs) / hands_h;
        if adds <= 0.0 {
            return None;
        }
        let day = ctx.now.day_index();
        let (mut hour_h, mut reviewed) = (adds * fp.wage_share, day);
        if let Some(w) = f.wage {
            hour_h = f64::from(w.hour_h);
            reviewed = w.reviewed;
            if day - w.reviewed >= i64::from(fp.wage_review_days) {
                if w.open_hours() > 0.5 {
                    hour_h *= 1.0 + fp.wage_max_change;
                }
                reviewed = day;
            }
        }
        let hour_h = hour_h.min(adds);
        let money = self.money_of(f.settlement, &params.market);
        let accepted = market.acceptance();
        let spare = |g: usize| {
            f.stores.get(g).copied().unwrap_or(0.0).max(0.0)
                + (owner_stores.get(g).copied().unwrap_or(0.0)
                    - holding.keep.get(g).copied().unwrap_or(0.0))
                .max(0.0)
        };
        let (pay, cost, have) = catalog
            .goods
            .iter()
            .enumerate()
            .filter(|(g, d)| d.tool.is_none() && !d.kept_back() && *g != line)
            .filter_map(|(g, _)| {
                let cost = costs.get(g).copied().flatten().filter(|&c| c > 0.0)?;
                let have = spare(g);
                (have * cost >= hour_h).then_some((g, cost, have))
            })
            .max_by(|a, b| {
                (money == Some(a.0))
                    .cmp(&(money == Some(b.0)))
                    .then(
                        accepted
                            .get(a.0)
                            .copied()
                            .unwrap_or(0.0)
                            .total_cmp(&accepted.get(b.0).copied().unwrap_or(0.0)),
                    )
                    .then((a.2 * a.1).total_cmp(&(b.2 * b.1)))
                    .then(b.0.cmp(&a.0))
            })?;
        let per_hour = hour_h / cost;
        let hours = (wanted * hands_h)
            .min(fp.max_hire_hours)
            .min(have / per_hour);
        // A works whose machines want a crew rings a bell at sunrise and hires for its shift, by
        // daylight (M10a slice DT; ADR-0033 §8).
        let (bell_min, shift_min) = if make::crew_of(&catalog.goods, recipe) > 1 {
            crew_shift(ctx)
        } else {
            (0, 0)
        };
        (hours >= 1.0).then_some(WageOffer {
            activity: activity as u16,
            pay: pay as u16,
            per_hour: per_hour as f32,
            hour_h: hour_h as f32,
            hours: hours as f32,
            taken: 0.0,
            reviewed,
            bell_min,
            shift_min,
        })
    }

    /// The paid work a person of household `hh` could go and do: of the workshops of its
    /// settlement hiring (not its own), the one whose pay is worth most to the household, the
    /// work wanted, the walk (`reach`, from home) and what the pay brings it (food it is short
    /// of, or goods at what they are worth to it). `session_min` is the longest session; `known`
    /// what the decision asking already knew of the household (its own costs and capped tool
    /// wants), not worked out again (an exact cut, ADR-0028 §1).
    pub(crate) fn best_job(
        &self,
        ctx: &Ctx,
        hh: &Household,
        stores: &[f64],
        field_key: PermanentId,
        session_min: f64,
        known: Option<super::market::Known<'_>>,
    ) -> Option<JobOption> {
        let settlement = hh.settlement?;
        let home = self.homes.get(&field_key)?;
        let reach = &home.reach;
        let hiring: Vec<(&Firm, WageOffer)> = self
            .open_firms()
            .filter(|f| f.owner != hh.id && f.settlement == Some(settlement))
            // A workshop that owes wages hires nobody until it has paid them (M7d slice CB).
            .filter(|f| !self.order.credit.owes(f.id))
            .filter_map(|f| f.wage.filter(|w| w.open_hours() >= 0.5).map(|w| (f, w)))
            .collect();
        // Field work the settlement's other households would hire (§8 17, fourth), and another
        // settlement's whose fields lie within the work's walk of home (§8 23, first): a
        // neighbouring village's hands, not a gang come from afar. Weighed within a bounded
        // search (the owner's decisions of 2026-11-26): contacts first, then the employers within
        // reach kept for the travel field (`field_search`).
        let (reaping, unreached) = self
            .field_search(ctx, hh, settlement, field_key, ctx.now.day_index())
            .map(|s| (s.found, s.unreached))
            .unwrap_or_default();
        if hiring.is_empty() && reaping.is_empty() && unreached.is_empty() {
            return None;
        }
        let (catalog, goods) = (ctx.catalog, &ctx.catalog.goods);
        let costs = match known {
            Some(k) => k.costs.get_or_init(|| self.own_costs_of(ctx, hh)).clone(),
            None => self.own_costs_of(ctx, hh),
        };
        let holding_here;
        let holding: &super::market::Holding = match known {
            Some(k) => self.holding_known(ctx, hh, stores, k),
            None => {
                holding_here = self.holding_with(ctx, hh, stores, None);
                &holding_here
            }
        };
        debug_assert!(costs == self.own_costs_of(ctx, hh));
        debug_assert!(holding.keep == self.holding_of(ctx, hh, stores).keep);
        debug_assert!(holding.want == self.holding_of(ctx, hh, stores).want);
        // Short of food: it holds less than it keeps to see it to its next harvest and its margin.
        // (Read until 2026-12-05 against what it keeps back of what it holds, never more than it
        // holds, so no household was ever short and a wage in food was weighed as goods.)
        let food = stock_kcal(stores, goods);
        let short = holding.food_keep > food;
        // What `units` of good `p` paid bring the household: food it is short of, or goods at
        // what they are worth to it, with those hours to rank the work by.
        let worth_of = |p: usize, units: f64| {
            let d = goods.get(p)?;
            let want = holding.want.get(p).copied().unwrap_or(0.0);
            let hours = units * costs.get(p).copied().flatten().unwrap_or(0.0) * want;
            let worth = if d.purpose == GoodUse::Food && d.kcal_per_kg > 0.0 && short {
                TradeWorth::Food {
                    kcal: units * d.kcal_per_kg,
                }
            } else {
                TradeWorth::Goods { hours }
            };
            Some((hours, worth))
        };
        // Where the workshops hiring work, found in one pass over the buildings once the first
        // is asked for, not in one a workshop (an exact cut, ADR-0028 §1).
        let sites = std::cell::OnceCell::new();
        let mut best: Option<(f64, JobOption)> = None;
        for (f, w) in hiring {
            let Some(owner) = self.household(f.owner) else {
                continue;
            };
            // The work is done with the workshop's stations and its owners' tools.
            let Some(recipe) = catalog
                .activities
                .get(usize::from(w.activity))
                .and_then(|a| a.recipe)
                .and_then(|r| catalog.recipes.get(r))
            else {
                continue;
            };
            if recipe.tools.iter().any(|&t| {
                let held = |g: usize| owner.stores.get(g).copied().unwrap_or(0.0);
                make::tools_for(&catalog.goods, t, &held) < crate::decide::MIN_TOOL
                    && self.station_for(&catalog.goods, f.id, t) < crate::decide::MIN_TOOL
                    && !self.place_filled(ctx, f.id, recipe, t)
            }) {
                continue;
            }
            // At its workshop once it has one, else at its owners' home.
            let site = sites
                .get_or_init(|| self.firm_sites(ctx.land, ctx.catalog))
                .get(&f.id)
                .copied();
            debug_assert_eq!(site, self.firm_site(ctx.land, ctx.catalog, f.id));
            let at = site.unwrap_or(owner.home);
            let Some(walk) = reach
                .seconds_to(cell_of(ctx.map, at))
                .map(|s| f64::from(s) / 60.0)
            else {
                continue;
            };
            // With a bell the session is the shift; else as long as a session at home.
            let bell = (w.shift_min > 0).then_some((w.bell_min, w.shift_min));
            let session = bell.map_or(session_min, |(_, len)| f64::from(len));
            let minutes = (w.open_hours() * 60.0).min(session);
            let units = f64::from(w.per_hour) * minutes / 60.0;
            let Some((hours, worth)) = worth_of(usize::from(w.pay), units) else {
                continue;
            };
            let better = best
                .as_ref()
                .is_none_or(|(h, b)| hours > *h + 1e-9 || (hours >= *h - 1e-9 && f.id < b.firm));
            if better {
                best = Some((
                    hours,
                    JobOption {
                        firm: f.id,
                        field: None,
                        walk_min: walk,
                        at,
                        minutes,
                        worth,
                        bell,
                        pay: crate::person::Agreed {
                            good: w.pay,
                            per_hour: f64::from(w.per_hour),
                        },
                        kind: crate::ledger::WageKind::Workshop,
                    },
                ));
            }
        }
        // Field work offered where no walk reaches: wanted across the water, if a river cuts the
        // way, worth what its pay brings the household less the walk there and back in a
        // straight line at an easy pace off the trails (the ferry brief, stage 1).
        let pace = ctx.params.nav.tobler_ms(0.0) * ctx.params.nav.offtrail_factor;
        let hire_walk_min = catalog
            .activities
            .iter()
            .filter(|a| a.behavior == Behavior::Hire)
            .map(|a| f64::from(a.max_walk_minutes))
            .fold(0.0, f64::max);
        for (_, o) in &unreached {
            let minutes = (o.hours * 60.0).min(session_min);
            let Some((hours, _)) = worth_of(o.good, o.kg_per_hour * minutes / 60.0) else {
                continue;
            };
            let walk_h =
                f64::from((o.at.0 - hh.home.0).hypot(o.at.1 - hh.home.1)) / pace.max(1e-9) / 3600.0;
            self.want_across(
                ctx,
                hh.id,
                field_key,
                o.at,
                crate::wants::WantKind::Hire,
                (hours - 2.0 * walk_h).max(0.0),
                hire_walk_min,
            );
        }
        // Field work for hire, for as long as a session or the hours wanted, paid in grain: the
        // walk to its place was found within reach when it was weighed.
        for (employer, o, walk) in reaping {
            let minutes = (o.hours * 60.0).min(session_min);
            let Some((hours, worth)) = worth_of(o.good, o.kg_per_hour * minutes / 60.0) else {
                continue;
            };
            let better = best.as_ref().is_none_or(|(h, b)| {
                hours > *h + 1e-9 || (hours >= *h - 1e-9 && employer < b.firm)
            });
            if better {
                best = Some((
                    hours,
                    JobOption {
                        firm: employer,
                        field: Some(o.field),
                        walk_min: walk,
                        at: o.at,
                        minutes,
                        worth,
                        bell: None,
                        pay: crate::person::Agreed {
                            good: o.good as u16,
                            per_hour: o.kg_per_hour,
                        },
                        kind: crate::ledger::WageKind::of_task(o.task)
                            .unwrap_or(crate::ledger::WageKind::Reap),
                    },
                ));
            }
        }
        best.map(|(_, j)| j)
    }

    /// The paid work someone of household `household` could go and do now, as their decision
    /// finds it ([`Self::best_job`]): the workshop or household hiring, the field for reaping,
    /// and the walk, minutes: for tests.
    #[doc(hidden)]
    pub fn best_job_for_tests(
        &mut self,
        ctx: &Ctx,
        household: PermanentId,
    ) -> Option<(PermanentId, Option<PermanentId>, f64)> {
        self.job_for_tests(ctx, household)
            .map(|j| (j.firm, j.field, j.walk_min))
    }

    /// What the pay of the work [`Self::best_job_for_tests`] finds brings household `household`:
    /// for tests.
    #[doc(hidden)]
    pub fn job_worth_for_tests(&mut self, ctx: &Ctx, household: PermanentId) -> Option<TradeWorth> {
        self.job_for_tests(ctx, household).map(|j| j.worth)
    }

    fn job_for_tests(&mut self, ctx: &Ctx, household: PermanentId) -> Option<JobOption> {
        let hh = self.household(household)?.clone();
        let (key, _) = self.walking_field_of(ctx, (hh.id, hh.settlement, hh.home));
        self.refresh_kin();
        let stores = stores_now(&hh, ctx.now, ctx.params, &ctx.catalog.goods);
        let session_min = ctx
            .catalog
            .activities
            .iter()
            .filter(|a| a.behavior == Behavior::Hire)
            .map(|a| f64::from(a.max_minutes))
            .fold(0.0, f64::max);
        self.best_job(ctx, &hh, &stores, key, session_min, None)
    }

    /// How far in a straight line from home the paid work a household weighs looks for another
    /// settlement's fields, metres, for a walk of `walk_min` minutes ([`Self::best_job`]): at the
    /// fastest pace walking allows (Tobler's top speed, on its best slope, a gentle descent), so
    /// that no field a walk could reach in that time is left out; the walk itself decides.
    pub(super) fn hire_scan_m(ctx: &Ctx, walk_min: f64) -> f64 {
        walk_min * 60.0 * ctx.params.nav.top_speed_ms()
    }

    /// The straight line [`Self::best_job`] looks for another settlement's fields within, metres,
    /// for the hired work's walk: for tests.
    #[doc(hidden)]
    pub fn hire_scan_m_for_tests(&self, ctx: &Ctx) -> f64 {
        let walk_min = ctx
            .catalog
            .activities
            .iter()
            .filter(|a| a.behavior == Behavior::Hire)
            .map(|a| f64::from(a.max_walk_minutes))
            .fold(0.0, f64::max);
        Self::hire_scan_m(ctx, walk_min)
    }

    /// The walk, minutes, from household `household`'s home field to the place at `at`, as
    /// [`Self::best_job`] reckons a job's walk: for tests.
    #[doc(hidden)]
    pub fn hire_walk_for_tests(
        &mut self,
        ctx: &Ctx,
        household: PermanentId,
        at: (f32, f32),
    ) -> Option<f64> {
        let hh = self.household(household)?.clone();
        let (key, _) = self.walking_field_of(ctx, (hh.id, hh.settlement, hh.home));
        self.homes
            .get(&key)?
            .reach
            .seconds_to(cell_of(ctx.map, at))
            .map(|s| f64::from(s) / 60.0)
    }

    /// Someone takes `minutes` of the work workshop `id` is hiring for.
    pub(super) fn take_work(&mut self, id: PermanentId, minutes: f64) {
        if let Some(w) = self.firm_mut(id).and_then(|f| f.wage.as_mut()) {
            w.taken += (minutes / 60.0) as f32;
        }
    }

    /// Person `h` has worked `minutes` for workshop `id`: the work is done as its owners' would
    /// be (see [`Population::firm_make`]), and it pays the person's household its wage for the
    /// time through the ledger (the `wage` channel): the pay `agreed` when the session was taken
    /// up, in its good, whatever a review has set since (ADR-0006 §5 as amended, 2026-12-16;
    /// research 08-10 §5.6), else its wage as it stands. What it lacks of the pay its owners put
    /// in, for they answer for what it owes; if they cannot, it pays what it can, and fails.
    pub(super) fn hired_work(
        &mut self,
        ctx: &mut Ctx,
        h: Handle<Person>,
        id: PermanentId,
        minutes: u32,
        agreed: Option<Agreed>,
    ) {
        let Some(w) = self.firm(id).filter(|f| f.is_open()).and_then(|f| f.wage) else {
            return;
        };
        let Some(def) = ctx.catalog.activities.get(usize::from(w.activity)).cloned() else {
            return;
        };
        let Some((who, worker)) = self.people.get(h).map(|p| (p.id, p.household)) else {
            return;
        };
        self.firm_make(ctx, h, &def, minutes, id);
        let (now, params, goods) = (ctx.now, ctx.params, &ctx.catalog.goods);
        let Some(owner) = self.firm(id).filter(|f| f.is_open()).map(|f| f.owner) else {
            return;
        };
        let (pay, per_hour) = match agreed {
            Some(a) => (usize::from(a.good), a.per_hour),
            None => (usize::from(w.pay), f64::from(w.per_hour)),
        };
        let owed = per_hour * f64::from(minutes) / 60.0;
        self.settle_firm(ctx, id);
        let held = |pop: &Population| {
            pop.firm(id)
                .and_then(|f| f.stores.get(pay))
                .copied()
                .unwrap_or(0.0)
                .max(0.0)
        };
        let keep = params.firm.book_entries;
        let short = owed - held(self);
        if short > 1e-9 {
            let can = self
                .household(owner)
                .map(|x| stores_now(x, now, params, goods))
                .and_then(|s| s.get(pay).copied())
                .unwrap_or(0.0)
                .max(0.0)
                .min(short);
            let leg = [Leg {
                from: owner,
                to: id,
                good: pay,
                amount: can,
            }];
            if can > 1e-9
                && self.transfer(now, params, goods, &leg, Channel::Owner)
                && let Some(f) = self.firm_mut(id)
            {
                f.books.record(
                    Entry {
                        at: now,
                        kind: BookKind::PutIn,
                        good: pay as u16,
                        amount: can as f32,
                        other: Some(owner),
                    },
                    0.0,
                    keep,
                );
            }
        }
        let paid = owed.min(held(self));
        let leg = [Leg {
            from: id,
            to: worker,
            good: pay,
            amount: paid,
        }];
        let mut paid_out = 0.0;
        if paid > 1e-9 && self.transfer(now, params, goods, &leg, Channel::Wage) {
            paid_out = paid;
            // The worker saw the wages paid; the owners saw the work done (ADR-0014 §2).
            if owner != worker {
                let (wages, work) = (crate::ties::Act::WagesPaid, crate::ties::Act::WorkSeen);
                self.note_between(ctx, Some(who), worker, owner, wages, work, 0.0);
            }
            let worth = self.worth_to(ctx, owner).get(pay).copied().unwrap_or(0.0) * paid;
            if let Some(f) = self.firm_mut(id) {
                f.books.record(
                    Entry {
                        at: now,
                        kind: BookKind::Wages,
                        good: pay as u16,
                        amount: paid as f32,
                        other: Some(worker),
                    },
                    worth,
                    keep,
                );
            }
        }
        // What it could not pay it owes the worker's household as a claim, due when the days
        // of wage grace run out; it fails only if it is still unpaid then (M7d slice CB).
        if paid + 1e-6 < owed {
            self.owe_wages(ctx, id, worker, pay, owed - paid);
        }
        if let Some(a) = agreed {
            let hours = f64::from(minutes) / 60.0;
            let read = f64::from(w.per_hour);
            let drifted = w.pay != a.good || (read - a.per_hour).abs() > 1e-9 * a.per_hour.max(1.0);
            self.note_agreed(
                WageKind::Workshop,
                (hours, paid_out, read * hours),
                drifted,
                (owed - paid_out).max(0.0),
            );
        }
    }

    /// A session of work for hire taken up on an agreement was paid (the fixed-wage candidate):
    /// counted by `kind` for the report, `done` the hours paid for, the pay, and what the rate
    /// read at the work would have paid for them; whether that rate or good `drifted` from the
    /// agreed; and the pay the employer fell `short` of (research 08-10 §2.4). It changes nothing.
    pub(super) fn note_agreed(
        &mut self,
        kind: WageKind,
        (hours, paid, read): (f64, f64, f64),
        drifted: bool,
        short: f64,
    ) {
        if let Some(m) = self.margins.agreed.get_mut(kind as usize) {
            m.paid_sessions += 1;
            m.paid_h += hours;
            m.paid += paid;
            m.read_at_work += read;
            m.drifted += u32::from(drifted);
            m.short += short;
        }
    }

    /// Person `person` ends a work step of `minutes` of the work for hire they are at, as their
    /// activity's step would end: at its workshop or on its field, paid as agreed if their
    /// session was taken up on an agreement: for tests.
    #[doc(hidden)]
    pub fn hired_session_for_tests(&mut self, ctx: &mut Ctx, person: PermanentId, minutes: u32) {
        let Some(&h) = self.index.get(&person) else {
            return;
        };
        let Some((target, agreed)) = self.people.get(h).map(|p| (p.act.target, p.act.agreed))
        else {
            return;
        };
        match target {
            Target::Firm(id) => self.hired_work(ctx, h, id, minutes, agreed),
            Target::Field(field) => self.hired_reaping(ctx, h, field, minutes, agreed),
            _ => {}
        }
    }

    /// Closes workshop `id` for `why`: what it holds goes to its owners, or, with nobody left to
    /// keep it, is left behind. Its record stays for good and holds no goods, so the lists of what
    /// it held go too, its flows to those of all that is gone (L14): every sum of the books still
    /// finds them.
    pub(super) fn close_firm(&mut self, ctx: &Ctx, id: PermanentId, why: Exit) {
        let (now, params, goods) = (ctx.now, ctx.params, &ctx.catalog.goods);
        let Some(f) = self.firm(id).filter(|f| f.is_open()) else {
            return;
        };
        let (owner, founder, settlement, line) = (f.owner, f.founder, f.settlement, f.lines[0]);
        self.settle_firm(ctx, id);
        let keep = params.firm.book_entries;
        if self.household(owner).is_some() {
            let legs: Vec<Leg> = self
                .firm(id)
                .map(|f| {
                    f.stores
                        .iter()
                        .enumerate()
                        .filter(|&(_, &kg)| kg > 1e-12)
                        .map(|(g, &kg)| Leg {
                            from: id,
                            to: owner,
                            good: g,
                            amount: kg,
                        })
                        .collect()
                })
                .unwrap_or_default();
            if !legs.is_empty()
                && self.transfer(now, params, goods, &legs, Channel::Owner)
                && let Some(f) = self.firm_mut(id)
            {
                for l in &legs {
                    f.books.record(
                        Entry {
                            at: now,
                            kind: BookKind::Drawn,
                            good: l.good as u16,
                            amount: l.amount as f32,
                            other: Some(owner),
                        },
                        0.0,
                        keep,
                    );
                }
            }
        }
        let place = self.household(owner).map(|x| x.home);
        if let Some(f) = self.firm_mut(id) {
            // What nobody is left to keep is left behind.
            for (g, &kg) in f.stores.iter().enumerate() {
                if kg > 0.0 {
                    f.flows.add(Flow::Departed, g, kg);
                    f.books.record(
                        Entry {
                            at: now,
                            kind: BookKind::Lost,
                            good: g as u16,
                            amount: kg as f32,
                            other: None,
                        },
                        0.0,
                        keep,
                    );
                }
            }
            f.stores = Vec::new();
            f.offers = Vec::new();
            f.closed = Some((now, why));
            let flows = std::mem::take(&mut f.flows);
            self.flows_gone.absorb(&flows);
        }
        self.index_closed(id);
        let what = goods
            .get(usize::from(line))
            .map_or_else(String::new, |d| d.name.to_lowercase());
        self.chronicle_push_firm(
            now,
            ChronicleKind::WorkshopClosed,
            vec![founder],
            settlement,
            place,
            f64::from(why as u8),
            what,
            id,
        );
    }

    /// The workshops of household `from` pass to `to`, the household its people joined, or,
    /// with no one to take them, close.
    pub(super) fn pass_firms(&mut self, ctx: &Ctx, from: PermanentId, to: Option<PermanentId>) {
        let ids: Vec<PermanentId> = self
            .open_firms()
            .filter(|f| f.owner == from)
            .map(|f| f.id)
            .collect();
        for id in ids {
            match to {
                Some(to) => {
                    let now = ctx.now;
                    if let Some(f) = self.firm_mut(id) {
                        f.owner = to;
                        f.owner_since = now;
                    }
                }
                None => self.close_firm(ctx, id, Exit::OwnerGone),
            }
        }
    }

    /// What household `hh` holds of `good` in its open workshops.
    pub(crate) fn workshop_stock(&self, hh: &Household, good: usize) -> f64 {
        self.open_firms()
            .filter(|f| f.owner == hh.id)
            .map(|f| f.stores.get(good).copied().unwrap_or(0.0).max(0.0))
            .sum()
    }

    /// Firm `id` sold something at `now`.
    pub(super) fn note_sale(&mut self, id: PermanentId, now: SimTime) {
        if let Some(f) = self.firm_mut(id) {
            f.last_sale = Some(now);
        }
    }
}

/// Whether good `g` is a fixed tool: one that stays where it is made (an oven, a kiln), which a
/// workshop may hold as a station.
fn is_fixed(goods: &[crate::params::GoodDef], g: usize) -> bool {
    goods
        .get(g)
        .and_then(|d| d.tool.as_ref())
        .is_some_and(|t| t.fixed)
}

/// The bell of a works whose machines want a crew and its shift, minutes, by today's daylight: from
/// sunrise for the content's hours, and no later than sunset (M10a slice DT; ADR-0033 §8).
fn crew_shift(ctx: &Ctx) -> (u16, u16) {
    let sun = crate::needs::daylight(
        ctx.params.latitude_deg,
        civ_land::day_of_year(ctx.now.day_index()),
    );
    let bell = sun.0.clamp(0, 1439);
    let shift = ((ctx.params.firm.shift_h * 60.0).round() as i64)
        .min(sun.1 - bell)
        .max(0);
    (bell as u16, shift as u16)
}

/// Whether `held` of fixed tool `g` wears by a works' work: while it is in use, and a machine that
/// wants a crew for as long as there is any of it, for the shift that wore it below whole works on
/// at it (it is out of use to whoever would next set to work there).
fn wears(goods: &[crate::params::GoodDef], g: usize, held: f64) -> bool {
    let crewed = goods[g].tool.as_ref().is_some_and(|t| t.crew > 1);
    make::in_use(goods, g, held) > 1e-9 || (crewed && held > 1e-9)
}

/// Whether tool `t` is a machine wanting a crew that `stores` hold any of.
fn machine_worked(goods: &[crate::params::GoodDef], t: usize, stores: &[f64]) -> bool {
    goods[t].tool.as_ref().is_some_and(|d| d.crew > 1)
        && make::serving(goods, t)
            .any(|g| is_fixed(goods, g) && stores.get(g).is_some_and(|&kg| wears(goods, g, kg)))
}
