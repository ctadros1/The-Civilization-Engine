//! Sub-grid bank segments (ADR-0022 §11; research 11-12 §1.5).
//! The earthwork owns construction and its borrow pit; a segment owns the hydraulic crest.

use civ_core::PermanentId;
use civ_world::{WorldMap, hydraulics::FloodBarrier};

use crate::earth::{EarthKind, Earthwork};

/// One straight segment of a bank, linked to an earthwork. Metres from the map corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BankSegment {
    pub work: PermanentId,
    pub borrow: PermanentId,
    pub a: [f64; 2],
    pub b: [f64; 2],
    /// Finished height above the local ground, before settlement and erosion.
    pub height_m: f64,
    pub crest_width_m: f64,
    pub side_run: f64,
    /// Compacted volume per cubic metre excavated in place. Stored with the design.
    pub compacted_per_bank: f64,
    pub settlement_m: f64,
    pub erosion_m: f64,
    pub breached: bool,
    /// Soil washed off the bank, in compacted-equivalent cubic metres. Saved.
    pub sediment_m3: f64,
    /// Seepage damage held against it so far, 0 to 1: at 1 water has piped through and the
    /// bank has given way (M6b slice BG; research 11-12 §4.2). It persists until repaired.
    pub piping: f64,
    /// Compacted earth placed back on the finished bank from its borrow pit to make up its
    /// crest, m³ (M6b slice BG: mending). Saved.
    pub refill_m3: f64,
}

impl BankSegment {
    pub fn length_m(&self) -> f64 {
        (self.a[0] - self.b[0]).hypot(self.a[1] - self.b[1])
    }

    /// Compacted fill required by the trapezoid; never just its digging budget.
    pub fn fill_m3(&self) -> f64 {
        self.length_m()
            * (self.height_m * self.crest_width_m + self.side_run * self.height_m.powi(2))
    }

    /// A rising trapezoid has area C*h + z*h²; a share of its volume is not a share
    /// of its finished height.
    pub fn built_height_m(&self, done: f32) -> f64 {
        let area = (self.height_m * self.crest_width_m + self.side_run * self.height_m.powi(2))
            * f64::from(done);
        ((self.crest_width_m.powi(2) + 4.0 * self.side_run * area).sqrt() - self.crest_width_m)
            / (2.0 * self.side_run)
    }

    pub fn borrow_m3(&self) -> f64 {
        self.fill_m3() / self.compacted_per_bank
    }

    /// Its crest's height above its ground now, metres: as far as it is built, less what it
    /// has settled and what water has worn off it.
    pub fn crest_m(&self, done: f32) -> f64 {
        (self.built_height_m(done) - self.settlement_m - self.erosion_m).max(0.0)
    }

    /// The compacted volume of its trapezoid between heights `from` and `to`, m³.
    pub fn band_m3(&self, from: f64, to: f64) -> f64 {
        let area = |h: f64| self.crest_width_m * h + self.side_run * h * h;
        self.length_m() * (area(to.max(from)) - area(from)).max(0.0)
    }

    /// The height its crest rises to when `m3` of compacted earth is laid on a crest at `from`.
    fn rise_to(&self, from: f64, m3: f64) -> f64 {
        let area = self.crest_width_m * from
            + self.side_run * from * from
            + m3.max(0.0) / self.length_m().max(1e-9);
        ((self.crest_width_m.powi(2) + 4.0 * self.side_run * area).sqrt() - self.crest_width_m)
            / (2.0 * self.side_run)
    }

    /// Whether its borrow pit `pit` gave the earth in it, laid as `work` and put back since, to
    /// within the litre the land's check forgives.
    pub(crate) fn supplied_by(&self, work: &Earthwork, pit: &Earthwork) -> bool {
        f64::from(work.cut_m3) + self.refill_m3
            <= f64::from(pit.cut_m3) * self.compacted_per_bank + FORGIVEN_M3
    }

    /// What mending a finished bank would take (M6b slice BG; research 11-12 §4.1: refill and
    /// compact): compacted earth to bring its crest back to its design height, and compacted
    /// bank to dig out and tamp again where water has seeped through it (its damage's share of
    /// the whole bank, a design prior), m³. Nothing while it is still being built.
    pub fn mend_need(&self, work: &Earthwork) -> (f64, f64) {
        if work.done < 1.0 {
            return (0.0, 0.0);
        }
        (
            self.band_m3(self.crest_m(1.0), self.height_m),
            self.piping * self.fill_m3(),
        )
    }

    pub fn valid(&self, map: &WorldMap) -> bool {
        let width = f64::from(map.width) * f64::from(map.cell_size_m);
        let height = f64::from(map.height) * f64::from(map.cell_size_m);
        let finite = self
            .a
            .into_iter()
            .chain(self.b)
            .chain([
                self.height_m,
                self.crest_width_m,
                self.side_run,
                self.compacted_per_bank,
                self.settlement_m,
                self.erosion_m,
                self.sediment_m3,
                self.piping,
                self.refill_m3,
            ])
            .all(f64::is_finite);
        let length = self.length_m();
        let reach = self.crest_width_m / 2.0 + self.side_run * self.height_m;
        let normal = [
            (self.b[1] - self.a[1]) / length,
            (self.a[0] - self.b[0]) / length,
        ];
        let footprint_inside = [self.a, self.b].iter().all(|p| {
            [-1.0, 1.0].iter().all(|sign| {
                let x = p[0] + sign * normal[0] * reach;
                let y = p[1] + sign * normal[1] * reach;
                x >= 0.0 && y >= 0.0 && x <= width && y <= height
            })
        });
        finite
            && footprint_inside
            && self.length_m() > 0.0
            && self.height_m > 0.0
            && self.crest_width_m > 0.0
            && self.side_run > 0.0
            && self.compacted_per_bank > 0.0
            && self.compacted_per_bank <= 1.0
            && self.settlement_m >= 0.0
            && self.erosion_m >= 0.0
            && self.sediment_m3 >= 0.0
            && (0.0..=1.0).contains(&self.piping)
            && self.refill_m3 >= 0.0
            && [self.a, self.b]
                .iter()
                .all(|p| p[0] >= 0.0 && p[1] >= 0.0 && p[0] <= width && p[1] <= height)
    }

    /// The least axis-aligned rectangle holding the bank's full trapezoid, rounded out to
    /// whole centimetres: the ground a bank's earthwork reserves.
    pub fn envelope(&self) -> crate::RectCm {
        let length = self.length_m();
        let normal = [
            (self.b[1] - self.a[1]) / length,
            (self.a[0] - self.b[0]) / length,
        ];
        let reach = self.crest_width_m / 2.0 + self.side_run * self.height_m;
        let corners: Vec<[f64; 2]> = [self.a, self.b]
            .iter()
            .flat_map(|p| {
                [-1.0, 1.0].map(|sign| {
                    [
                        p[0] + sign * normal[0] * reach,
                        p[1] + sign * normal[1] * reach,
                    ]
                })
            })
            .collect();
        let x0 = corners.iter().map(|c| c[0]).fold(f64::INFINITY, f64::min);
        let y0 = corners.iter().map(|c| c[1]).fold(f64::INFINITY, f64::min);
        let x1 = corners
            .iter()
            .map(|c| c[0])
            .fold(f64::NEG_INFINITY, f64::max);
        let y1 = corners
            .iter()
            .map(|c| c[1])
            .fold(f64::NEG_INFINITY, f64::max);
        // A foot on a whole centimetre can round onto the wrong side of it once multiplied by a
        // hundred: the rectangle is read back as [`BankSegment::inside_envelope`] reads it, and is
        // a centimetre wider where it would leave the foot out. A bank whose own ground did not
        // hold it was begun and could never be given any earth.
        let span = |lo: f64, hi: f64| {
            let floor = (lo * 100.0).floor() as i32;
            let from = if f64::from(floor) / 100.0 > lo {
                floor - 1
            } else {
                floor
            };
            let size = ((hi * 100.0).ceil() as i32 - from).max(1);
            if f64::from(from) / 100.0 + f64::from(size) / 100.0 < hi {
                (from, size + 1)
            } else {
                (from, size)
            }
        };
        let ((x, w), (y, h)) = (span(x0, x1), span(y0, y1));
        crate::RectCm { x, y, w, h }
    }

