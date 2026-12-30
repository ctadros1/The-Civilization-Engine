//! Buildings raised because of the ones already there (slice B21): a firm that has outgrown the
//! building it works in plans a roomier one beside its owners' home, and moves into it when its
//! roof is on. The old one is left spare in the same step, for the household's next firm
//! ([`Population::hand_on_workshops`]). A household whose spare floor would let weighs a block of
//! rooms with the home it would build ([`Population::rooms_instead`]), and one with more drives than
//! a workshop has room for raises a house for them ([`Population::power_house_plan`]). Nothing here
//! is kept: each plan is weighed from the buildings, the firms and their machines as they stand.

use super::*;
use crate::firm::Firm;
use civ_land::PlotUse;

/// The building firm `firm` works in on `land`: the first roofed work building it has, as
/// [`Population::firm_site`] finds it.
fn workplace<'a>(land: &'a Land, catalog: &Catalog, firm: PermanentId) -> Option<&'a Building> {
    land.buildings.iter().find(|b| {
        b.firm == Some(firm) && b.roofed() && catalog.use_of(&b.spec.program) == Some(PlotUse::Work)
    })
}

/// How many can work at once in a building of `spec`; 0 for a program the content no longer has.
fn places_of(catalog: &Catalog, spec: &BuildingSpec) -> u32 {
    catalog
        .building_index(&spec.program)
        .and_then(|i| catalog.buildings.get(i))
        .and_then(|def| civ_grammar::expand(spec, &def.rules).ok())
        .map_or(0, |e| e.work_places)
}

/// The building at `roofed` in `land`'s list has just had its roof put on: a firm it was built for
/// works there from now on, so any other building of that firm is left with none.
pub(super) fn leave_old_works(land: &mut Land, catalog: &Catalog, roofed: usize) {
    let Some(new) = land.buildings.get(roofed) else {
        return;
    };
    if catalog.use_of(&new.spec.program) != Some(PlotUse::Work) {
        return;
    }
    let (id, Some(firm)) = (new.id, new.firm) else {
        return;
    };
    for b in &mut land.buildings {
        if b.id != id && b.firm == Some(firm) {
            b.firm = None;
        }
    }
}

impl Population {
    /// How many can work at once in building `b`.
    fn places_in(&self, catalog: &Catalog, b: &Building) -> u32 {
        match self.expansions.get(&b.id) {
            Some(e) => e.work_places,
            None => places_of(catalog, &b.spec),
        }
    }

    /// The hands the machines set in workshop `firm` want at them, all worked at once: the crews
    /// of those one person cannot work, a half-worn one or better counting whole.
    fn machine_hands(&self, catalog: &Catalog, firm: PermanentId) -> u32 {
        self.machines_of(&catalog.goods, firm)
            .into_iter()
            .filter(|&(_, crew, _)| crew > 1)
            .map(|(_, crew, held)| u32::from(crew) * held.round() as u32)
            .sum()
    }

    /// The house household `hh` would raise beside its home on day `day` for its drives, its own and
    /// its firms' together ([`build::power_house`]): `None` while one stands or is going up.
    pub(super) fn power_house_plan(
        &self,
        ctx: &Ctx,
        hh: &Household,
        labour_per_day: f64,
        day: i64,
    ) -> Option<(usize, build::Shape)> {
        let catalog = ctx.catalog;
        let mut programs = self.programs_for(ctx, &hh.members, PlotUse::Work);
        programs.retain(|&p| catalog.buildings[p].when.houses_drives());
        let first = catalog.buildings.get(*programs.first()?)?;
        // The firms' drives count with its own, as they turn each other's machines.
        let (mut kw, mut drives) = drive::standing(&catalog.goods, &hh.stores);
        for f in &self.firms {
            if f.owner == hh.id && f.is_open() {
                let (more, count) = drive::standing(&catalog.goods, &f.stores);
                kw += more;
                drives += count;
            }
        }
        // Most households have too few drives for any such house, and stop here.
        if programs
            .iter()
            .all(|&p| kw <= catalog.buildings[p].when.drive_kw)
            || ctx.land.buildings.iter().any(|b| {
                b.household == hh.id && b.standing() && catalog.houses_drives(&b.spec.program)
            })
        {
            return None;
        }
        let (budget_h, time_h) = self.home_means(ctx, hh, first, labour_per_day, day);
        build::power_house(
            &catalog.buildings,
            &programs,
            (kw, drives),
            ctx.params.household.carry_kg,
            budget_h,
            time_h,
        )
    }

    /// The blocks of rooms household `hh` might build in place of `chosen`, the home it would build
    /// otherwise, to live in one part of and let the rest (slice B21;
    /// [`build::rooms_alternatives`]): none unless spare floor would let there now, by the lets
    /// begun and the roofless in its settlement (ADR-0040 §5). `need` is what
    /// it needs of a home, and the floor of the one it has. Where a rule on height its builders
    /// keep allows fewer storeys than a block has, none is found ground for.
    pub(super) fn rooms_instead(
        &self,
        ctx: &Ctx,
        hh: &Household,
        chosen: (usize, build::Shape),
        (need, current): (&build::HomeNeed, Option<f64>),
        affordable: &dyn Fn(f64) -> bool,
    ) -> Vec<(usize, build::Shape)> {
        let buildings = &ctx.catalog.buildings;
        let mut rooms = self.programs_for(ctx, &hh.members, PlotUse::Dwelling);
        rooms.retain(|&p| buildings[p].when.to_let);
        if rooms.is_empty() || self.rent_credit_h_year(ctx, hh, 1.0) <= 0.0 {
            return Vec::new();
        }
        build::rooms_alternatives(
            buildings,
            &rooms,
            need,
            chosen,
            current.unwrap_or(0.0),
            ctx.params.household.carry_kg,
            affordable,
        )
    }

