//! Refuse carried to a tip (M11f, second part; ADR-0038 §3; brief m11-building-waste §2.4;
//! research 12-10 §1.4, §1.9, §5.4, §5.9): where someone suspects a source of water, or a
//! household's heap has grown large beside another's home, anyone may propose that the polity open
//! a tip and its households carry their heaps there. Passing it names one place, once: clear
//! ground at least the law's distance from every open well, spring and stream and from every
//! home, the nearest such to the settlement's homes; with none, no tip opens and nobody carries.
//! A household's member carries its whole heap there, at most every so many days, walked and timed
//! as carrying a midden from the water is; on arrival its decaying share and its ash join the
//! tip's, and what it held of a disease lies at the tip's contagion node, washing and seeping to
//! the water from the tip's place by the same links as a heap's. It is kept by choice and breaks
//! only as cases (ADR-0025), as clearing middens does, which it supersedes for a household once a
//! tip is open.

use super::*;
use crate::contagion::{How, Move, Node};
use crate::decide::WatchFacts;
use crate::decide::WayFacts;
use crate::polity::{CoverDef, LawStatus, PolicyKind, Tip, TipDef, WaySite};
use crate::sickness::Outcome;

/// How far from a tip's place, metres beyond a cell, a carrier may stand and tip there.
const AT_TIP_CELLS: f64 = 2.0;

/// The ground a tip takes for each person of the settlement that opens it, square metres
/// (ADR-0038's amendment of 2026-11-18): research 12-10 §2.5's worked example, a town of 5,000
/// whose refuse a tip of a hectare raised two metres holds for about five years loose, scaled to
/// the people it serves: 10,000 m² over 5,000 people.
pub const TIP_M2_PER_PERSON: f64 = 2.0;

/// How full a tip is (ADR-0038's amendment of 2026-11-30): the cubic metres its refuse and the
/// earth covering it take, and the cubic metres its ground holds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TipFill {
    /// Cubic metres taken: what was tipped, loose, and the earth covering what lies under earth.
    pub filled_m3: f64,
    /// Cubic metres the tip holds: its ground's area raised to the terms' `fill_m`.
    pub capacity_m3: f64,
}

impl TipFill {
    /// Whether the tip takes no more: filled to its capacity.
    pub fn full(&self) -> bool {
        self.filled_m3 >= self.capacity_m3
    }
}

/// How full tip `tip` of polity `polity` is (ADR-0038's amendment of 2026-11-30; research 12-10
/// §1.5, §2.5, §5.4): its capacity is its ground's area ([`civ_land::tips::Tips`]) raised to the
/// terms' `fill_m` (of the template of the law that opened it, else the content's first carrying
/// refuse to a tip); what fills it is what was tipped, at the loose kilograms a cubic metre of the
/// content's covered tip where it has one (and its earth a cubic metre of refuse covered), else
/// at the tip terms' own `loose_kg_m3` (with nothing covered counted). A pure function of saved
/// state. `None` for a tip with no ground (one opened before 2026-11-18): it keeps no capacity and
/// never fills.
pub fn tip_fill(
    catalog: &crate::params::Catalog,
    land: &Land,
    polity: &crate::polity::Polity,
    tip: &Tip,
) -> Option<TipFill> {
    let ground = land.tips.list.iter().find(|g| g.id == tip.id)?.rect;
    let def = polity
        .laws
        .iter()
        .find(|l| l.id == tip.law)
        .and_then(|l| catalog.policies.get(usize::from(l.policy)))
        .and_then(|d| d.tip)
        .or_else(|| catalog.policies.iter().find_map(|d| d.tip))?;
    let (loose, cover) = match catalog.policies.iter().find_map(|d| d.cover) {
        Some(c) => (f64::from(c.loose_kg_m3), f64::from(c.cover_share)),
        None => (f64::from(def.loose_kg_m3), 0.0),
    };
    let loose = loose.max(1e-6);
    let area_m2 = f64::from(ground.w) * f64::from(ground.h) / 10_000.0;
    Some(TipFill {
        filled_m3: tip.tipped_kg() / loose + tip.covered_kg.max(0.0) / loose * cover.max(0.0),
        capacity_m3: area_m2 * f64::from(def.fill_m).max(0.0),
    })
}

impl Population {
    /// Whether tip `ti` of polity `pi` is full and takes no more (ADR-0038's amendment of
    /// 2026-11-30); never for a tip with no ground.
    pub(super) fn tip_is_full(&self, ctx: &Ctx, pi: usize, ti: usize) -> bool {
        let p = &self.polities[pi];
        p.tips
            .get(ti)
            .and_then(|t| tip_fill(ctx.catalog, ctx.land, p, t))
            .is_some_and(|f| f.full())
    }

    /// Whether tip `ti` of polity `pi` is full: for tests.
    #[doc(hidden)]
    pub fn tip_is_full_for_tests(&self, ctx: &Ctx, pi: usize, ti: usize) -> bool {
        self.tip_is_full(ctx, pi, ti)
    }

