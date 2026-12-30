//! Land under the world's property regime (ADR-0007 §2): how a settlement gives its fields to work
//! by need, the share of its families' fields a new couple takes, what becomes of a household's
//! holdings when it is no more, and ground nobody holds any more taken up again. Who holds the
//! ground a household breaks is set where it is marked out. Holding or working a field changes
//! nothing about how it yields (research 08-09: a change of claim is not a change of fertility).

use civ_core::FastSet;

use civ_core::PermanentId;
use civ_land::{Field, FieldStage, Land, Party};

use super::{Ctx, Population};
use crate::farm;
use crate::params::{LandHolder, LandUse, RegimeDef, Succession};

/// Whether a field can change hands at a review: between crops, with nothing waiting to be
/// threshed and no work begun on its next crop, so a crop and the work put into it stay with the
/// household that did it.
pub(super) fn between_crops(f: &Field) -> bool {
    f.stage == FieldStage::Fallow && f.unthreshed_kg() <= 0.0 && f.work_h <= 0.0
}

fn distance_m(a: (f32, f32), b: (f32, f32)) -> f64 {
    f64::from(a.0 - b.0).hypot(f64::from(a.1 - b.1))
}

/// Which of `fields` (`(area, distance)`, in the order to take them) make up `share` of `held`
/// hectares, to the nearest whole field: indexes into `fields`, taken in order until one more
/// would overshoot by more than half itself.
fn pick_share(fields: &[(f64, f64)], held: f64, share: f64) -> Vec<usize> {
    let target = held * share.clamp(0.0, 1.0);
    let mut taken = 0.0;
    let mut out = Vec::new();
    for (i, &(area, _)) in fields.iter().enumerate() {
        if taken + area / 2.0 > target {
            break;
        }
        taken += area;
        out.push(i);
    }
    out
}

/// Divides `areas` among `heirs` heirs, as near equal in area as whole fields allow: the largest
/// first, each to the heir with the least so far (the first such). Returns each field's heir, by
/// index; ties between fields of one size keep their order.
fn divide(areas: &[f64], heirs: usize) -> Vec<usize> {
    let mut order: Vec<usize> = (0..areas.len()).collect();
    order.sort_by(|&a, &b| areas[b].total_cmp(&areas[a]).then(a.cmp(&b)));
    let mut got = vec![0.0f64; heirs.max(1)];
    let mut out = vec![0; areas.len()];
    for i in order {
        let k = (0..got.len())
            .min_by(|&a, &b| got[a].total_cmp(&got[b]).then(a.cmp(&b)))
            .unwrap_or(0);
        got[k] += areas[i];
        out[i] = k;
    }
    out
}

/// Whether a field worked only for the standing crop of a household that moved away is done
/// with: its crop is in, or lost, and the field lies between crops. It is then left as that
/// household's (`left_by`), as it would have been had the household left it bare: who works it
/// next is the regime's, at the settlement's next review (ADR-0007 §2). Returns whether it was.
pub(super) fn crop_brought_in(f: &mut Field) -> bool {
    match f.left_by {
        Some(left) if between_crops(f) => {
            f.household = left;
            f.left_by = None;
            true
        }
        _ => false,
    }
}