    /// Whether `rect` comes closer than `gap_m` metres to the bank's footprint (the ground its
    /// full trapezoid covers, seen from above), by separating axes: near a corner it may count
    /// as near a rectangle a little farther. Unlike its [`BankSegment::envelope`], this follows
    /// a bank laid across the grid: the ground beside such a bank lies within its envelope.
    pub fn footprint_near(&self, rect: &crate::RectCm, gap_m: f64) -> bool {
        let length = self.length_m();
        let along = [
            (self.b[0] - self.a[0]) / length,
            (self.b[1] - self.a[1]) / length,
        ];
        let normal = [-along[1], along[0]];
        let reach = self.crest_width_m / 2.0 + self.side_run * self.height_m;
        let foot: Vec<[f64; 2]> = [self.a, self.b]
            .iter()
            .flat_map(|p| {
                [-1.0, 1.0].map(|sign| {
                    [
                        p[0] + sign * normal[0] * reach,
                        p[1] + sign * normal[1] * reach,
                    ]
                })
            })
            .collect();
        let (x0, y0) = (f64::from(rect.x) / 100.0, f64::from(rect.y) / 100.0);
        let (x1, y1) = (
            x0 + f64::from(rect.w) / 100.0,
            y0 + f64::from(rect.h) / 100.0,
        );
        let corners = [[x0, y0], [x1, y0], [x0, y1], [x1, y1]];
        let span = |points: &[[f64; 2]], axis: [f64; 2]| {
            points
                .iter()
                .map(|p| p[0] * axis[0] + p[1] * axis[1])
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| {
                    (lo.min(v), hi.max(v))
                })
        };
        [[1.0, 0.0], [0.0, 1.0], along, normal]
            .into_iter()
            .all(|axis| {
                let (a0, a1) = span(&foot, axis);
                let (b0, b1) = span(&corners, axis);
                a0 - gap_m < b1 && b0 - gap_m < a1
            })
    }

    /// The reserved envelope must contain the bank's full trapezoid, not just its line.
    pub fn inside_envelope(&self, rect: crate::RectCm) -> bool {
        let length = self.length_m();
        let normal = [
            (self.b[1] - self.a[1]) / length,
            (self.a[0] - self.b[0]) / length,
        ];
        let reach = self.crest_width_m / 2.0 + self.side_run * self.height_m;
        let x0 = f64::from(rect.x) / 100.0;
        let y0 = f64::from(rect.y) / 100.0;
        let x1 = x0 + f64::from(rect.w) / 100.0;
        let y1 = y0 + f64::from(rect.h) / 100.0;
        [self.a, self.b].iter().all(|p| {
            [-1.0, 1.0].iter().all(|sign| {
                let x = p[0] + sign * normal[0] * reach;
                let y = p[1] + sign * normal[1] * reach;
                x >= x0 && x <= x1 && y >= y0 && y <= y1
            })
        })
    }

    /// Edges crossed by the segment. The barrier retains its full sub-grid height, unlike
    /// cell-average ground shading. Unbuilt, eroded and breached segments block nothing.
    pub fn barriers(
        &self,
        map: &WorldMap,
        works: &[Earthwork],
        hands: &[f32],
    ) -> Vec<FloodBarrier> {
        let Some(work) = works
            .iter()
            .find(|w| w.id == self.work && w.kind == EarthKind::Bank)
        else {
            return Vec::new();
        };
        let height = (self.built_height_m(work.done) - self.settlement_m - self.erosion_m).max(0.0);
        if self.breached || height <= 0.0 {
            return Vec::new();
        }
        self.barriers_at(map, hands, height)
    }

    /// The edges the segment would block if it stood `height` metres above its ground: a
    /// design's crest before any earth is placed (M6b slice BG: choosing where to build).
    pub fn barriers_at(&self, map: &WorldMap, hands: &[f32], height: f64) -> Vec<FloodBarrier> {
        let cell = f64::from(map.cell_size_m);
        let min_x = (self.a[0].min(self.b[0]) / cell).floor().max(0.0) as u32;
        let min_y = (self.a[1].min(self.b[1]) / cell).floor().max(0.0) as u32;
        let max_x = (self.a[0].max(self.b[0]) / cell)
            .ceil()
            .min(f64::from(map.width.saturating_sub(1))) as u32;
        let max_y = (self.a[1].max(self.b[1]) / cell)
            .ceil()
            .min(f64::from(map.height.saturating_sub(1))) as u32;
        let mut out = Vec::new();
        for y in min_y.saturating_sub(1)..=max_y {
            for x in min_x.saturating_sub(1)..=max_x {
                let a = y * map.width + x;
                let centre = [(f64::from(x) + 0.5) * cell, (f64::from(y) + 0.5) * cell];
                for b in [
                    (x + 1 < map.width).then(|| a + 1),
                    (y + 1 < map.height).then(|| a + map.width),
                ]
                .into_iter()
                .flatten()
                {
                    let next = [
                        (f64::from(b % map.width) + 0.5) * cell,
                        (f64::from(b / map.width) + 0.5) * cell,
                    ];
                    if crosses(self.a, self.b, centre, next) {
                        out.push(FloodBarrier {
                            a,
                            b,
                            crest_hand_m: f64::from(hands[a as usize].max(hands[b as usize]))
                                + height,
                        });
                    }
                }
            }
        }
        out
    }
}

/// Ground differences under a bank's reserved envelope and its borrow pit. The geometry
/// and pit stay in the hydraulic account after a breach; cells shared by envelopes count once.
pub fn ground_changes(
    banks: &[BankSegment],
    works: &[Earthwork],
    map: &WorldMap,
    ground: &crate::earth::GroundDelta,
) -> Vec<(u32, f32)> {
    let mut cells = std::collections::BTreeSet::new();
    let cell = f64::from(map.cell_size_m);
    for bank in banks {
        if !bank.valid(map) {
            continue;
        }
        for id in [bank.work, bank.borrow] {
            let Some(work) = works.iter().find(|w| w.id == id) else {
                continue;
            };
            let r = work.rect;
            let x0 = (f64::from(r.x) / 100.0 / cell)
                .floor()
                .max(0.0)
                .min(f64::from(map.width)) as u32;
            let y0 = (f64::from(r.y) / 100.0 / cell)
                .floor()
                .max(0.0)
                .min(f64::from(map.height)) as u32;
            let x1 = ((f64::from(r.x) + f64::from(r.w)) / 100.0 / cell)
                .ceil()
                .max(0.0)
                .min(f64::from(map.width)) as u32;
            let y1 = ((f64::from(r.y) + f64::from(r.h)) / 100.0 / cell)
                .ceil()
                .max(0.0)
                .min(f64::from(map.height)) as u32;
            for y in y0..y1 {
                for x in x0..x1 {
                    cells.insert(y * map.width + x);
                }
            }
        }
    }
    cells
        .into_iter()
        .filter_map(|c| {
            let change = ground.at(c as usize);
            (change != 0.0).then_some((c, change))
        })
        .collect()
}

/// Authored damage priors, not annual failure probabilities (research 11-12 §4.2: separate
/// the load from the resistance; damage persists across events unless repaired).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BankParams {
    /// Crest metres eroded per day per metre of overflow head to the power 1.5.
    pub erosion_per_head_day: f64,
    /// Seepage damage a day per metre of water held against a bank below its crest: it gives
    /// way by piping once its damage reaches 1.
    pub piping_per_head_day: f64,
    /// The share of its built height placed fill settles by as it consolidates, and the time
    /// constant of that settling, days: design priors (research 11-12 names crest settlement
    /// among a levee's defects but gives no figure).
    pub settle_share: f64,
    pub settle_days: f64,
}