    /// Those of `households` of polity `pi` that would carry their heap to a tip and cannot (the
    /// issue `tip_full`, ADR-0038's amendment of 2026-11-30): where laws carrying refuse to a tip
    /// are in force there, each with its tip open and every such tip full, those whose heap holds
    /// anything; none otherwise (a law whose tip found no place asks nothing, as before).
    pub(super) fn tip_full(
        &self,
        ctx: &Ctx,
        pi: usize,
        households: &[PermanentId],
    ) -> Vec<PermanentId> {
        let p = &self.polities[pi];
        let mut laws = p
            .laws
            .iter()
            .filter(|l| l.status == LawStatus::InForce && l.kind == PolicyKind::RefuseToTip)
            .peekable();
        if laws.peek().is_none() {
            return Vec::new();
        }
        let all_full = laws.all(|l| {
            p.tips
                .iter()
                .position(|t| t.law == l.id)
                .is_some_and(|ti| self.tip_is_full(ctx, pi, ti))
        });
        if !all_full {
            return Vec::new();
        }
        households
            .iter()
            .copied()
            .filter(|&h| {
                self.household(h).is_some_and(|x| {
                    !x.members.is_empty()
                        && x.midden
                            .at_time(ctx.now, x.members.len(), &ctx.params.midden)
                            + x.midden.inert_kg()
                            > 0.0
                })
            })
            .collect()
    }

    /// The households of `households` with the issue `tip_full` now: for tests.
    #[doc(hidden)]
    pub fn tip_full_for_tests(
        &self,
        ctx: &Ctx,
        pi: usize,
        households: &[PermanentId],
    ) -> Vec<PermanentId> {
        self.tip_full(ctx, pi, households)
    }

    /// The terms of the first template that carries refuse to a tip, if the content has one.
    fn tip_def(ctx: &Ctx) -> Option<TipDef> {
        ctx.catalog.policies.iter().find_map(|d| d.tip)
    }

    /// Where a tip is: its place, if any polity keeps one of id `tip`.
    pub(super) fn tip_place(&self, tip: PermanentId) -> Option<(f32, f32)> {
        self.polities
            .iter()
            .flat_map(|p| p.tips.iter())
            .find(|t| t.id == tip)
            .map(|t| t.place)
    }

    /// The settlement of the polity that keeps tip `tip`.
    pub(super) fn tip_settlement(&self, tip: PermanentId) -> Option<PermanentId> {
        self.polities
            .iter()
            .find(|p| p.tips.iter().any(|t| t.id == tip))
            .map(|p| p.settlement)
    }

    /// Whether a spring rises within `radius_m` of `at`.
    fn spring_near(ctx: &Ctx, at: (f32, f32), radius_m: f64) -> bool {
        let (ax, ay) = (f64::from(at.0), f64::from(at.1));
        ctx.land
            .water
            .aquifer
            .seep
            .iter()
            .flatten()
            .any(|&(cell, _)| {
                let (sx, sy) = cell_centre(ctx.map, cell as usize);
                (f64::from(sx) - ax).hypot(f64::from(sy) - ay) <= radius_m
            })
    }