impl Population {
    /// A crop left standing by a household that is no more, with no heir to take it with the
    /// field (`succeed`): once it is ripe, what it would give is left on the ground as gleanings
    /// for anyone in reach (research 08-22 §1: what the harvest leaves is the poor's; 05-06 §1.4,
    /// §5.3: a household comes back to reap only with surviving property rights, which one no
    /// more has not), and the field lies between crops for the regime's next review. Those of the
    /// settlement nearest know it stands there, as they know any place's yield. A household that
    /// moved away keeps its crop (`crops_go_with`), and one that inherits a field its crop.
    pub(super) fn crops_left_standing(&mut self, ctx: &mut Ctx) {
        let day = ctx.now.day_index();
        // Who would know each, what they would have seen, and how long they remember it.
        type Seen = (PermanentId, (u16, u32, f64, f64, i64), f64);
        let mut seen: Vec<Seen> = Vec::new();
        for fi in 0..ctx.land.fields.len() {
            let f = &ctx.land.fields[fi];
            if f.stage != FieldStage::Sown || self.household(f.household).is_some() {
                continue;
            }
            let Some(crop) = ctx.catalog.crops.get(usize::from(f.crop)) else {
                continue;
            };
            if day < f.ripe_day(crop) {
                continue;
            }
            let Some(r) = ctx
                .land_params
                .resources
                .iter()
                .position(|res| res.reaped && res.good == crop.good)
            else {
                continue;
            };
            let allow = ctx
                .land
                .allowance(ctx.land_params, f, crop, civ_land::CropAid::NONE);
            let (_, kg, _) = f.harvest_kg(crop, day, allow);
            let at = f.rect.centre_m();
            let p = ctx.land.patches.of_point(at.0, at.1);
            let unit = ctx.land_params.resources[r].unit_kg.max(1e-9);
            if let Some(stock) = ctx.land.stocks.get_mut(r).and_then(|s| s.get_mut(p)) {
                *stock += (kg / unit) as f32;
            }
            let f = &mut ctx.land.fields[fi];
            f.stage = FieldStage::Fallow;
            f.work_h = 0.0;
            f.sown_share = 1.0;
            (f.sheaves_kg, f.home_kg) = (0.0, 0.0);
            f.stage_since = ctx.now;
            self.fields_moved();
            // Who would know: the households of the settlement whose hearth is nearest.
            let Some(s) = ctx
                .land
                .settlements
                .iter()
                .filter(|s| s.abandoned.is_none())
                .min_by(|a, b| distance_m(a.hearth_m, at).total_cmp(&distance_m(b.hearth_m, at)))
                .map(|s| s.id)
            else {
                continue;
            };
            let Some(knower) = self
                .households
                .iter()
                .find(|(_, x)| x.settlement == Some(s) && !x.members.is_empty())
                .map(|(_, x)| x.id)
            else {
                continue;
            };
            let range = ctx.land_params.resources[r].range_patches;
            let centre = super::block_centre(&ctx.land.patches, range, p);
            let units = ctx
                .land
                .yield_around(ctx.land_params, r, centre as usize, 1.0, 1.0);
            let memory = ctx.land_params.resources[r].memory_days();
            seen.push((knower, (r as u16, centre, units, 1.0, day), memory));
        }
        for (knower, s, memory) in seen {
            self.remember_patch(knower, s, None, memory);
        }
    }

    /// Household `from` moves to another settlement as household `to` (ADR-0018 §5): the fields
    /// it works with a crop standing or sheaves waiting go with it for that crop alone (research
    /// 05-06 §1.4, §5.3: migrants return to reap, with surviving property rights; 08-09 §1.1:
    /// the right to take a crop is distinct from holding the ground). A crop and the work put
    /// into it stay with those who did it, as they do at a review (`between_crops`); whether
    /// they walk back to reap it is weighed as any field work is, the walk counted. Who holds
    /// the ground does not change, and once the crop is in the field is left as `from`'s.
    pub(super) fn crops_go_with(&mut self, ctx: &mut Ctx, from: PermanentId, to: PermanentId) {
        let mut moved = false;
        for f in ctx.land.fields.iter_mut().filter(|f| {
            f.household == from
                && (f.stage == FieldStage::Sown
                    || (f.stage == FieldStage::Reaped && f.unthreshed_kg() > 0.0))
        }) {
            f.left_by = f.left_by.or(Some(from));
            f.household = to;
            moved = true;
        }
        if moved {
            self.fields_moved();
        }
    }