impl Default for BankParams {
    fn default() -> Self {
        Self {
            erosion_per_head_day: 0.02,
            piping_per_head_day: 0.01,
            settle_share: 0.05,
            settle_days: 365.0,
        }
    }
}

/// One day's settling of a bank's placed fill (M6b slice BG): its crest sinks toward
/// `settle_share` of its built height, most of the way within `settle_days`. Settling only
/// deepens; fill placed later settles in its turn. Mass is unchanged: the fill only packs down.
pub fn settle_day(bank: &mut BankSegment, work: &Earthwork, params: BankParams) -> bool {
    if work.done <= 0.0 || params.settle_share <= 0.0 || params.settle_days <= 0.0 {
        return false;
    }
    let target = params.settle_share * bank.built_height_m(work.done);
    if target <= bank.settlement_m {
        return false;
    }
    bank.settlement_m += (target - bank.settlement_m) * (1.0 - (-1.0 / params.settle_days).exp());
    true
}

/// One day's seepage through a bank (M6b slice BG; research 11-12 §4.2): water standing against
/// one side of it, below its crest, higher than the other side's water or ground, adds damage by
/// that head; at a damage of 1 water pipes through and the bank gives way before its crest is
/// reached. Uses the elapsed day's depths, as overtopping does.
pub fn pipe_day(
    bank: &mut BankSegment,
    work: &Earthwork,
    map: &WorldMap,
    floodplain: &civ_world::hydraulics::WorldFloodplain,
    depths: &[f32],
    params: BankParams,
    ground: &crate::earth::GroundDelta,
) -> bool {
    if bank.breached || work.done <= 0.0 || params.piping_per_head_day <= 0.0 {
        return false;
    }
    let hands = &floodplain.cell_hand;
    let surface = |c: u32| -> Option<(f64, bool)> {
        let d = f64::from(*depths.get(c as usize)?);
        let ground = f64::from(*hands.get(c as usize)?) + f64::from(ground.at(c as usize));
        Some((ground + d.max(0.0), d > 0.0))
    };
    let head = bank
        .barriers(map, std::slice::from_ref(work), hands)
        .iter()
        .filter_map(|edge| {
            let (a, b) = (surface(edge.a)?, surface(edge.b)?);
            let (high, low) = if a.0 >= b.0 { (a, b) } else { (b, a) };
            high.1
                .then(|| (high.0.min(edge.crest_hand_m) - low.0).max(0.0))
        })
        .fold(0.0_f64, f64::max);
    if head <= 0.0 {
        return false;
    }
    bank.piping = (bank.piping + params.piping_per_head_day * head).min(1.0);
    if bank.piping >= 1.0 {
        bank.breached = true;
    }
    true
}

/// Apply one day's actual overtopping. No head, no wear; soil removed from the bank
/// enters its explicit washed-sediment account rather than disappearing from construction.
pub fn overtop_day(
    bank: &mut BankSegment,
    work: &Earthwork,
    map: &WorldMap,
    floodplain: &civ_world::hydraulics::WorldFloodplain,
    depths: &[f32],
    params: BankParams,
    ground: &mut crate::earth::GroundDelta,
) -> bool {
    if bank.breached || work.done <= 0.0 || params.erosion_per_head_day <= 0.0 {
        return false;
    }
    let hands = &floodplain.cell_hand;
    let head = bank
        .barriers(map, std::slice::from_ref(work), hands)
        .iter()
        .map(|edge| {
            [edge.a, edge.b]
                .into_iter()
                .filter_map(|c| {
                    let d = *depths.get(c as usize)?;
                    (d > 0.0).then(|| {
                        f64::from(hands[c as usize])
                            + f64::from(ground.at(c as usize))
                            + f64::from(d)
                            - edge.crest_hand_m
                    })
                })
                .fold(0.0_f64, f64::max)
        })
        .fold(0.0_f64, f64::max);
    if head <= 0.0 {
        return false;
    }
    let height = bank.built_height_m(work.done);
    let before = (height - bank.erosion_m).max(0.0);
    let loss =
        (params.erosion_per_head_day * head.powf(1.5)).min((before - bank.settlement_m).max(0.0));
    if loss <= 0.0 {
        return false;
    }
    let after = (before - loss).max(0.0);
    let washed = bank.length_m()
        * (bank.crest_width_m * loss + bank.side_run * (before.powi(2) - after.powi(2)));
    let remaining = (f64::from(work.cut_m3) - bank.sediment_m3 + bank.refill_m3).max(0.0);
    let washed = washed.min(remaining);
    let samples = bank_samples(bank, height, map);
    let total: f64 = samples.iter().map(|(_, v)| v).sum();
    if total <= 0.0 {
        return false;
    }
    for ((x, y), volume) in samples {
        ground.add(
            (
                f64::from(x) * f64::from(map.cell_size_m) + 0.5,
                f64::from(y) * f64::from(map.cell_size_m) + 0.5,
            ),
            -volume * washed / total,
        );
    }
    bank.erosion_m += loss;
    bank.sediment_m3 += washed;
    bank.breached = after <= bank.settlement_m + 1e-9;
    true
}