    /// Where a law of terms `def` of the polity of `settlement` would open its tip (ADR-0038 §3):
    /// of the cells about the settlement's homes on clear dry ground more than `from_m` from every
    /// open well, spring and stream and from every home, and from every open well as far as a
    /// rule keeping middens from wells in force there asks, the one nearest its homes (least
    /// summed distance), as a cell's centre, where the tip's footprint about it
    /// ([`Population::tip_side_m`]) is clear ground; none where the settlement has no homes or no
    /// cell qualifies.
    pub(super) fn tip_site(
        &self,
        ctx: &Ctx,
        settlement: PermanentId,
        def: &TipDef,
    ) -> Option<(f32, f32)> {
        let from = f64::from(def.from_m);
        // The siting rules the polity keeps (ADR-0038 §3: `midden_from_wells`).
        let wells_from = self
            .rules_in_force(ctx, Some(settlement))
            .into_iter()
            .filter_map(|(_, t)| match t {
                crate::polity::RuleTemplate::MiddenFromWells { from_m } => Some(f64::from(from_m)),
                _ => None,
            })
            .fold(from, f64::max);
        let wells: Vec<(f64, f64)> = ctx
            .land
            .wells
            .list
            .iter()
            .filter(|w| w.is_open())
            .map(|w| {
                let (x, y) = w.rect.centre_m();
                (f64::from(x), f64::from(y))
            })
            .collect();
        let homes: Vec<(f64, f64)> = self
            .households
            .iter()
            .map(|(_, x)| x)
            .filter(|x| !x.members.is_empty())
            .map(|x| (f64::from(x.home.0), f64::from(x.home.1)))
            .collect();
        let ours: Vec<(f64, f64)> = self
            .households
            .iter()
            .map(|(_, x)| x)
            .filter(|x| x.settlement == Some(settlement) && !x.members.is_empty())
            .map(|x| (f64::from(x.home.0), f64::from(x.home.1)))
            .collect();
        if ours.is_empty() {
            return None;
        }
        let map = ctx.map;
        let size = f64::from(map.cell_size_m);
        // About the settlement's homes, far enough out to clear them and the water near them.
        let pad = 4.0 * from + size;
        let (x0, x1, y0, y1) = ours.iter().fold(
            (f64::MAX, f64::MIN, f64::MAX, f64::MIN),
            |(a, b, c, d), &(x, y)| (a.min(x), b.max(x), c.min(y), d.max(y)),
        );
        let cell = |v: f64, n: u32| ((v / size).floor() as i64).clamp(0, i64::from(n) - 1);
        let (cx0, cx1) = (cell(x0 - pad, map.width), cell(x1 + pad, map.width));
        let (cy0, cy1) = (cell(y0 - pad, map.height), cell(y1 + pad, map.height));
        let cm = |m: f64| (m * 100.0).round() as i32;
        let half = cm(Self::tip_side_m(self.tip_people(settlement)) / 2.0).max(1);
        let mut best: Option<((f32, f32), f64)> = None;
        for y in cy0..=cy1 {
            for x in cx0..=cx1 {
                let i = (y * i64::from(map.width) + x) as usize;
                if map.water[i] != WATER_LAND {
                    continue;
                }
                let (px, py) = ((x as f64 + 0.5) * size, (y as f64 + 0.5) * size);
                let sum: f64 = ours.iter().map(|&(hx, hy)| (hx - px).hypot(hy - py)).sum();
                if best.is_some_and(|b| sum >= b.1) {
                    continue;
                }
                if homes
                    .iter()
                    .any(|&(hx, hy)| (hx - px).hypot(hy - py) <= from)
                    || wells
                        .iter()
                        .any(|&(wx, wy)| (wx - px).hypot(wy - py) <= wells_from)
                {
                    continue;
                }
                let at = (px as f32, py as f32);
                if Self::nearest_source(ctx, at, from).is_some() || Self::spring_near(ctx, at, from)
                {
                    continue;
                }
                let (cx, cy) = (cm(px), cm(py));
                let rect = civ_land::RectCm {
                    x: cx - half,
                    y: cy - half,
                    w: 2 * half,
                    h: 2 * half,
                };
                if !crate::build::plot_clear(ctx.land, map, ctx.nav, &rect) {
                    continue;
                }
                best = Some((at, sum));
            }
        }
        best.map(|b| b.0)
    }

    /// The people of settlement `settlement`'s households, whom a tip it opens serves.
    fn tip_people(&self, settlement: PermanentId) -> usize {
        self.households
            .iter()
            .map(|(_, x)| x)
            .filter(|x| x.settlement == Some(settlement))
            .map(|x| x.members.len())
            .sum()
    }

    /// The side of the square a tip serving `people` takes, metres: [`TIP_M2_PER_PERSON`] for
    /// each (ADR-0038's amendment of 2026-11-18), a person at least.
    pub fn tip_side_m(people: usize) -> f64 {
        (TIP_M2_PER_PERSON * people.max(1) as f64).sqrt()
    }

    /// The ground a tip at `place` serving `people` takes: the square of [`Population::tip_side_m`]
    /// about it.
    fn tip_ground(place: (f32, f32), people: usize) -> civ_land::RectCm {
        let half = ((Self::tip_side_m(people) / 2.0) * 100.0).round().max(1.0) as i32;
        let (cx, cy) = (
            (f64::from(place.0) * 100.0).round() as i32,
            (f64::from(place.1) * 100.0).round() as i32,
        );
        civ_land::RectCm {
            x: cx - half,
            y: cy - half,
            w: 2 * half,
            h: 2 * half,
        }
    }

    /// Opens the tip of law `law` of polity `pi`, just passed (ADR-0038 §3), where
    /// [`Population::tip_site`] finds one; none where no place qualifies. Its ground is the
    /// land's from then on (ADR-0038's amendment of 2026-11-18): nothing is built, laid out,
    /// dug or broken on it.
    pub(super) fn open_tip(&mut self, ctx: &mut Ctx, pi: usize, law: PermanentId) {
        let Some(def) = self.polities[pi]
            .laws
            .iter()
            .find(|l| l.id == law)
            .and_then(|l| ctx.catalog.policies.get(usize::from(l.policy)))
            .and_then(|d| d.tip)
        else {
            return;
        };
        let settlement = self.polities[pi].settlement;
        let Some(place) = self.tip_site(ctx, settlement, &def) else {
            return;
        };
        let id = ctx.ids.allocate();
        let rect = Self::tip_ground(place, self.tip_people(settlement));
        ctx.land
            .tips
            .list
            .push(civ_land::tips::TipGround { id, rect });
        self.polities[pi].tips.push(Tip {
            id,
            law,
            opened: ctx.now.day_index(),
            place,
            kg: 0.0,
            ash_kg: 0.0,
            households: Vec::new(),
            discards: Vec::new(),
            covered_kg: 0.0,
        });
    }