    /// Whether firm `f` has outgrown the building it works in on day `day`: the places that has,
    /// and how many it needs, for the most it has lately had at work at once or for its machines'
    /// crews, whichever is more. `None` while it works at its owners' home, while it has room
    /// enough, and while another building of its is going up.
    fn outgrown(&self, land: &Land, catalog: &Catalog, f: &Firm, day: i64) -> Option<(u32, u32)> {
        let going_up = |b: &Building| b.firm == Some(f.id) && b.standing() && !b.roofed();
        if land.buildings.iter().any(going_up) {
            return None;
        }
        let now = self.places_in(catalog, workplace(land, catalog, f.id)?);
        let need = u32::from(f.at_once(day)).max(self.machine_hands(catalog, f.id));
        (need > now).then_some((now, need))
    }

    /// The buildings household `hh` would raise beside its home on day `day` for those of its
    /// firms that have outgrown the ones they work in ([`build::roomier_workshop`]), each with the
    /// firm it is for, the one in need of most places first. A firm waits while a spare workshop
    /// of the household's has room for it.
    pub(super) fn outgrown_plans(
        &self,
        ctx: &Ctx,
        hh: &Household,
        labour_per_day: f64,
        day: i64,
    ) -> Vec<((usize, build::Shape), PermanentId)> {
        let (land, catalog) = (&*ctx.land, ctx.catalog);
        let programs = self.programs_for(ctx, &hh.members, PlotUse::Work);
        let Some(first) = programs.first().and_then(|&p| catalog.buildings.get(p)) else {
            return Vec::new();
        };
        // One pass over the buildings: its firms with one of their own, and its spare places.
        let mut housed: Vec<PermanentId> = Vec::new();
        let mut spare = 0;
        for b in &land.buildings {
            if b.household != hh.id || !b.standing() {
                continue;
            }
            if self.free_workshop(catalog, b) {
                spare = spare.max(self.places_in(catalog, b));
            } else {
                housed.extend(b.firm);
            }
        }
        housed.sort_unstable();
        housed.dedup();
        let mut cramped: Vec<(u32, u32, PermanentId)> = housed
            .into_iter()
            .filter_map(|id| {
                let f = self.firm(id).filter(|f| f.is_open() && f.owner == hh.id)?;
                let (now, need) = self.outgrown(land, catalog, f, day)?;
                (spare < need).then_some((need, now, id))
            })
            .collect();
        if cramped.is_empty() {
            return Vec::new();
        }
        cramped.sort_by_key(|&(need, _, id)| (std::cmp::Reverse(need), id));
        let (budget_h, time_h) = self.home_means(ctx, hh, first, labour_per_day, day);
        cramped
            .into_iter()
            .filter_map(|(need, now, id)| {
                build::roomier_workshop(
                    &catalog.buildings,
                    &programs,
                    (now, need),
                    ctx.params.household.carry_kg,
                    budget_h,
                    time_h,
                )
                .map(|shop| (shop, id))
            })
            .collect()
    }

    /// Whether a building of `spec` may be begun for firm `firm`, as its household planned it: the
    /// firm has none standing, or all it has are roofed and this one has more places than the one
    /// it works in.
    pub(super) fn wants_works(
        &self,
        land: &Land,
        catalog: &Catalog,
        firm: PermanentId,
        spec: &BuildingSpec,
    ) -> bool {
        let standing = |b: &&Building| b.firm == Some(firm) && b.standing();
        let (mut any, mut going_up) = (false, false);
        for b in land.buildings.iter().filter(standing) {
            any = true;
            going_up |= !b.roofed();
        }
        !any || (!going_up
            && workplace(land, catalog, firm)
                .is_some_and(|b| places_of(catalog, spec) > self.places_in(catalog, b)))
    }

    /// What household `household`, with a home of `home` square metres if any, would lay out now,
    /// giving `labour_per_day` hours: for tests.
    #[doc(hidden)]
    pub fn would_build_for_tests(
        &self,
        ctx: &Ctx,
        household: PermanentId,
        labour_per_day: f64,
        home: Option<f64>,
    ) -> Option<BuildingSpec> {
        let hh = self.household(household)?;
        self.new_building(ctx, hh, None, hh.id, labour_per_day, home)
            .ok()
            .map(|site| site.spec)
    }

    /// Household `household` begins what it would lay out now
    /// ([`Self::would_build_for_tests`]): for tests.
    #[doc(hidden)]
    pub fn begin_for_tests(
        &mut self,
        ctx: &mut Ctx,
        household: PermanentId,
        labour_per_day: f64,
        home: Option<f64>,
    ) -> Option<PermanentId> {
        let hh = self.household(household)?.clone();
        let site = self
            .new_building(ctx, &hh, None, hh.id, labour_per_day, home)
            .ok()?;
        self.home_sites
            .insert(household, (ctx.now.day_index(), Some(site)));
        self.begin_home(ctx, household)
    }

    /// `who` works `hours` on `building`, their household's, now, a stage of it at most: for tests.
    #[doc(hidden)]
    pub fn build_work_for_tests(
        &mut self,
        ctx: &mut Ctx,
        who: PermanentId,
        building: PermanentId,
        hours: f64,
    ) {
        let Some(&h) = self.index.get(&who) else {
            return;
        };
        let Some(household) = self.people.get(h).map(|p| p.household) else {
            return;
        };
        self.build_work(ctx, (h, who), household, building, hours);
    }
}