fn crosses(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> bool {
    let cross = |x: [f64; 2], y: [f64; 2]| x[0] * y[1] - x[1] * y[0];
    let ab = [b[0] - a[0], b[1] - a[1]];
    let cd = [d[0] - c[0], d[1] - c[1]];
    let ac = [c[0] - a[0], c[1] - a[1]];
    let denominator = cross(ab, cd);
    if denominator.abs() < 1e-12 {
        return false;
    }
    let t = cross(ac, cd) / denominator;
    let u = cross(ac, ab) / denominator;
    (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u)
}

/// The least earth, m³ as it lay in the ground, a visit to a bank moves, for
/// [`roundings_m3`]. A visit is an hour or more (`work_with_others_on_bank`'s `min_minutes`) but
/// for the last of a job. The least an hour moves is a 14-year-old's, 0.71 of a grown worker's, at
/// the largest bank people lay out (400 m long and 3 m high, 8,400 m³ from a pit 97 m square, 77 m
/// off): digging takes 8 h a cubic metre, carrying 4.4 and tamping 2.4, so 0.048 m³. Rounded down
/// to leave room, a fifth as many visits again, for the short last ones of each mending.
const LEAST_VISIT_M3: f64 = 0.04;

/// The most a borrow pit's record can fall short by rounding alone when its bank took `took_m3`
/// from it, m³ as it lay in the ground.
///
/// Before `settle_borrow`, a visit's earth was rounded to 32 bits and added to the pit's total,
/// which was rounded again. Rounding to the nearest loses at most a 2^-24th part of what is
/// rounded, so `n` visits lose at most `2^-24 × (the earth of all + the sum of the n totals)`.
/// The totals rise from a visit's earth to `took_m3`; for visits of at least `v` there are at most
/// `took_m3 / v` of them and their totals add up to at most `took_m3 × (took_m3 / v + 1) / 2`.
/// That is 0.1 m³ of 355 and, at the largest bank (9,300 m³ over 233,000 visits), 65: all visits
/// must be alike for the roundings to add up so, and those people pay come nowhere near it.
fn roundings_m3(took_m3: f64) -> f64 {
    let last_place = f64::from(f32::EPSILON) / 2.0;
    last_place * took_m3 * (1.0 + (took_m3 / LEAST_VISIT_M3 + 1.0) / 2.0)
}

/// The ground bank `bank` should reserve, when `rect`, kept in a save, leaves its foot out by no
/// more than rounding to whole centimetres did before [`BankSegment::envelope`] allowed for it:
/// that envelope, at most a centimetre beyond `rect` on any side and nowhere inside it. `None` when
/// `rect` holds the bank, or misses it by more. `bank` must be whole ([`BankSegment::valid`]).
pub fn ground_mended_of_rounding(bank: &BankSegment, rect: crate::RectCm) -> Option<crate::RectCm> {
    if bank.inside_envelope(rect) {
        return None;
    }
    let whole = bank.envelope();
    let ends = |r: crate::RectCm| {
        let [x, y, w, h] = [r.x, r.y, r.w, r.h].map(i64::from);
        [-x, -y, x + w, y + h]
    };
    let by_a_rounding = ends(whole)
        .iter()
        .zip(ends(rect))
        .all(|(new, old)| (0..=1).contains(&(new - old)));
    (by_a_rounding && bank.inside_envelope(whole)).then_some(whole)
}

/// The earth borrow pit `pit` should say it gave, m³, when its record is short of what `bank`,
/// built as `work`, took by more than the land's check forgives but no more than the roundings of
/// its visits can add up to (`roundings_m3`). `None` when nothing is short, or more is.
pub fn borrow_mended_of_roundings(
    bank: &BankSegment,
    work: &Earthwork,
    pit: &Earthwork,
) -> Option<f32> {
    let took = (f64::from(work.cut_m3) + bank.refill_m3) / bank.compacted_per_bank;
    let rounded =
        !bank.supplied_by(work, pit) && took - f64::from(pit.cut_m3) <= roundings_m3(took);
    rounded.then(|| pit_record(bank, took))
}

/// How much more compacted earth than its pit gave the land's check forgives a bank, m³.
const FORGIVEN_M3: f64 = 1e-3;

/// The record, in 32 bits, of a pit that gave `took_m3` to `bank`: the nearest, but the next above
/// it where the nearest is short by near what the land's check forgives. That is from 16,000 m³
/// on, where 32 bits go by two litres and more: the largest bank, mended as it settles, has taken
/// twice that within some fifty years.
fn pit_record(bank: &BankSegment, took_m3: f64) -> f32 {
    let nearest = took_m3 as f32;
    if (took_m3 - f64::from(nearest)) * bank.compacted_per_bank > FORGIVEN_M3 / 2.0 {
        nearest.next_up()
    } else {
        nearest
    }
}

/// Sets borrow pit `pit`'s earth to what `bank`'s took of it, `placed_m3` laid as it was built and
/// its refill since, after a step has dug its share. The pit's earth is kept in 32 bits, and each
/// step's share was rounded into it: over the thousands of visits a bank takes, the roundings added
/// up to earth in the bank that no pit had given. A record further off than the land's check
/// forgives and one step rounds is no rounding, and is left for that check to find.
fn settle_borrow(pit: &mut Earthwork, bank: &BankSegment, placed_m3: f32) {
    let took = (f64::from(placed_m3) + bank.refill_m3) / bank.compacted_per_bank;
    // A step rounds twice at most, each time by less than the last place of the pit's earth; and
    // it may begin from a record as short as the check forgives, which an old save can hold.
    let rounding = FORGIVEN_M3 / bank.compacted_per_bank + 2.0 * f64::from(f32::EPSILON) * took;
    if (f64::from(pit.cut_m3) - took).abs() <= rounding {
        pit.cut_m3 = pit_record(bank, took);
    }
}

/// Place excavated earth in a bank. The caller supplies completed earth-moving work, as
/// `earth::dig_out` does for a pit; this physical operation does not award labour or choose it.
/// Returns the bank volume actually moved, capped by the unbuilt design.
pub fn place_from_borrow(
    bank: &BankSegment,
    works: &mut [Earthwork],
    map: &WorldMap,
    ground: &mut crate::earth::GroundDelta,
    bank_m3: f64,
) -> Result<f64, &'static str> {
    if !bank.valid(map) || !bank_m3.is_finite() || bank_m3 < 0.0 {
        return Err("invalid bank design or earth quantity");
    }
    let at = works
        .iter()
        .position(|w| w.id == bank.work && w.kind == EarthKind::Bank)
        .ok_or("bank earthwork missing")?;
    let pit = works
        .iter()
        .position(|w| w.id == bank.borrow && w.kind == EarthKind::Pit && w.deposit.is_none())
        .ok_or("bank borrow source missing")?;
    let before = works[at];
    let source = works[pit];
    let source_inside = source.rect.x >= 0
        && source.rect.y >= 0
        && source.rect.w > 0
        && source.rect.h > 0
        && f64::from(source.rect.x) + f64::from(source.rect.w)
            <= f64::from(map.width) * f64::from(map.cell_size_m) * 100.0
        && f64::from(source.rect.y) + f64::from(source.rect.h)
            <= f64::from(map.height) * f64::from(map.cell_size_m) * 100.0;
    if !bank.inside_envelope(before.rect)
        || !source_inside
        || !source.cut_m3.is_finite()
        || source.cut_m3 < 0.0
        || !before.cut_m3.is_finite()
        || before.cut_m3 < 0.0
        || !(0.0..=1.0).contains(&before.done)
    {
        return Err("invalid bank construction or borrow source");
    }

    let remaining = (bank.fill_m3() - f64::from(before.cut_m3)).max(0.0) / bank.compacted_per_bank;
    let moved = bank_m3.min(remaining);
    if moved <= 0.0 {
        return Ok(0.0);
    }
    let after_fill = (f64::from(before.cut_m3) + moved * bank.compacted_per_bank) as f32;
    // The step that lays the last of its earth finishes it, as a ditch's does: a fill kept in 32
    // bits can round just below the bank's, which left it at 0.99999994 done and never built.
    let after_done = if moved >= remaining - 1e-9 {
        1.0
    } else {
        (f64::from(after_fill) / bank.fill_m3()).min(1.0) as f32
    };
    let delta = f64::from(after_fill) - f64::from(before.cut_m3);
    let after = Earthwork {
        cut_m3: after_fill,
        done: after_done,
        ..before
    };
    for (state, sign) in [(before, -1.0), (after, 1.0)] {
        let samples = bank_samples(bank, bank.built_height_m(state.done), map);
        let total: f64 = samples.iter().map(|(_, v)| v).sum();
        if total <= 0.0 && state.cut_m3 > 0.0 {
            return Err("bank footprint has no fill storage");
        }
        for ((x, y), volume) in samples {
            ground.add(
                (
                    f64::from(x) * f64::from(map.cell_size_m) + 0.5,
                    f64::from(y) * f64::from(map.cell_size_m) + 0.5,
                ),
                sign * volume
                    * (f64::from(state.cut_m3) - bank.sediment_m3 + bank.refill_m3).max(0.0)
                    / total,
            );
        }
    }
    let dug = delta / bank.compacted_per_bank;
    crate::earth::dig_out(&mut works[pit], map, ground, dug);
    settle_borrow(&mut works[pit], bank, after_fill);
    works[at].cut_m3 = after_fill;
    works[at].done = after_done;
    Ok(dug)
}