    /// The law carrying refuse to a tip where household `hh` lives, if one is in force and its tip
    /// is open and not full (a full tip asks nothing: ADR-0038's amendment of 2026-11-30, and a
    /// law asking what cannot be done is not broken, ADR-0025): the first such, the polity's
    /// index, the law's, the tip's and the terms.
    pub(super) fn tip_law(
        &self,
        ctx: &Ctx,
        hh: &Household,
    ) -> Option<(usize, usize, usize, TipDef)> {
        let pi = self.polity_of(hh.settlement?)?;
        let polity = &self.polities[pi];
        polity
            .laws
            .iter()
            .enumerate()
            .filter(|(_, l)| l.status == LawStatus::InForce && l.kind == PolicyKind::RefuseToTip)
            .find_map(|(li, l)| {
                let def = ctx.catalog.policies.get(usize::from(l.policy))?.tip?;
                let ti = polity.tips.iter().position(|t| t.law == l.id)?;
                (!self.tip_is_full(ctx, pi, ti)).then_some((pi, li, ti, def))
            })
    }

    /// Whether household `x` carried its heap to a tip within terms `def`'s days as of `day`.
    fn tipped_lately(x: &Household, def: &TipDef, day: i64) -> bool {
        x.midden.tipped >= 0 && day - x.midden.tipped < i64::from(def.every_days.max(1))
    }

    /// The heap person `person` of household `hh` could carry to the tip now, where a law carrying
    /// refuse to one is in force and its tip open: in daylight, when the heap holds anything, was
    /// not tipped within the law's days and they know the law, the tip and what keeping the law
    /// weighs with them. `None` inside means the law applies and asks nothing now.
    pub(super) fn tip_facts(
        &self,
        ctx: &Ctx,
        person: PermanentId,
        hh: &Household,
        dark: bool,
    ) -> Option<Option<WatchFacts>> {
        let (pi, li, ti, def) = self.tip_law(ctx, hh)?;
        let day = ctx.now.day_index();
        let kg = hh
            .midden
            .at_time(ctx.now, hh.members.len(), &ctx.params.midden)
            + hh.midden.inert_kg();
        let law = &self.polities[pi].laws[li];
        if dark || kg <= 0.0 || Self::tipped_lately(hh, &def, day) || !law.knows(person) {
            return Some(None);
        }
        let stance = law
            .stances
            .iter()
            .find(|r| r.person == person)
            .map_or(0.0, |r| r.stance.sign());
        let regard = self.ties.regard(person, law.sponsor, day, &ctx.params.ties);
        let norm = self.norm_points(ctx, person);
        let points =
            crate::polity::comply_points(norm, stance, regard, 0.0, &ctx.params.polity).max(0.0);
        if points <= 0.0 {
            return Some(None);
        }
        Some(Some(WatchFacts {
            stops: vec![self.polities[pi].tips[ti].place],
            points,
        }))
    }

    /// Person `person` of household `household`, standing at `pos`, carried its heap to the tip of
    /// the law where it lives (ADR-0038 §3), if they stand at it: the heap's decaying share and its
    /// ash join the tip's, and what it held of each disease moves to the tip's node, recorded.
    /// Returns whether a law carrying refuse to a tip applies to the household.
    pub(super) fn carry_to_tip(
        &mut self,
        ctx: &Ctx,
        household: PermanentId,
        pos: (f32, f32),
    ) -> bool {
        let Some((pi, _, ti, _)) = self.household(household).and_then(|x| self.tip_law(ctx, x))
        else {
            return false;
        };
        let place = self.polities[pi].tips[ti].place;
        let reach = AT_TIP_CELLS * f64::from(ctx.map.cell_size_m);
        if f64::from(pos.0 - place.0).hypot(f64::from(pos.1 - place.1)) > reach {
            return true;
        }
        self.tip_heap(ctx, household, pi, ti);
        true
    }

    /// Empties household `household`'s heap into tip `ti` of polity `pi` now.
    fn tip_heap(&mut self, ctx: &Ctx, household: PermanentId, pi: usize, ti: usize) {
        self.tip_share(ctx, household, pi, ti, 1.0);
    }