    /// What is wrong with who holds and works the land of `land` under `regime` (nothing, in a
    /// sound world; ADR-0007 §2, §3): every holder is a settlement of the world or a household
    /// that was once in it (`next_id` is the next id to be allocated), of the kind the regime
    /// gives ground to (the settlement where it holds what is broken; the household that broke
    /// it, or the settlement where holdings return to it); a lease only where the regime lets
    /// land, from its holder to another household, for a share of the grain, over a term that
    /// began before it ends; and where holders work their land, a field another household works
    /// is let to it, unless one of them is no more.
    pub fn claims_problems(&self, land: &Land, regime: &RegimeDef, next_id: u64) -> Vec<String> {
        let mut out = Vec::new();
        for f in &land.fields {
            match f.holder {
                Party::Settlement(s) => {
                    if !land.settlements.iter().any(|x| x.id == s) {
                        out.push(format!(
                            "field {} is held by settlement {s}, which is not in the world",
                            f.id
                        ));
                    }
                    if regime.holder == LandHolder::Breaker
                        && regime.succession != Succession::Settlement
                    {
                        out.push(format!(
                            "field {} is held by a settlement under {}",
                            f.id, regime.name
                        ));
                    }
                }
                Party::Household(h) => {
                    if h.get() >= next_id {
                        out.push(format!(
                            "field {} is held by household {h}, never allocated",
                            f.id
                        ));
                    }
                    if regime.holder == LandHolder::Settlement {
                        out.push(format!(
                            "field {} is held by household {h} under {}",
                            f.id, regime.name
                        ));
                    }
                }
            }
            // A field worked for a crop come back for is left once the crop is in.
            if let Some(left) = f.left_by {
                if left == f.household {
                    out.push(format!(
                        "field {} was left by the household working it",
                        f.id
                    ));
                } else if between_crops(f) {
                    out.push(format!(
                        "field {} is still worked for household {left}'s crop, which is in",
                        f.id
                    ));
                }
            }
            if let Some(lease) = f.lease {
                if regime.lease.is_none() {
                    out.push(format!(
                        "field {} is let under {}, which lets no land",
                        f.id, regime.name
                    ));
                }
                if f.holder.household().is_none_or(|h| h == f.household) {
                    out.push(format!("field {} is let by no other household", f.id));
                }
                let share = f64::from(lease.holder_share);
                if !(share > 0.0 && share < 1.0) || lease.since > lease.until {
                    out.push(format!("field {} has a malformed lease", f.id));
                }
            } else if regime.land_use == LandUse::Holder
                && let Party::Household(h) = f.holder
                && h != f.household
                && self.household(h).is_some()
                && self.household(f.household).is_some()
            {
                out.push(format!(
                    "field {} is worked by household {} without a lease from its holder {h}",
                    f.id, f.household
                ));
            }
        }
        out
    }

    /// The area household `household` of `members` needs to crop, hectares, as households plan
    /// it themselves ([`farm::need_area_ha`]), at the yield its fields of the grain have given,
    /// and the ground it has under crops grown beside it, which stand in for some of the grain
    /// (slice B20c); 0 without a crop.
    pub(super) fn need_ha(&self, ctx: &Ctx, household: PermanentId, members: usize) -> f64 {
        let ci = ctx.params.farm.crop;
        let Some(crop) = ctx.catalog.crops.get(ci) else {
            return 0.0;
        };
        let kcal = ctx
            .catalog
            .goods
            .get(crop.good)
            .map_or(0.0, |g| g.kcal_per_kg);
        let fields = self.fields_of(ctx.land, household);
        let expected = farm::expected_yield_kg_ha(fields, crop, ci, ctx.now.day_index());
        let instead = self.instead_kg(ctx, household);
        farm::need_area_beside_ha(members, ctx.params, crop, kcal, expected, instead)
            + self.second_ground_ha(ctx, household)
    }

    /// Whether a field is vacant under the regime: nobody may work it until it changes hands.
    /// Under allocation by need, a field whose household is no more; under holders, ground whose
    /// holder is no household of the living (it left, died out with no heir, or the ground went
    /// back to the settlement).
    pub(super) fn vacant(&self, regime_use: LandUse, f: &Field) -> bool {
        match regime_use {
            LandUse::Need => self.household(f.household).is_none(),
            LandUse::Holder => match f.holder {
                Party::Household(h) => {
                    self.household(h).is_none() && self.household(f.household).is_none()
                }
                Party::Settlement(_) => self.household(f.household).is_none(),
            },
        }
    }

