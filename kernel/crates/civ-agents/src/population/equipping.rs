//! What a labelled scenario's founders find on the first day (slice B10; the owner's yes of
//! 2026-12-23): homes standing, a mill ([`Population::give_mill`]) and food of another kind in
//! store. Each home is the one its household would lay out, on the ground it would take, and each
//! is refused where ordinary siting or the ordinary weighing of its frame refuses it. Everything
//! given is counted as brought ([`Flow::Brought`]), what homes are made of too, so the world's
//! accounts balance from the first minute. Nothing here is called once people have begun.
//!
//! What standing homes leave out, and says so here: nobody dug their daub, so there is no pit
//! beside them, and nobody learnt by building them.

use super::*;

/// Why a household was given no home.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoHome {
    /// It would lay out none: nobody in it knows how, or it is not there.
    Nothing,
    /// The ground near its settlement has no clear place for the one it would lay out.
    NoGround,
    /// It would lay out one of another program, by name.
    Another(String),
    /// Its frame would not carry its roof and what is kept in it.
    WouldFall,
}

impl std::fmt::Display for NoHome {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NoHome::Nothing => f.write_str("they would lay out none"),
            NoHome::NoGround => f.write_str("no clear ground near the hearth would take it"),
            NoHome::Another(name) => write!(f, "they would lay out a {name} instead"),
            NoHome::WouldFall => f.write_str("it would not carry its roof and its stores"),
        }
    }
}

impl Population {
    /// Puts `amount` of good `good` in household `household`'s store as brought into the world.
    pub(super) fn bring(&mut self, household: PermanentId, good: usize, amount: f64) {
        let Some(x) = self.household_mut(household) else {
            return;
        };
        if x.stores.len() <= good {
            x.stores.resize(good + 1, 0.0);
        }
        x.stores[good] += amount;
        x.flows.add(Flow::Brought, good, amount);
    }

    /// Household `household`, newly founded, brought `ready_days` of ready food in place of what it
    /// did (`None`: as much as any founders), and of each of `stores`, by good, so many days of its
    /// people's food. Nobody has eaten yet, so what is left out was never brought.
    pub fn bring_instead(
        &mut self,
        ctx: &Ctx,
        household: PermanentId,
        ready_days: Option<f64>,
        stores: &[(usize, f64)],
    ) {
        let Some(x) = self.household(household) else {
            return;
        };
        let kcal_day = x.members.len() as f64 * ctx.params.household.daily_kcal_per_person;
        let kg = |g: usize, days: f64| {
            let kcal = ctx.catalog.goods.get(g).map_or(0.0, |d| d.kcal_per_kg);
            if kcal > 0.0 {
                kcal_day * days / kcal
            } else {
                0.0
            }
        };
        if let Some(days) = ready_days {
            let ready = ctx.params.band.provisions_good;
            let had = x.stores.get(ready).copied().unwrap_or(0.0);
            self.bring(household, ready, kg(ready, days) - had);
        }
        for &(g, days) in stores {
            self.bring(household, g, kg(g, days));
        }
    }

    /// Stands the home household `household`, newly founded, would lay out and moves its people
    /// in, if it is of one of `programs`: its plot levelled, every stage done as by builders of
    /// middling skill, and what it is made of brought and built in. Returns the building.
    pub fn stand_home(
        &mut self,
        ctx: &mut Ctx,
        household: PermanentId,
        programs: &[usize],
    ) -> Result<PermanentId, NoHome> {
        let hh = self.household(household).cloned().ok_or(NoHome::Nothing)?;
        // Where its people walk is what its ground is chosen by.
        let (key, hearth) = self.walking_field_of(ctx, (household, hh.settlement, hh.home));
        let labour = self.labour_per_day(&hh.members, ctx.now, ctx.params);
        let site = match self.new_building(ctx, &hh, hearth, key, labour, None) {
            Ok(site) => site,
            Err(Unbuilt::Nothing) => return Err(NoHome::Nothing),
            Err(Unbuilt::NoGround) => return Err(NoHome::NoGround),
        };
        let catalog = ctx.catalog;
        let program = catalog.building_index(&site.spec.program);
        let program = program.ok_or(NoHome::Nothing)?;
        let def = &catalog.buildings[program];
        if !programs.contains(&program) {
            return Err(NoHome::Another(def.name.to_lowercase()));
        }
        let stages = site.stages.clone();
        self.home_sites
            .insert(household, (ctx.now.day_index(), Some(site)));
        let id = self.begin_home(ctx, household).ok_or(NoHome::NoGround)?;
        // Every stage of it done, as a loaded building's groups are put in place.
        self.stage_needs.remove(&id);
        let bi = ctx.land.building_at(id).ok_or(NoHome::Nothing)?;
        let (seed, spread, now) = (ctx.seed, ctx.params.build.quality_spread, ctx.now);
        let b = ctx.land.buildings[bi].clone();
        let plot = b.plot;
        let expansion = self.expansion_of(&b, def);
        let b = &mut ctx.land.buildings[bi];
        b.stage = Stage::ALL.len() as u8;
        if let Some(e) = &expansion {
            condition::reconcile(b, e, seed, spread, now);
        }
        // What the ordinary weighing of a standing frame would find on its first day.
        if expansion.is_none() || !self.would_stand(ctx, household, bi) {
            ctx.land.buildings.retain(|b| b.id != id);
            ctx.land.plots.retain(|p| p.id != plot);
            ctx.land.earthworks.retain(|w| w.plot != Some(plot));
            self.expansions.remove(&id);
            if let Some(x) = self.household_mut(household) {
                x.home = hh.home;
            }
            self.homes_moved += 1;
            return Err(NoHome::WouldFall);
        }
        // The ground it stands on, cut and filled; a body its cutting comes to is found.
        let land = &mut *ctx.land;
        for work in land.earthworks.iter_mut().filter(|w| w.plot == Some(plot)) {
            civ_land::earth::advance(work, ctx.map, &mut land.ground, 1.0);
        }
        let cut: Vec<civ_land::earth::Earthwork> = (ctx.land.earthworks.iter())
            .filter(|w| w.plot == Some(plot))
            .copied()
            .collect();
        if let Some(&who) = hh.members.first() {
            for work in &cut {
                self.find_by_cutting(ctx, who, household, work);
            }
        }
        // What it is made of came with it.
        let spec = &ctx.land.buildings[bi].spec;
        let at = build::centre_m(spec);
        let of = build::materials_of(spec, def, &catalog.goods).into_owned();
        for (slot, &good) in of.iter().enumerate() {
            let kg = |s: &StageNeeds| s.materials_kg.get(slot).copied().unwrap_or(0.0);
            let kg: f64 = stages.iter().map(kg).sum();
            if let Some(x) = self.household_mut(household) {
                x.flows.add(Flow::Brought, good, kg);
                x.flows.add(Flow::Built, good, kg);
            }
        }
        // Its stores keep under its roof from now, and its people are at home.
        self.buildings_changed(now, ctx.land, catalog, ctx.params, household);
        for m in &hh.members {
            if let Some(&h) = self.index.get(m)
                && let Some(p) = self.people.get_mut(h)
            {
                p.pos = at;
            }
        }
        Ok(id)
    }
}