    /// Moves share `share` (0-1) of household `household`'s heap, its decaying share, its ash and
    /// its discards (ADR-0044 §1), into tip `ti` of polity `pi` now, with that share of what it
    /// holds of each disease, recorded as carried (ADR-0038 §3, and a refuse round's call, §4);
    /// the heap counts as tipped today. Returns the kilograms moved of its decaying share, of its
    /// ash and of its discards.
    pub(super) fn tip_share(
        &mut self,
        ctx: &Ctx,
        household: PermanentId,
        pi: usize,
        ti: usize,
        share: f64,
    ) -> (f64, f64, f64) {
        let day = ctx.now.day_index();
        let share = share.clamp(0.0, 1.0);
        let Some(x) = self.household_mut(household) else {
            return (0.0, 0.0, 0.0);
        };
        let members = x.members.len();
        x.midden.settle(ctx.now, members, &ctx.params.midden);
        let (kg, ash_kg) = if share >= 1.0 {
            (x.midden.kg, x.midden.ash_kg)
        } else {
            (x.midden.kg * share, x.midden.ash_kg * share)
        };
        if share >= 1.0 {
            x.midden.kg = 0.0;
            x.midden.ash_kg = 0.0;
        } else {
            x.midden.kg -= kg;
            x.midden.ash_kg -= ash_kg;
        }
        let discards = crate::person::take_discards(&mut x.midden.discards, share);
        let discard_kg = crate::person::discards_kg(&discards);
        x.midden.tipped = day;
        let tip = &mut self.polities[pi].tips[ti];
        tip.kg += kg;
        tip.ash_kg += ash_kg;
        for (g, kg) in discards {
            crate::person::add_discard(&mut tip.discards, usize::from(g), kg);
        }
        if let Err(i) = tip.households.binary_search(&household) {
            tip.households.insert(i, household);
        }
        let tip_id = tip.id;
        // Under a law covering it, what came is asked covered (ADR-0038 §6's covering).
        self.ask_cover(ctx, pi, ti, kg + ash_kg + discard_kg);
        let to = Node::Tip(tip_id);
        let from = Node::Midden(household);
        let diseases: Vec<u16> = self
            .contagion
            .loads
            .keys()
            .filter(|(n, _)| *n == from)
            .map(|&(_, d)| d)
            .collect();
        for disease in diseases {
            let amount = self.contagion.take(from, disease, share);
            self.contagion.add(to, disease, amount);
            self.contagion.record(Move {
                day,
                disease,
                how: How::Carried,
                from,
                to,
                amount,
            });
        }
        self.changed(household);
        (kg, ash_kg, discard_kg)
    }

    /// The day's breaches of each law carrying refuse to a tip (ADR-0038 §3): a household of its
    /// settlement whose heap holds anything and was not carried to the open tip within the law's
    /// days, counted from the tip's opening, breaks it; nobody breaks a law whose tip is full
    /// (ADR-0038's amendment of 2026-11-30; ADR-0025).
    pub(super) fn tips_day(&mut self, ctx: &Ctx, day: i64) {
        let laws: Vec<(usize, usize, PermanentId, TipDef, i64)> = self
            .polities
            .iter()
            .enumerate()
            .flat_map(|(pi, p)| {
                p.laws
                    .iter()
                    .enumerate()
                    .filter(|(_, l)| {
                        l.status == LawStatus::InForce && l.kind == PolicyKind::RefuseToTip
                    })
                    .filter_map(move |(li, l)| {
                        let ti = p.tips.iter().position(|t| t.law == l.id)?;
                        Some((pi, li, ti, p.settlement, l.policy, p.tips[ti].opened))
                    })
            })
            .filter(|&(pi, _, ti, _, _, _)| !self.tip_is_full(ctx, pi, ti))
            .filter_map(|(pi, li, _, s, policy, opened)| {
                let def = ctx.catalog.policies.get(usize::from(policy))?.tip?;
                Some((pi, li, s, def, opened))
            })
            .collect();
        for (pi, li, settlement, def, opened) in laws {
            if day - opened < i64::from(def.every_days.max(1)) {
                continue;
            }
            let broken = self
                .households
                .iter()
                .map(|(_, x)| x)
                .filter(|x| x.settlement == Some(settlement) && !x.members.is_empty())
                .filter(|x| !Self::tipped_lately(x, &def, day))
                .filter(|x| {
                    x.midden
                        .at_time(ctx.now, x.members.len(), &ctx.params.midden)
                        + x.midden.inert_kg()
                        > 0.0
                })
                .count() as u32;
            if let Some(law) = self.polities[pi].laws.get_mut(li) {
                law.compliance.broken += broken;
            }
        }
    }

    /// Those of `households` whose heap, its decaying share and its ash, holds more than the
    /// content's `heap_kg` within its `heap_near_m` of another household's home (the issue
    /// `heaps_near`, ADR-0038 §3), by id; none without a template carrying refuse to a tip.
    pub(super) fn heaps_near(&self, ctx: &Ctx, households: &[PermanentId]) -> Vec<PermanentId> {
        let Some(def) = Self::tip_def(ctx) else {
            return Vec::new();
        };
        let day = ctx.now.day_index();
        let near = f64::from(def.heap_near_m);
        households
            .iter()
            .copied()
            .filter(|&h| {
                let Some(x) = self.household(h) else {
                    return false;
                };
                let kg = x
                    .midden
                    .at_time(ctx.now, x.members.len(), &ctx.params.midden)
                    + x.midden.inert_kg();
                if kg <= f64::from(def.heap_kg) {
                    return false;
                }
                let at = self.midden_place(ctx, x, day);
                self.households.iter().map(|(_, o)| o).any(|o| {
                    o.id != h
                        && !o.members.is_empty()
                        && f64::from(o.home.0 - at.0).hypot(f64::from(o.home.1 - at.1)) <= near
                })
            })
            .collect()
    }