    /// The land of `settlement` changes hands as the regime says (ADR-0007 §2, §3), at its yearly
    /// review and when a household forms or ends:
    ///
    /// - fields let to households that are no more go back to their holders, and leases whose
    ///   term is over are renewed while the holder can spare the field and the tenant still needs
    ///   it, and otherwise end;
    /// - households short of the area they need take, the furthest short first and nearest their
    ///   home first, and none beyond a field's walk of it (`farm.max_walk_minutes`, read from the
    ///   walking field its decisions plan from; plan §8 37, seventh): under allocation by need,
    ///   fields of the settlement that are vacant or beyond what the household working them needs
    ///   (never leaving it short; research 08-09 §5.2); under holders, ground nobody holds any
    ///   more, which the taker then holds (first occupation, 08-09 §1.2), and failing that, where
    ///   leasing is allowed, a field a household holds beyond its own need, let to the taker for a
    ///   share of its grain (08-09 §1.4). Ground a household already holds beyond the walk stays
    ///   its own, and is worked until near ground replaces it (the owner's decision of
    ///   2026-12-17).
    ///
    /// Only fields between crops change hands. The need is for food, so a field under a crop
    /// nobody eats neither counts toward it nor changes hands to meet it (slice B20a). Returns how
    /// many did.
    pub(super) fn review_land(&mut self, ctx: &mut Ctx, settlement: PermanentId) -> usize {
        let (regime_use, lease_rules, now) = (ctx.regime.land_use, ctx.regime.lease, ctx.now);
        let crops = farm::Crops::of(ctx.catalog, ctx.params);
        let feeds = move |f: &Field| crops.is_none_or(|c| c.feeding(f).is_some());
        let food_ha = move |f: &Field| if feeds(f) { f.rect.area_ha() } else { 0.0 };
        // A tenant that is no more leaves its field to its holder.
        for f in &mut ctx.land.fields {
            if let Party::Household(holder) = f.holder
                && holder != f.household
                && self.household(f.household).is_none()
                && self.household(holder).is_some()
            {
                f.household = holder;
                f.lease = None;
                self.fields_moved();
            }
        }
        // Households of the settlement: their home, need and the area they work.
        let mut households: Vec<(PermanentId, (f32, f32), f64, f64)> = self
            .households
            .iter()
            .map(|(_, x)| x)
            .filter(|x| x.settlement == Some(settlement) && !x.members.is_empty())
            .map(|x| (x.id, x.home, self.need_ha(ctx, x.id, x.members.len()), 0.0))
            .collect();
        if households.is_empty() {
            return 0;
        }
        households.sort_by_key(|x| x.0);
        for f in &ctx.land.fields {
            if let Some(x) = households.iter_mut().find(|x| x.0 == f.household) {
                x.3 += food_ha(f);
            }
        }
        let worked = |hh: &[(PermanentId, (f32, f32), f64, f64)], id: PermanentId| {
            hh.iter().find(|x| x.0 == id).map(|x| (x.2, x.3))
        };
        let mut moved = 0;
        // Leases whose term is over: renewed or ended.
        let term_minutes = |years: u32| i64::from(years) * 365 * 24 * 60;
        for i in 0..ctx.land.fields.len() {
            let f = &ctx.land.fields[i];
            let (Some(lease), Party::Household(holder)) = (f.lease, f.holder) else {
                continue;
            };
            if lease.until > now || !between_crops(f) {
                continue;
            }
            let (Some((h_need, h_worked)), tenant) = (worked(&households, holder), f.household)
            else {
                continue;
            };
            let area = food_ha(f);
            let tenant_short = worked(&households, tenant).is_some_and(|(need, w)| w - area < need);
            let f = &mut ctx.land.fields[i];
            match lease_rules {
                Some(rules) if h_worked >= h_need && tenant_short => {
                    f.lease = Some(civ_land::Lease {
                        until: now.plus_minutes(term_minutes(rules.term_years)),
                        ..lease
                    });
                }
                _ => {
                    f.household = holder;
                    f.lease = None;
                    self.fields_moved();
                    for x in households.iter_mut() {
                        if x.0 == tenant {
                            x.3 -= area;
                        } else if x.0 == holder {
                            x.3 += area;
                        }
                    }
                    moved += 1;
                }
            }
        }
        // Fields that could change hands: the settlement's (allocation by need), or ground
        // nearby nobody holds any more and fields its households hold (holders).
        let mine: FastSet<PermanentId> = households.iter().map(|x| x.0).collect();
        let candidates: Vec<usize> = ctx
            .land
            .fields
            .iter()
            .enumerate()
            .filter(|(_, f)| between_crops(f) && feeds(f))
            .filter(|(_, f)| match regime_use {
                LandUse::Need => f.holder == Party::Settlement(settlement),
                LandUse::Holder => {
                    self.vacant(regime_use, f)
                        || (lease_rules.is_some()
                            && f.lease.is_none()
                            && f.holder == Party::Household(f.household)
                            && mine.contains(&f.household))
                }
            })
            .map(|(i, _)| i)
            .collect();
        let mut done: FastSet<PermanentId> = FastSet::default();
        loop {
            // The household furthest short of its need, by share of it.
            let taker = households
                .iter()
                .filter(|x| !done.contains(&x.0) && x.2 > 0.0 && x.3 < x.2)
                .max_by(|a, b| {
                    ((a.2 - a.3) / a.2)
                        .total_cmp(&((b.2 - b.3) / b.2))
                        .then(b.0.cmp(&a.0))
                })
                .map(|x| (x.0, x.1));
            let Some((taker, home)) = taker else {
                break;
            };
            // No field beyond the farthest walk to a field the content authors, read as the
            // taker's decisions read it: it could not work it without the long walk (plan §8 37,
            // seventh).
            let (key, _) = self.walking_field_of(ctx, (taker, Some(settlement), home));
            let walks = self.homes.get(&key).map(|h| &h.reach);
            let field_walk_s = ctx.params.farm.max_walk_minutes * 60.0;
            let within = |f: &Field| {
                walks
                    .and_then(|r| r.seconds_to(super::cell_of(ctx.map, f.rect.centre_m())))
                    .is_some_and(|s| f64::from(s) <= field_walk_s)
            };
            // Vacant ground before a field someone holds, then the nearest.
            let pick = candidates
                .iter()
                .copied()
                .filter(|&i| {
                    let f = &ctx.land.fields[i];
                    if f.household == taker || f.lease.is_some() || !within(f) {
                        return false;
                    }
                    if self.vacant(regime_use, f) {
                        return true;
                    }
                    // A field beyond what the household working it needs: given out by the
                    // settlement, or let by its holder.
                    mine.contains(&f.household)
                        && worked(&households, f.household)
                            .is_some_and(|(need, w)| w - f.rect.area_ha() >= need)
                })
                .min_by(|&a, &b| {
                    let (fa, fb) = (&ctx.land.fields[a], &ctx.land.fields[b]);
                    let free = |f: &Field| !self.vacant(regime_use, f);
                    free(fa)
                        .cmp(&free(fb))
                        .then(
                            distance_m(fa.rect.centre_m(), home)
                                .total_cmp(&distance_m(fb.rect.centre_m(), home)),
                        )
                        .then(fa.id.cmp(&fb.id))
                });
            let Some(i) = pick else {
                done.insert(taker);
                continue;
            };
            let vacant = self.vacant(regime_use, &ctx.land.fields[i]);
            let f = &mut ctx.land.fields[i];
            let area = f.rect.area_ha();
            if let Some(giver) = households.iter_mut().find(|x| x.0 == f.household) {
                giver.3 -= area;
            }
            f.household = taker;
            self.fields_moved();
            match (regime_use, vacant, lease_rules) {
                // Ground nobody holds is the taker's to hold.
                (LandUse::Holder, true, _) => f.holder = Party::Household(taker),
                // A field its holder can spare is let.
                (LandUse::Holder, false, Some(rules)) => {
                    f.lease = Some(civ_land::Lease {
                        since: now,
                        until: now.plus_minutes(term_minutes(rules.term_years)),
                        holder_share: rules.holder_share as f32,
                    });
                }
                _ => {}
            }
            if let Some(x) = households.iter_mut().find(|x| x.0 == taker) {
                x.3 += area;
            }
            moved += 1;
        }
        moved
    }