/// Mend a finished bank (M6b slice BG; research 11-12 §4.1: refill, compact): lay up to
/// `refill_m3` of compacted earth, dug from its borrow pit, on its crest, which raises it back
/// toward its design height (making up what water wore off before what it settled), and dig out
/// and tamp again up to `rework_m3` of bank where water has seeped through it, which lowers its
/// damage by that share of the whole. Each is capped by what it needs. A breach stays open until
/// all it needs is done. The caller supplies completed work; this awards none. Returns the earth
/// dug from the pit and the bank reworked, m³.
pub fn mend(
    bank: &mut BankSegment,
    works: &mut [Earthwork],
    map: &WorldMap,
    ground: &mut crate::earth::GroundDelta,
    refill_m3: f64,
    rework_m3: f64,
) -> Result<(f64, f64), &'static str> {
    if !bank.valid(map) || !refill_m3.is_finite() || !rework_m3.is_finite() {
        return Err("invalid bank design or earth quantity");
    }
    let at = works
        .iter()
        .position(|w| w.id == bank.work && w.kind == EarthKind::Bank)
        .ok_or("bank earthwork missing")?;
    let pit = works
        .iter()
        .position(|w| w.id == bank.borrow && w.kind == EarthKind::Pit && w.deposit.is_none())
        .ok_or("bank borrow source missing")?;
    if works[at].done < 1.0 {
        return Err("a bank is mended only once it is built");
    }
    let (want_fill, want_rework) = bank.mend_need(&works[at]);
    let fill = refill_m3.clamp(0.0, want_fill);
    let mut dug = 0.0;
    if fill > 0.0 {
        let samples = bank_samples(bank, bank.built_height_m(1.0), map);
        let total: f64 = samples.iter().map(|(_, v)| v).sum();
        if total <= 0.0 {
            return Err("bank footprint has no fill storage");
        }
        for ((x, y), volume) in samples {
            ground.add(
                (
                    f64::from(x) * f64::from(map.cell_size_m) + 0.5,
                    f64::from(y) * f64::from(map.cell_size_m) + 0.5,
                ),
                volume * fill / total,
            );
        }
        dug = fill / bank.compacted_per_bank;
        crate::earth::dig_out(&mut works[pit], map, ground, dug);
        let from = bank.crest_m(1.0);
        let mut rise = (bank.rise_to(from, fill) - from).max(0.0);
        let worn = rise.min(bank.erosion_m);
        bank.erosion_m -= worn;
        rise -= worn;
        bank.settlement_m = (bank.settlement_m - rise).max(0.0);
        bank.refill_m3 += fill;
        let placed = works[at].cut_m3;
        settle_borrow(&mut works[pit], bank, placed);
    }
    let rework = rework_m3.clamp(0.0, want_rework);
    if rework > 0.0 {
        bank.piping = (bank.piping - rework / bank.fill_m3().max(1e-9)).max(0.0);
    }
    if bank.breached {
        let (fill_left, rework_left) = bank.mend_need(&works[at]);
        bank.breached = fill_left > 1e-6 || rework_left > 1e-6;
    }
    Ok((dug, rework))
}

/// Rebuild a bank's cell-average ground from its linear design and placed volume.
/// Borrow pits are replayed separately through `earth::replay`.
pub fn replay(
    bank: &BankSegment,
    work: &Earthwork,
    map: &WorldMap,
    ground: &mut crate::earth::GroundDelta,
) {
    let samples = bank_samples(bank, bank.built_height_m(work.done), map);
    let total: f64 = samples.iter().map(|(_, v)| v).sum();
    if total <= 0.0 {
        return;
    }
    for ((x, y), volume) in samples {
        ground.add(
            (
                f64::from(x) * f64::from(map.cell_size_m) + 0.5,
                f64::from(y) * f64::from(map.cell_size_m) + 0.5,
            ),
            volume * (f64::from(work.cut_m3) - bank.sediment_m3 + bank.refill_m3).max(0.0) / total,
        );
    }
}