    /// What carrying refuse to a tip would bring each of `households` a year and cost it, kcal
    /// (ADR-0038 §3), as clearing middens is weighed: its people's deaths of disease within the
    /// year, at the template's share it believes a cleaner place would have spared, each weighed
    /// as a licence's death avoided; and the template's hours a carrying every `every_days` days
    /// of the year, at what an hour of its work brings in food.
    pub(super) fn tips_forecasts(
        &self,
        ctx: &Ctx,
        households: &[PermanentId],
    ) -> Vec<(PermanentId, f64, f64)> {
        let Some(def) = Self::tip_def(ctx) else {
            return Vec::new();
        };
        let params = ctx.params;
        let since = ctx.now.day_index() - DAYS_PER_YEAR;
        let day_h = params.farm.work_hours_per_day;
        let mut deaths: Vec<(PermanentId, usize)> = Vec::new();
        for e in self
            .sickness
            .episodes()
            .iter()
            .rev()
            .take_while(|e| e.infected >= since - 120)
        {
            let (Some((d, Outcome::Died)), Some(h)) = (e.ended, e.household) else {
                continue;
            };
            if d <= since || !households.contains(&h) {
                continue;
            }
            match deaths.iter_mut().find(|x| x.0 == h) {
                Some(x) => x.1 += 1,
                None => deaths.push((h, 1)),
            }
        }
        households
            .iter()
            .filter_map(|&h| {
                let x = self.household(h)?;
                let died = deaths.iter().find(|d| d.0 == h).map_or(0, |d| d.1);
                let kcal = self.hour_kcal(ctx, x);
                let gain = died as f64
                    * f64::from(def.avoided_share)
                    * params.suspicion.w_death
                    * day_h
                    * kcal;
                let cost = DAYS_PER_YEAR as f64 / f64::from(def.every_days.max(1))
                    * f64::from(def.carry_h)
                    * kcal;
                Some((h, gain, cost))
            })
            .collect()
    }

    /// Opens the tip of law `law` of polity `pi` as passing it would: for tests.
    #[doc(hidden)]
    pub fn open_tip_for_tests(&mut self, ctx: &mut Ctx, pi: usize, law: PermanentId) {
        self.open_tip(ctx, pi, law);
    }

    /// Where a law of the content's terms would open the tip of settlement `settlement`: for
    /// tests.
    #[doc(hidden)]
    pub fn tip_site_for_tests(&self, ctx: &Ctx, settlement: PermanentId) -> Option<(f32, f32)> {
        Self::tip_def(ctx).and_then(|d| self.tip_site(ctx, settlement, &d))
    }

    /// Person `person` carries their household's heap to `pos`, as arriving there with it does:
    /// for tests.
    #[doc(hidden)]
    pub fn carry_midden_for_tests(&mut self, ctx: &Ctx, person: PermanentId, pos: (f32, f32)) {
        self.carry_midden(ctx, person, pos);
    }

    /// The households of `households` with the issue `heaps_near` now: for tests.
    #[doc(hidden)]
    pub fn heaps_near_for_tests(&self, ctx: &Ctx, households: &[PermanentId]) -> Vec<PermanentId> {
        self.heaps_near(ctx, households)
    }

    /// The law covering polity `pi`'s tip in force, if any (ADR-0038 §6's covering): its index
    /// among the polity's laws and its terms.
    pub(super) fn cover_law(&self, ctx: &Ctx, pi: usize) -> Option<(usize, CoverDef)> {
        self.polities[pi]
            .laws
            .iter()
            .enumerate()
            .filter(|(_, l)| l.status == LawStatus::InForce && l.kind == PolicyKind::CoverTip)
            .find_map(|(li, l)| Some((li, ctx.catalog.policies.get(usize::from(l.policy))?.cover?)))
    }

    /// Hours covering a kilogram of refuse takes under terms `def`, at the people's digging hours
    /// a cubic metre of earth.
    fn cover_h_per_kg(ctx: &Ctx, def: &CoverDef) -> f64 {
        def.h_per_kg(ctx.params.digging.h_per_m3)
    }

    /// Under a law covering polity `pi`'s tip in force, `kg` more of refuse come to its tip `ti`
    /// are asked covered: their hours join the law's work, whose site is that tip (ADR-0038 §6's
    /// covering). Nothing without such a law.
    fn ask_cover(&mut self, ctx: &Ctx, pi: usize, ti: usize, kg: f64) {
        let Some((li, def)) = self.cover_law(ctx, pi) else {
            return;
        };
        let hours = kg.max(0.0) * Self::cover_h_per_kg(ctx, &def);
        let law = self.polities[pi].laws[li].id;
        let tip = &self.polities[pi].tips[ti];
        let (id, cell) = (tip.id, cell_of(ctx.map, tip.place) as u32);
        let p = &mut self.polities[pi];
        match p.ways.iter_mut().find(|w| w.0 == law) {
            Some(w) => {
                w.1.labour_h += hours;
                (w.1.cell, w.1.work) = (cell, Some(id));
            }
            None => p.ways.push((
                law,
                WaySite {
                    cell,
                    labour_h: hours,
                    work: Some(id),
                },
            )),
        }
    }