    /// A new household `to` takes `share` of the fields household `from` holds and works (a
    /// couple's share of its families' land, as of their stores; ADR-0007 §2), the fields nearest
    /// its home first, to the nearest whole field. Fields with sheaves waiting stay; a crop
    /// growing goes with its field.
    pub(super) fn share_fields(
        &mut self,
        ctx: &mut Ctx,
        from: PermanentId,
        to: PermanentId,
        share: f64,
    ) {
        if share.is_nan() || share <= 0.0 {
            return;
        }
        let Some(home) = self.household(to).map(|x| x.home) else {
            return;
        };
        let mut own: Vec<usize> = ctx
            .land
            .fields
            .iter()
            .enumerate()
            .filter(|(_, f)| f.holder == Party::Household(from) && f.household == from)
            .map(|(i, _)| i)
            .collect();
        let held: f64 = own.iter().map(|&i| ctx.land.fields[i].rect.area_ha()).sum();
        own.retain(|&i| ctx.land.fields[i].unthreshed_kg() <= 0.0);
        own.sort_by(|&a, &b| {
            let (fa, fb) = (&ctx.land.fields[a], &ctx.land.fields[b]);
            distance_m(fa.rect.centre_m(), home)
                .total_cmp(&distance_m(fb.rect.centre_m(), home))
                .then(fa.id.cmp(&fb.id))
        });
        let candidates: Vec<(f64, f64)> = own
            .iter()
            .map(|&i| {
                let f = &ctx.land.fields[i];
                (f.rect.area_ha(), distance_m(f.rect.centre_m(), home))
            })
            .collect();
        for k in pick_share(&candidates, held, share) {
            let f = &mut ctx.land.fields[own[k]];
            f.holder = Party::Household(to);
            f.household = to;
            self.fields_moved();
        }
    }