fn bank_samples(bank: &BankSegment, height: f64, map: &WorldMap) -> Vec<((u32, u32), f64)> {
    let reach = bank.crest_width_m / 2.0 + bank.side_run * height;
    let step = crate::earth::SAMPLE_M;
    let (x0, x1) = (
        (bank.a[0].min(bank.b[0]) - reach).max(0.0),
        (bank.a[0].max(bank.b[0]) + reach).min(f64::from(map.width) * f64::from(map.cell_size_m)),
    );
    let (y0, y1) = (
        (bank.a[1].min(bank.b[1]) - reach).max(0.0),
        (bank.a[1].max(bank.b[1]) + reach).min(f64::from(map.height) * f64::from(map.cell_size_m)),
    );
    let dx = bank.b[0] - bank.a[0];
    let dy = bank.b[1] - bank.a[1];
    let length2 = dx * dx + dy * dy;
    let mut out = Vec::new();
    for iy in 0..((y1 - y0) / step).ceil() as u32 {
        for ix in 0..((x1 - x0) / step).ceil() as u32 {
            let x = x0 + (f64::from(ix) + 0.5) * step;
            let y = y0 + (f64::from(iy) + 0.5) * step;
            let along = ((x - bank.a[0]) * dx + (y - bank.a[1]) * dy) / length2;
            if !(0.0..=1.0).contains(&along) || x >= x1 || y >= y1 {
                continue;
            }
            let distance = ((x - bank.a[0]) * dy - (y - bank.a[1]) * dx).abs() / length2.sqrt();
            let fill =
                (height - (distance - bank.crest_width_m / 2.0).max(0.0) / bank.side_run).max(0.0);
            if fill > 0.0 {
                out.push((
                    (
                        (x / f64::from(map.cell_size_m)) as u32,
                        (y / f64::from(map.cell_size_m)) as u32,
                    ),
                    fill * step * step,
                ));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        RectCm,
        earth::{EARTH_VERSION, GroundDelta},
    };
    use civ_core::SimTime;

    /// A bank from `a` to `b` reaching 3.5 m each side of its line (a 1 m crest, sides of 2 on 1,
    /// 1.5 m high).
    fn bank_line(a: [f64; 2], b: [f64; 2]) -> BankSegment {
        let id = |n| PermanentId::from_raw(n).expect("id");
        BankSegment {
            work: id(1),
            borrow: id(2),
            a,
            b,
            height_m: 1.5,
            crest_width_m: 1.0,
            side_run: 2.0,
            compacted_per_bank: 0.9,
            settlement_m: 0.0,
            erosion_m: 0.0,
            breached: false,
            sediment_m3: 0.0,
            piping: 0.0,
            refill_m3: 0.0,
        }
    }

    /// The rectangle from `(x0, y0)` to `(x1, y1)`, metres.
    fn rect_m(x0: f64, y0: f64, x1: f64, y1: f64) -> RectCm {
        let cm = |v: f64| (v * 100.0).round() as i32;
        RectCm {
            x: cm(x0),
            y: cm(y0),
            w: cm(x1) - cm(x0),
            h: cm(y1) - cm(y0),
        }
    }

    #[test]
    fn a_banks_footprint_is_its_trapezoid_seen_from_above_not_its_envelope() {
        // Along the grid: the foot reaches 3.5 m each side of the line x = 10.
        let straight = bank_line([10.0, 10.0], [10.0, 30.0]);
        let beside = rect_m(14.0, 15.0, 16.0, 17.0);
        assert!(
            !straight.footprint_near(&beside, 0.0),
            "0.5 m clear of its foot"
        );
        assert!(
            straight.footprint_near(&beside, 1.0),
            "within a metre of it"
        );
        assert!(straight.footprint_near(&rect_m(12.0, 15.0, 16.0, 17.0), 0.0));

        // Across the grid, from (20, 20) to (40, 40): the ground beside its foot lies within its
        // envelope, which is no test of it.
        let across = bank_line([20.0, 20.0], [40.0, 40.0]);
        let beside = rect_m(35.0, 21.0, 38.0, 24.0);
        assert!(beside.near(&across.envelope(), 0), "within the envelope");
        // Its nearest corner, (35, 24), lies 11/√2 = 7.78 m from the line, 4.28 m from the foot.
        assert!(!across.footprint_near(&beside, 0.0));
        assert!(!across.footprint_near(&beside, 4.0));
        assert!(across.footprint_near(&beside, 4.5));
        assert!(
            across.footprint_near(&rect_m(29.0, 29.0, 31.0, 31.0), 0.0),
            "on its line"
        );
        // Past its end, 1.53 m clear of the foot's extent along x but 5.66 m along its line.
        let past = rect_m(44.0, 44.0, 46.0, 46.0);
        assert!(!across.footprint_near(&past, 3.0));
        assert!(across.footprint_near(&past, 6.0));
        // Beyond its westmost corner, (17.53, 22.47): clear along x alone, though its line and
        // its sides would not tell it apart.
        assert!(!across.footprint_near(&rect_m(16.0, 21.5, 17.4, 23.5), 0.0));
        assert!(across.footprint_near(&rect_m(16.0, 21.5, 17.6, 23.5), 0.0));
    }

    #[test]
    fn a_banks_own_ground_holds_it_wherever_it_stands() {
        // Along the grid, with its foot on a whole centimetre: 12.0 m and 0.4 m high reaches
        // 13.3 m, which rounded to a rectangle ending a hair short of it.
        for k in 120..520 {
            let x = f64::from(k) / 10.0;
            for height_m in [0.3, 0.35, 0.4, 0.5, 0.75, 1.0] {
                for (a, b) in [([x, 16.0], [x, 40.0]), ([16.0, x], [40.0, x])] {
                    let bank = BankSegment {
                        height_m,
                        ..bank_line(a, b)
                    };
                    let ground = bank.envelope();
                    assert!(
                        bank.inside_envelope(ground),
                        "{height_m} m high from {a:?} to {b:?}: {ground:?}"
                    );
                    // No wider than it must be.
                    let across = (1.0 + 4.0 * height_m) * 100.0;
                    assert!(
                        f64::from(ground.w.min(ground.h)) <= across + 2.5,
                        "{ground:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_bank_laid_and_mended_a_visit_at_a_time_holds_only_earth_its_pit_gave() {
        // 320 m³ laid 0.11 m³ dug at a time, over 3,200 visits: each rounded into the pit's 32
        // bits, they left eight litres in the bank that no pit had given, and the land's check
        // refused it from then on.
        let map = crate::tests::map();
        let mut bank = BankSegment {
            height_m: 2.0,
            ..bank_line([24.0, 16.0], [24.0, 48.0])
        };
        let id = |n| PermanentId::from_raw(n).expect("id");
        let work = |n, kind, rect| Earthwork {
            id: id(n),
            kind,
            rect,
            level_cm: 0,
            side_run_cm: 200,
            plot: None,
            deposit: None,
            heap: None,
            household: id(3),
            cut_m3: 0.0,
            done: 0.0,
            version: EARTH_VERSION,
            begun: SimTime::ZERO,
        };
        let mut works = [
            work(1, EarthKind::Bank, bank.envelope()),
            work(2, EarthKind::Pit, rect_m(34.0, 16.0, 53.0, 35.0)),
        ];
        let mut ground = GroundDelta::new(map.width, map.height, map.cell_size_m);
        let short = |bank: &BankSegment, works: &[Earthwork]| {
            f64::from(works[0].cut_m3) + bank.refill_m3
                - f64::from(works[1].cut_m3) * bank.compacted_per_bank
        };
        let mut visits = 0;
        while works[0].done < 1.0 {
            place_from_borrow(&bank, &mut works, &map, &mut ground, 0.11).expect("lays it");
            visits += 1;
            assert!(visits < 4_000, "never built: {:?}", works[0]);
            assert!(
                short(&bank, &works).abs() < 1e-4,
                "{} m³ from nowhere after {visits} visits",
                short(&bank, &works)
            );
        }
        assert!(visits > 3_000, "{visits}");
        // And mended so, year after year, as it settles.
        for _ in 0..10 {
            bank.settlement_m = 0.1;
            for _ in 0..50 {
                mend(&mut bank, &mut works, &map, &mut ground, 0.11, 0.0).expect("mends it");
            }
        }
        assert!(bank.refill_m3 > 50.0, "{}", bank.refill_m3);
        assert!(
            short(&bank, &works).abs() < 1e-4,
            "{}",
            short(&bank, &works)
        );
    }

    #[test]
    fn no_visits_alike_or_not_round_a_pit_further_off_than_is_forgiven() {
        // As visits were reckoned before `settle_borrow`: each one's earth rounded to 32 bits and
        // added to a total of 32 bits, up to the most the largest bank takes.
        let mut worst = 0.0_f64;
        for visit_m3 in [
            LEAST_VISIT_M3,
            0.0427,
            0.048,
            0.0503,
            0.0611,
            0.1,
            0.11,
            0.37,
        ] {
            for spread in [0.0, 0.5] {
                let (mut took, mut dug, mut n) = (0.0_f64, 0.0_f32, 0_u32);
                while took < 9_400.0 {
                    n += 1;
                    let m3 = visit_m3 * (1.0 + spread * f64::from(n * 7 % 11));
                    took += m3;
                    dug += m3 as f32;
                    let short = took - f64::from(dug);
                    let most = roundings_m3(took);
                    assert!(
                        short <= most,
                        "{short} of {took} by {visit_m3} m³, over {most}"
                    );
                    worst = worst.max(short / most);
                }
            }
        }
        // And the bound is no idle one: visits all alike come within a few times of it.
        assert!(worst > 0.2, "{worst}");
        assert!((0.09..0.10).contains(&roundings_m3(355.0)));
        assert!(roundings_m3(9_333.0) < 66.0);
    }

    #[test]
    fn a_bank_the_check_passes_is_passed_after_every_visit_that_follows() {
        let map = crate::tests::map();
        let id = |n| PermanentId::from_raw(n).expect("id");
        let work = |n, kind, rect, cut_m3, done| Earthwork {
            id: id(n),
            kind,
            rect,
            level_cm: 0,
            side_run_cm: 200,
            plot: None,
            deposit: None,
            heap: None,
            household: id(3),
            cut_m3,
            done,
            version: EARTH_VERSION,
            begun: SimTime::ZERO,
        };
        let pit = |cut_m3| {
            work(
                2,
                EarthKind::Pit,
                rect_m(34.0, 16.0, 53.0, 35.0),
                cut_m3,
                0.0,
            )
        };
        let mut ground = GroundDelta::new(map.width, map.height, map.cell_size_m);

        // An old save's, half built, its pit short by all but the last of what is forgiven.
        let bank = BankSegment {
            height_m: 2.0,
            ..bank_line([24.0, 16.0], [24.0, 48.0])
        };
        let half = (bank.fill_m3() / 2.0) as f32;
        let short = 1.09e-3;
        let dug = (f64::from(half) / bank.compacted_per_bank - short) as f32;
        for visit_m3 in [0.1, 0.11, 0.12, 0.13, 0.14] {
            let mut works = [
                work(1, EarthKind::Bank, bank.envelope(), half, 0.5),
                pit(dug),
            ];
            assert!(bank.supplied_by(&works[0], &works[1]), "sound at first");
            while works[0].done < 1.0 {
                place_from_borrow(&bank, &mut works, &map, &mut ground, visit_m3).expect("lays it");
                assert!(
                    bank.supplied_by(&works[0], &works[1]),
                    "{visit_m3}: {works:?}"
                );
            }
        }

        // And one mended for generations, until 32 bits no longer tell four litres.
        let laid = work(
            1,
            EarthKind::Bank,
            bank.envelope(),
            bank.fill_m3() as f32,
            1.0,
        );
        let mut old = BankSegment {
            refill_m3: 36_000.0,
            ..bank
        };
        let took = |b: &BankSegment| (f64::from(laid.cut_m3) + b.refill_m3) / b.compacted_per_bank;
        let mut works = [laid, pit(pit_record(&old, took(&old)))];
        for _ in 0..500 {
            old.settlement_m = 0.1;
            mend(&mut old, &mut works, &map, &mut ground, 0.0937, 0.0).expect("mends it");
            assert!(old.supplied_by(&works[0], &works[1]), "{works:?}");
        }
        assert!(old.refill_m3 > 36_040.0);

        // Short by its visits' roundings, such a pit is set right so that the check passes it.
        for n in 0..500 {
            let old = BankSegment {
                refill_m3: 36_000.0 + f64::from(n) * 0.0937,
                ..bank
            };
            let short = pit((took(&old) - 0.5) as f32);
            let mended = borrow_mended_of_roundings(&old, &laid, &short).expect("is set right");
            assert!(old.supplied_by(&laid, &pit(mended)), "{n}: {mended}");
        }
    }

    #[test]
    fn a_pit_far_from_what_its_bank_took_is_not_set_right() {
        // Only a rounding is: earth truly missing is left for the land's check to find.
        let map = crate::tests::map();
        let bank = bank_line([24.0, 16.0], [24.0, 40.0]);
        let id = |n| PermanentId::from_raw(n).expect("id");
        let work = |n, kind, rect| Earthwork {
            id: id(n),
            kind,
            rect,
            level_cm: 0,
            side_run_cm: 200,
            plot: None,
            deposit: None,
            heap: None,
            household: id(3),
            cut_m3: 0.0,
            done: 0.0,
            version: EARTH_VERSION,
            begun: SimTime::ZERO,
        };
        let mut works = [
            work(1, EarthKind::Bank, bank.envelope()),
            work(2, EarthKind::Pit, rect_m(34.0, 16.0, 44.0, 40.0)),
        ];
        let mut ground = GroundDelta::new(map.width, map.height, map.cell_size_m);
        place_from_borrow(&bank, &mut works, &map, &mut ground, 80.0).expect("lays it");
        works[1].cut_m3 -= 1.0;
        place_from_borrow(&bank, &mut works, &map, &mut ground, 10.0).expect("lays it");
        assert!((works[1].cut_m3 - 89.0).abs() < 1e-3, "{}", works[1].cut_m3);
    }

    #[test]
    fn a_bank_short_of_a_sliver_of_its_earth_is_not_yet_built() {
        // Only the step that lays the last of its earth finishes it: one leaving a little undone
        // leaves it a little undone.
        let map = crate::tests::map();
        let bank = bank_line([24.0, 16.0], [24.0, 40.4]);
        let id = |n| PermanentId::from_raw(n).expect("id");
        let work = |n, kind, rect| Earthwork {
            id: id(n),
            kind,
            rect,
            level_cm: 0,
            side_run_cm: 200,
            plot: None,
            deposit: None,
            heap: None,
            household: id(3),
            cut_m3: 0.0,
            done: 0.0,
            version: EARTH_VERSION,
            begun: SimTime::ZERO,
        };
        let mut works = [
            work(1, EarthKind::Bank, rect_m(17.0, 16.0, 31.0, 41.0)),
            work(2, EarthKind::Pit, rect_m(34.0, 16.0, 44.0, 41.0)),
        ];
        let mut ground = GroundDelta::new(map.width, map.height, map.cell_size_m);
        let all = bank.fill_m3() / bank.compacted_per_bank;
        let dug =
            place_from_borrow(&bank, &mut works, &map, &mut ground, all - 0.05).expect("lays it");
        assert!((dug - (all - 0.05)).abs() < 1e-3, "{dug}");
        assert!(
            works[0].done < 1.0,
            "{} done with 0.05 m³ to lay",
            works[0].done
        );
        assert!(works[0].done > 0.99, "{}", works[0].done);
        let last = place_from_borrow(&bank, &mut works, &map, &mut ground, 10.0).expect("lays it");
        assert!(last > 0.0 && last < 0.1, "{last}");
        assert_eq!(works[0].done, 1.0, "the last of it laid, the bank is built");
    }

    #[test]
    fn a_bank_given_all_its_earth_is_done_whatever_its_fill_rounds_to() {
        // 24.4 m of bank holds 146.4 m³, which a 32-bit fill rounds below: its share done read
        // 0.99999994, so a bank given all its earth (or twice its labour) never counted as built.
        let map = crate::tests::map();
        let id = |n| PermanentId::from_raw(n).expect("id");
        let bank = BankSegment {
            work: id(1),
            borrow: id(2),
            a: [24.0, 16.0],
            b: [24.0, 40.4],
            height_m: 1.5,
            crest_width_m: 1.0,
            side_run: 2.0,
            compacted_per_bank: 0.9,
            settlement_m: 0.0,
            erosion_m: 0.0,
            breached: false,
            sediment_m3: 0.0,
            piping: 0.0,
            refill_m3: 0.0,
        };
        let work = |n, kind, rect| Earthwork {
            id: id(n),
            kind,
            rect,
            level_cm: 0,
            side_run_cm: 200,
            plot: None,
            deposit: None,
            heap: None,
            household: id(3),
            cut_m3: 0.0,
            done: 0.0,
            version: EARTH_VERSION,
            begun: SimTime::ZERO,
        };
        let mut works = [
            work(
                1,
                EarthKind::Bank,
                RectCm {
                    x: 1700,
                    y: 1600,
                    w: 1400,
                    h: 2500,
                },
            ),
            work(
                2,
                EarthKind::Pit,
                RectCm {
                    x: 3400,
                    y: 1600,
                    w: 1000,
                    h: 2500,
                },
            ),
        ];
        let mut ground = GroundDelta::new(map.width, map.height, map.cell_size_m);
        assert!(place_from_borrow(&bank, &mut works, &map, &mut ground, 1000.0).is_ok());
        assert_eq!(works[0].done, 1.0, "all its earth laid, the bank is built");
        assert_eq!(
            place_from_borrow(&bank, &mut works, &map, &mut ground, 10.0),
            Ok(0.0),
            "a built bank takes no more"
        );
    }

    #[test]
    fn construction_moves_borrow_earth_and_raises_a_trapezoid_without_free_fill() {
        let map = crate::tests::map();
        let id = |n| PermanentId::from_raw(n).expect("id");
        let bank = BankSegment {
            work: id(1),
            borrow: id(2),
            a: [24.0, 16.0],
            b: [24.0, 40.0],
            height_m: 1.5,
            crest_width_m: 1.0,
            side_run: 2.0,
            compacted_per_bank: 0.9,
            settlement_m: 0.0,
            erosion_m: 0.0,
            breached: false,
            sediment_m3: 0.0,
            piping: 0.0,
            refill_m3: 0.0,
        };
        let work = |n, kind, rect| Earthwork {
            id: id(n),
            kind,
            rect,
            level_cm: 0,
            side_run_cm: 200,
            plot: None,
            deposit: None,
            heap: None,
            household: id(3),
            cut_m3: 0.0,
            done: 0.0,
            version: EARTH_VERSION,
            begun: SimTime::ZERO,
        };
        let mut works = [
            work(
                1,
                EarthKind::Bank,
                RectCm {
                    x: 1700,
                    y: 1600,
                    w: 1400,
                    h: 2400,
                },
            ),
            work(
                2,
                EarthKind::Pit,
                RectCm {
                    x: 3400,
                    y: 1600,
                    w: 1000,
                    h: 2400,
                },
            ),
        ];
        let mut ground = GroundDelta::new(map.width, map.height, map.cell_size_m);
        assert!((bank.fill_m3() - 144.0).abs() < 1e-9);
        assert!((bank.borrow_m3() - 160.0).abs() < 1e-9);
        assert_eq!(
            place_from_borrow(&bank, &mut works, &map, &mut ground, 80.0),
            Ok(80.0)
        );
        assert!((f64::from(works[0].done) - 0.5).abs() < 1e-6);
        assert!(bank.built_height_m(works[0].done) > 0.75);
        assert_eq!(
            place_from_borrow(&bank, &mut works, &map, &mut ground, 1000.0),
            Ok(80.0)
        );
        assert_eq!(works[0].done, 1.0);
        assert!((works[1].cut_m3 - 160.0).abs() < 1e-4);
        // Apparent ground volume shrinks under compaction; dry soil mass is conserved.
        assert!((ground.net_m3() + 16.0).abs() < 0.001);
        let changes = ground_changes(&[bank], &works, &map, &ground);
        let area = f64::from(map.cell_size_m).powi(2);
        assert!(
            (changes
                .iter()
                .map(|(_, h)| f64::from(*h) * area)
                .sum::<f64>()
                - ground.net_m3())
            .abs()
                < 0.001
        );
        assert!(changes.iter().any(|(_, h)| *h < 0.0));
        assert!(changes.iter().any(|(_, h)| *h > 0.0));
        let breached = BankSegment {
            breached: true,
            ..bank
        };
        assert_eq!(changes, ground_changes(&[breached], &works, &map, &ground));
        // Controlled overflow: duration increases damage; neither dry nor sub-crest water wears it.
        let mut eroding = bank;
        let floodplain = civ_world::hydraulics::WorldFloodplain {
            cell_hand: vec![0.0; map.cell_count()],
            ..Default::default()
        };
        let hands = &floodplain.cell_hand;
        let dry = vec![0.0; map.cell_count()];
        let prior = BankParams {
            erosion_per_head_day: 0.02,
            piping_per_head_day: 0.0,
            ..BankParams::default()
        };
        assert!(!overtop_day(
            &mut eroding,
            &works[0],
            &map,
            &floodplain,
            &dry,
            prior,
            &mut ground
        ));
        let low: Vec<_> = (0..map.cell_count())
            .map(|c| (0.5 - ground.at(c)).max(0.0))
            .collect();
        assert!(!overtop_day(
            &mut eroding,
            &works[0],
            &map,
            &floodplain,
            &low,
            prior,
            &mut ground
        ));
        let overflow: Vec<_> = (0..map.cell_count())
            .map(|c| (2.0 - ground.at(c)).max(0.0))
            .collect();
        assert!(overtop_day(
            &mut eroding,
            &works[0],
            &map,
            &floodplain,
            &overflow,
            prior,
            &mut ground
        ));
        let first = eroding.erosion_m;
        let first_soil = eroding.sediment_m3;
        assert!(first > 0.0 && first_soil > 0.0 && !eroding.breached);
        assert!((ground.net_m3() + eroding.sediment_m3 + 16.0).abs() < 0.001);
        let overflow: Vec<_> = (0..map.cell_count())
            .map(|c| (2.0 - ground.at(c)).max(0.0))
            .collect();
        assert!(overtop_day(
            &mut eroding,
            &works[0],
            &map,
            &floodplain,
            &overflow,
            prior,
            &mut ground
        ));
        assert!(eroding.erosion_m > first && eroding.sediment_m3 > first_soil);
        let mut rebuilt = GroundDelta::new(map.width, map.height, map.cell_size_m);
        crate::earth::replay(&works[1], &map, &mut rebuilt);
        replay(&eroding, &works[0], &map, &mut rebuilt);
        for c in 0..map.cell_count() {
            assert!((rebuilt.at(c) - ground.at(c)).abs() < 1e-4);
        }
        let huge: Vec<_> = (0..map.cell_count())
            .map(|c| (100.0 - ground.at(c)).max(0.0))
            .collect();
        assert!(overtop_day(
            &mut eroding,
            &works[0],
            &map,
            &floodplain,
            &huge,
            prior,
            &mut ground
        ));
        assert!(eroding.breached);
        assert!(eroding.barriers(&map, &works, hands).is_empty());
        assert!((ground.net_m3() + eroding.sediment_m3 + 16.0).abs() < 0.001);

        let before = ground.clone();
        assert_eq!(
            place_from_borrow(&bank, &mut works, &map, &mut ground, 1.0),
            Ok(0.0)
        );
        assert_eq!(ground, before);
        assert!(place_from_borrow(&bank, &mut works, &map, &mut ground, f64::NAN).is_err());

        // Seepage: water held below the crest on one side adds damage by its head; none without
        // a head; at a damage of 1 the bank gives way though its crest was never reached.
        let mut seeping = bank;
        works[0].done = 1.0;
        let level = GroundDelta::new(map.width, map.height, map.cell_size_m);
        let piping = BankParams {
            piping_per_head_day: 0.25,
            ..BankParams::default()
        };
        assert!(!pipe_day(
            &mut seeping,
            &works[0],
            &map,
            &floodplain,
            &dry,
            piping,
            &level
        ));
        let edges = seeping.barriers(&map, &works[..1], hands);
        assert!(!edges.is_empty());
        let mut one_side = vec![0.0_f32; map.cell_count()];
        for e in &edges {
            one_side[e.a.min(e.b) as usize] = 0.8;
        }
        assert!(pipe_day(
            &mut seeping,
            &works[0],
            &map,
            &floodplain,
            &one_side,
            piping,
            &level
        ));
        let first = seeping.piping;
        assert!(first > 0.0 && first < 1.0 && !seeping.breached);
        // The same water on both sides holds no head.
        let mut level_water = seeping;
        let both = vec![0.8_f32; map.cell_count()];
        assert!(!pipe_day(
            &mut level_water,
            &works[0],
            &map,
            &floodplain,
            &both,
            piping,
            &level
        ));
        assert_eq!(level_water.piping, first);
        for _ in 0..20 {
            pipe_day(
                &mut seeping,
                &works[0],
                &map,
                &floodplain,
                &one_side,
                piping,
                &level,
            );
        }
        assert_eq!(seeping.piping, 1.0);
        assert!(seeping.breached);
        assert!(seeping.barriers(&map, &works[..1], hands).is_empty());

        // Settling: the crest sinks toward its share of the built height and never rises.
        let mut settling = bank;
        let params = BankParams::default();
        let mut last = 0.0;
        for _ in 0..(3 * 365) {
            assert!(settle_day(&mut settling, &works[0], params));
            assert!(settling.settlement_m > last);
            last = settling.settlement_m;
        }
        let target = params.settle_share * bank.built_height_m(1.0);
        assert!(last < target && last > 0.9 * target);
        let unbuilt = Earthwork {
            done: 0.0,
            ..works[0]
        };
        assert!(!settle_day(&mut settling, &unbuilt, params));

        // Mending: a worn, settled and seeping bank is made up with earth from its pit and
        // tamped again, what it wore first; mass moves from the pit to the bank.
        let mut worn = BankSegment {
            erosion_m: 0.2,
            settlement_m: 0.05,
            piping: 0.4,
            ..bank
        };
        let (fill_need, rework_need) = worn.mend_need(&works[0]);
        assert!(fill_need > 0.0 && (fill_need - worn.band_m3(1.25, 1.5)).abs() < 1e-9);
        assert!((rework_need - 0.4 * worn.fill_m3()).abs() < 1e-9);
        let mut mended = ground.clone();
        let pit_before = f64::from(works[1].cut_m3);
        let (dug, reworked) = mend(
            &mut worn,
            &mut works,
            &map,
            &mut mended,
            fill_need / 2.0,
            rework_need / 2.0,
        )
        .expect("mends");
        assert!((dug - fill_need / 2.0 / 0.9).abs() < 1e-9);
        assert!((reworked - rework_need / 2.0).abs() < 1e-9);
        assert!((f64::from(works[1].cut_m3) - pit_before - dug).abs() < 1e-3);
        assert!((mended.net_m3() - ground.net_m3() - (fill_need / 2.0 - dug)).abs() < 1e-3);
        assert!(worn.erosion_m > 0.0 && worn.erosion_m < 0.2 && worn.settlement_m == 0.05);
        assert!((worn.piping - 0.2).abs() < 1e-9);
        assert!((worn.refill_m3 - fill_need / 2.0).abs() < 1e-9);
        mend(&mut worn, &mut works, &map, &mut mended, 1e9, 1e9).expect("mends");
        assert!(
            (worn.crest_m(1.0) - 1.5).abs() < 1e-6,
            "{}",
            worn.crest_m(1.0)
        );
        assert!(worn.erosion_m == 0.0 && worn.settlement_m < 1e-6 && worn.piping == 0.0);
        assert!((worn.refill_m3 - fill_need).abs() < 1e-6);
        assert_eq!(worn.mend_need(&works[0]), (0.0, 0.0));
        // A breach stays open until all it needs is done.
        let mut broken = BankSegment {
            piping: 1.0,
            breached: true,
            ..bank
        };
        let need = broken.mend_need(&works[0]).1;
        mend(&mut broken, &mut works, &map, &mut mended, 0.0, need / 2.0).expect("mends");
        assert!(broken.breached);
        mend(&mut broken, &mut works, &map, &mut mended, 0.0, need).expect("mends");
        assert!(!broken.breached && broken.piping == 0.0);
        assert!(!broken.barriers(&map, &works[..1], hands).is_empty());
        // Nothing is mended before it is built.
        works[0].done = 0.5;
        assert!(mend(&mut broken, &mut works, &map, &mut mended, 1.0, 1.0).is_err());
        assert_eq!(broken.mend_need(&works[0]), (0.0, 0.0));
    }
}