    /// Kilograms a year come to polity `pi`'s tip `ti`, at the rate they have come since it opened
    /// (at least 30 days counted).
    fn tip_kg_year(&self, ctx: &Ctx, pi: usize, ti: usize) -> f64 {
        let t = &self.polities[pi].tips[ti];
        let days = (ctx.now.day_index() - t.opened).max(30) as f64;
        t.tipped_kg() / days * DAYS_PER_YEAR as f64
    }

    /// What covering polity `pi`'s open tip would bring each of `households` a year and cost it,
    /// kcal (ADR-0038 §6's covering), as carrying refuse there is weighed: its people's deaths of
    /// disease within the year, at the template's share it believes covering would have spared,
    /// each weighed as a licence's death avoided; and its equal share of a year's covering, the
    /// refuse coming at the rate it has come, at what an hour of its work brings in food. None
    /// without an open tip or a template covering one.
    pub(super) fn cover_forecasts(
        &self,
        ctx: &Ctx,
        pi: usize,
        households: &[PermanentId],
    ) -> Vec<(PermanentId, f64, f64)> {
        let (Some(def), Some(ti)) = (
            ctx.catalog.policies.iter().find_map(|d| d.cover),
            self.kept_tip(pi),
        ) else {
            return Vec::new();
        };
        let params = ctx.params;
        let year_h = self.tip_kg_year(ctx, pi, ti) * Self::cover_h_per_kg(ctx, &def);
        let share_h = year_h / households.len().max(1) as f64;
        let deaths = self.deaths_of_disease(ctx, households);
        households
            .iter()
            .filter_map(|&h| {
                let x = self.household(h)?;
                let died = deaths.iter().find(|d| d.0 == h).map_or(0, |d| d.1);
                let kcal = self.hour_kcal(ctx, x);
                let gain = died as f64
                    * f64::from(def.avoided_share)
                    * params.suspicion.w_death
                    * params.farm.work_hours_per_day
                    * kcal;
                Some((h, gain, share_h * kcal))
            })
            .collect()
    }

    /// A law covering polity `pi`'s tip, `law`, has passed (ADR-0038 §6's covering): the refuse
    /// lying open on its open tip is asked covered at once, and each household's reckoning of the
    /// hours of its own a year an hour of covering spares it is kept, as a passing place keeps
    /// what it would spare. Nothing where no tip is open.
    pub(super) fn cover_passed(&mut self, ctx: &Ctx, pi: usize, law: PermanentId) {
        let Some(ti) = self.kept_tip(pi) else {
            return;
        };
        let Some(def) = self.polities[pi]
            .laws
            .iter()
            .find(|l| l.id == law)
            .and_then(|l| ctx.catalog.policies.get(usize::from(l.policy)))
            .and_then(|d| d.cover)
        else {
            return;
        };
        let mut households: Vec<PermanentId> = self
            .households
            .iter()
            .filter(|(_, x)| self.polities[pi].holds(x.settlement) && !x.members.is_empty())
            .map(|(_, x)| x.id)
            .collect();
        households.sort_unstable();
        let year_h = self.tip_kg_year(ctx, pi, ti) * Self::cover_h_per_kg(ctx, &def);
        let saves: Vec<(PermanentId, f32)> = self
            .cover_forecasts(ctx, pi, &households)
            .into_iter()
            .filter_map(|(h, gain, _)| {
                let kcal = self.hour_kcal(ctx, self.household(h)?).max(1e-9);
                Some((h, (gain / kcal / year_h.max(1e-6)) as f32))
            })
            .collect();
        let open = self.polities[pi].tips[ti].open_kg();
        let p = &mut self.polities[pi];
        if !p.ways.iter().any(|w| w.0 == law) {
            let tip = &p.tips[ti];
            p.ways.push((
                law,
                WaySite {
                    cell: cell_of(ctx.map, tip.place) as u32,
                    labour_h: 0.0,
                    work: Some(tip.id),
                },
            ));
        }
        p.way_saves.retain(|s| s.0 != law);
        for (h, spared) in saves {
            p.way_saves.push((law, h, spared));
        }
        p.way_saves.sort_unstable_by_key(|s| (s.0, s.1));
        if open > 0.0 {
            // Asked as though it had just come.
            let li = p.laws.iter().position(|l| l.id == law);
            if li.is_some() {
                self.ask_cover(ctx, pi, ti, open);
            }
        }
    }