    /// What becomes of the fields of household `from`, which is no more, under the regime's
    /// succession rule (ADR-0007 §2; research 08-09 §1.7): to one heir, divided among its heirs'
    /// households (whole fields, as near equal in area as they can be, a crop or sheaves going
    /// with its field as part of the estate), or back to its settlement. `heirs` are the
    /// households of its nearest kin, the first of them the one its people's goods go to. Fields
    /// it worked that others hold are left vacant for their holders.
    pub(super) fn succeed(&mut self, ctx: &mut Ctx, from: PermanentId, heirs: &[PermanentId]) {
        let settlement = self.household(from).and_then(|x| x.settlement);
        let mut held: Vec<usize> = ctx
            .land
            .fields
            .iter()
            .enumerate()
            .filter(|(_, f)| f.holder == Party::Household(from))
            .map(|(i, _)| i)
            .collect();
        match ctx.regime.succession {
            Succession::Heir | Succession::Divided => {
                let heirs: Vec<PermanentId> = match ctx.regime.succession {
                    Succession::Heir => heirs.iter().copied().take(1).collect(),
                    _ => heirs.to_vec(),
                };
                if heirs.is_empty() {
                    return;
                }
                held.sort_by_key(|&i| ctx.land.fields[i].id);
                let areas: Vec<f64> = held
                    .iter()
                    .map(|&i| ctx.land.fields[i].rect.area_ha())
                    .collect();
                for (&i, k) in held.iter().zip(divide(&areas, heirs.len())) {
                    let f = &mut ctx.land.fields[i];
                    f.holder = Party::Household(heirs[k]);
                    if f.household == from {
                        f.household = heirs[k];
                        self.fields_moved();
                    }
                    // A tenant that inherits its field holds it now.
                    if f.holder == Party::Household(f.household) {
                        f.lease = None;
                    }
                }
            }
            Succession::Settlement => {
                if let Some(s) = settlement {
                    for i in held {
                        ctx.land.fields[i].holder = Party::Settlement(s);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_share_is_taken_in_whole_fields_nearest_first() {
        let quarter = 0.25;
        let fields = [
            (quarter, 10.0),
            (quarter, 40.0),
            (quarter, 90.0),
            (quarter, 300.0),
        ];
        // A third of a hectare is one field and a third: one field.
        assert_eq!(pick_share(&fields, 1.0, 1.0 / 3.0), vec![0]);
        // Two leavers of five take two fifths of it: 0.4 ha, nearer two fields than one.
        assert_eq!(pick_share(&fields, 1.0, 0.4), vec![0, 1]);
        assert!(
            pick_share(&fields, 1.0, 0.1).is_empty(),
            "less than half a field"
        );
        assert_eq!(pick_share(&fields, 1.0, 1.0).len(), 4);
    }

    #[test]
    fn an_estate_is_divided_as_evenly_as_whole_fields_allow() {
        // Five fields among two heirs: 0.5 + 0.25 against 0.25 + 0.25 + 0.2.
        let areas = [0.25, 0.5, 0.25, 0.2, 0.25];
        let heirs = divide(&areas, 2);
        let share = |k: usize| -> f64 {
            areas
                .iter()
                .zip(&heirs)
                .filter(|&(_, &h)| h == k)
                .map(|(a, _)| a)
                .sum()
        };
        assert_eq!(heirs[1], 0, "the largest field to the first heir");
        assert!((share(0) - 0.75).abs() < 1e-9 && (share(1) - 0.7).abs() < 1e-9);
        assert_eq!(divide(&areas, 1), vec![0; 5], "one heir takes all");
        assert!(divide(&[], 3).is_empty());
    }
}