    /// The covering household `x`'s people may work at its polity's tip under a law in force
    /// `person` knows of (ADR-0038 §6's covering), as common work at a passing place is weighed:
    /// the walk there from home, the hours of covering what lies open, the hours of its own a year
    /// each hour spares the household as it reckoned when the law passed, and, while the household
    /// has not given its equal share of what was asked, what keeping to the gathering's word is
    /// worth to `person`. `None` where nothing lies open or no such law applies.
    pub(super) fn cover_facts(
        &self,
        ctx: &Ctx,
        x: &Household,
        person: PermanentId,
    ) -> Option<WayFacts> {
        let pi = self.polity_of(x.settlement?)?;
        let (li, def) = self.cover_law(ctx, pi)?;
        let polity = &self.polities[pi];
        let law = &polity.laws[li];
        if !law.knows(person) {
            return None;
        }
        let site = polity.way_site_of(law.id)?;
        let tip = polity.tips.iter().find(|t| Some(t.id) == site.work)?;
        let left_h = tip.open_kg() * Self::cover_h_per_kg(ctx, &def);
        if left_h <= 1e-9 {
            return None;
        }
        let households = self
            .households
            .iter()
            .filter(|(_, y)| polity.holds(y.settlement) && !y.members.is_empty())
            .count()
            .max(1);
        let share = site.labour_h / households as f64;
        let mut duty = 0.0;
        if f64::from(polity.way_given_by(law.id, x.id)) + 1e-6 < share {
            let stance = law
                .stances
                .iter()
                .find(|r| r.person == person)
                .map_or(0.0, |r| r.stance.sign());
            let regard =
                self.ties
                    .regard(person, law.sponsor, ctx.now.day_index(), &ctx.params.ties);
            let norm = self.norm_points(ctx, person);
            duty = crate::polity::comply_points(norm, stance, regard, 0.0, &ctx.params.polity)
                .max(0.0);
        }
        let pace = ctx.params.nav.tobler_ms(0.0).max(1e-6);
        let at = tip.place;
        Some(WayFacts {
            way: tip.id,
            at,
            walk_min: f64::from((at.0 - x.home.0).hypot(at.1 - x.home.1)) / pace / 60.0,
            left_h,
            saves_per_hour: f64::from(polity.way_saves_of(law.id, x.id)),
            duty,
            full: false,
        })
    }

    /// Whether `id` is a tip some polity keeps.
    pub(super) fn is_tip(&self, id: PermanentId) -> bool {
        self.tip_place(id).is_some()
    }

    /// `hours` of work by someone of `household` covering tip `tip` (ADR-0038 §6's covering),
    /// while a law of its polity covering it is in force and the household lives under it: a
    /// kilogram of what lies open is covered each `h_per_kg` hours, no more than lies open. The
    /// hours it took are the household's given to the law, and to the polity's works, paid where
    /// a law of pay for common work is in force.
    pub(super) fn cover_work(
        &mut self,
        ctx: &Ctx,
        household: PermanentId,
        tip: PermanentId,
        hours: f64,
    ) {
        let Some(pi) = self
            .polities
            .iter()
            .position(|p| p.tips.iter().any(|t| t.id == tip))
        else {
            return;
        };
        if !self
            .household(household)
            .is_some_and(|x| self.polities[pi].holds(x.settlement))
        {
            return;
        }
        let Some((li, def)) = self.cover_law(ctx, pi) else {
            return;
        };
        let (law, polity) = (self.polities[pi].laws[li].id, self.polities[pi].id);
        if self.polities[pi]
            .way_site_of(law)
            .is_none_or(|s| s.work != Some(tip))
        {
            return;
        }
        let per_kg = Self::cover_h_per_kg(ctx, &def);
        let Some(t) = self.polities[pi].tips.iter_mut().find(|t| t.id == tip) else {
            return;
        };
        let kg = (hours.max(0.0) / per_kg.max(1e-12)).min(t.open_kg());
        if kg <= 0.0 {
            return;
        }
        t.covered_kg += kg;
        if t.open_kg() <= crate::polity::COVERED_KG {
            t.covered_kg = t.tipped_kg();
        }
        let took = kg * per_kg;
        self.polities[pi].give_to_way(law, household, took as f32);
        self.work_given.push((polity, household, took));
    }

    /// Whether tip `tip` lies all under earth, so that no rain washes any of it off.
    pub(super) fn tip_covered(&self, tip: PermanentId) -> bool {
        self.polities
            .iter()
            .flat_map(|p| p.tips.iter())
            .find(|t| t.id == tip)
            .is_some_and(Tip::covered)
    }

    /// A law covering tips, `law`, of polity `pi` passed, as passing it does: for tests.
    #[doc(hidden)]
    pub fn cover_passed_for_tests(&mut self, ctx: &mut Ctx, pi: usize, law: PermanentId) {
        self.cover_passed(ctx, pi, law);
    }

    /// What covering polity `pi`'s tip would bring and cost each of `households`: for tests.
    #[doc(hidden)]
    pub fn cover_forecasts_for_tests(
        &self,
        ctx: &Ctx,
        pi: usize,
        households: &[PermanentId],
    ) -> Vec<(PermanentId, f64, f64)> {
        self.cover_forecasts(ctx, pi, households)
    }

    /// The covering household `household`'s person `person` may work now: for tests.
    #[doc(hidden)]
    pub fn cover_facts_for_tests(
        &self,
        ctx: &Ctx,
        household: PermanentId,
        person: PermanentId,
    ) -> Option<WayFacts> {
        self.household(household)
            .and_then(|x| self.cover_facts(ctx, x, person))
    }
}
