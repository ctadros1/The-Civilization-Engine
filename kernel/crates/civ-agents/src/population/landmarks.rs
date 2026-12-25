//! Lower bounds for route searches over the ground people have walked (research 01-08 §2A,
//! "ALT"), laid on the fastest ground there can be ([`NavGrid::fastest_ground`]) and so laid
//! again only when the paths are surveyed or a deck opens or falls, never for a flood, a fence
//! or a gate (live-scale slice L05a).

use std::sync::Arc;

use civ_core::laps;
use civ_land::paths::CellBox;
use civ_world::nav::Landmarks;

use super::{Ctx, Population};

/// Cells beyond the ground people have walked that route searches are bounded by landmarks
/// over ([`civ_world::nav::NavGrid::landmarks`]): half a wear tile, 256 m on 8 m cells.
const LANDMARK_MARGIN_CELLS: usize = 32;

/// What landmarks are worked out from, and nothing else: two worlds alike in it (one saved and
/// loaded, one that lived on) have the same landmarks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct LaidOn {
    /// The paths survey ([`civ_land::paths::Wear::rev`]).
    survey: u32,
    /// The fastest ground, every open deck in it ([`civ_world::nav::NavGrid::fastest_revision`]).
    /// Read from the walking grid the searches walk, which still holds a deck that fell a moment
    /// ago within the same event.
    fastest: u64,
}

impl LaidOn {
    fn now(ctx: &Ctx) -> LaidOn {
        LaidOn {
            survey: ctx.land.wear.rev(),
            fastest: ctx.nav.fastest_revision(),
        }
    }
}

/// Landmarks by region of walked ground: the regions as last surveyed (each with its margin; one,
/// the walked area, since M10a slice DO), and each region's landmarks once a search has asked for
/// them. Derived.
#[derive(Debug)]
pub(super) struct RegionLandmarks {
    laid_on: LaidOn,
    regions: Vec<CellBox>,
    built: Vec<Option<Arc<Landmarks>>>,
    /// Where debug checks are on, a digest of all that walking read as they were laid
    /// ([`walked_on`]).
    walked_on: Option<u64>,
}

/// The survey and the fastest ground landmarks were laid on, and each region's landmarks
/// ([`Population::landmarks_for_tests`]).
type LaidForTests = ((u32, u64), Vec<Option<Arc<Landmarks>>>);

/// The region of `regions` that `to` lies in.
fn region_of(regions: &[CellBox], width: usize, to: usize) -> Option<usize> {
    let (x, y) = (to % width, to / width);
    regions
        .iter()
        .position(|&((x0, y0), (x1, y1))| (x0..=x1).contains(&x) && (y0..=y1).contains(&y))
}

/// A digest of the fastest ground, heights and trails, everything a landmark's times add up.
fn walked_on(ctx: &Ctx) -> u64 {
    let wear = &ctx.land.wear;
    ctx.nav
        .fastest_ground()
        .tile_digests(civ_land::paths::TILE as usize, &ctx.map.elevation, &|c| {
            wear.factor(c)
        })
        .into_iter()
        .fold(0, |h, d| (h ^ d).wrapping_mul(0x0100_0000_01b3))
}

impl RegionLandmarks {
    /// Bytes they hold ([`civ_core::heap`]).
    pub(super) fn heap_bytes(&self) -> usize {
        self.built.iter().flatten().map(|l| l.heap_bytes()).sum()
    }
}

impl Population {
    /// Lets go of landmarks laid on another survey or on other fastest ground.
    ///
    /// Panics where debug checks are on if something they add up has changed that their key does
    /// not tell: a way that got quicker between surveys would make them too high, and searches
    /// would then find slower routes and say nothing.
    pub(super) fn drop_old_landmarks(&mut self, ctx: &Ctx) {
        let Some(kept) = &self.landmarks else {
            return;
        };
        if kept.laid_on != LaidOn::now(ctx) {
            self.landmarks = None;
        } else if let Some(then) = kept.walked_on {
            assert_eq!(
                then,
                walked_on(ctx),
                "the ground, heights or trails landmarks were laid on changed under the same \
                 survey and decks"
            );
        }
    }

    /// The landmarks that bound a search to the cell `to`, laid now if none are; none where
    /// nobody has walked near it.
    pub(super) fn landmarks_to(&mut self, ctx: &Ctx, to: usize) -> Option<Arc<Landmarks>> {
        let laid_on = LaidOn::now(ctx);
        if self
            .landmarks
            .as_ref()
            .is_some_and(|l| l.laid_on != laid_on)
        {
            self.landmarks = None;
        }
        let wear = &ctx.land.wear;
        // One region round all walked ground: landmarks per settlement's ground (ADR-0028 §4)
        // left walks between settlements unbounded and were slower (M10a slice DO, measured), so
        // the regions are the one walked area.
        let kept = self.landmarks.get_or_insert_with(|| {
            let m = LANDMARK_MARGIN_CELLS;
            let regions: Vec<CellBox> = wear
                .walked_area()
                .into_iter()
                .map(|((x0, y0), (x1, y1))| {
                    (
                        (x0.saturating_sub(m), y0.saturating_sub(m)),
                        (x1 + m, y1 + m),
                    )
                })
                .collect();
            RegionLandmarks {
                laid_on,
                built: vec![None; regions.len()],
                regions,
                walked_on: None,
            }
        });
        let k = region_of(&kept.regions, ctx.map.width as usize, to)?;
        if kept.built[k].is_none() {
            kept.walked_on = cfg!(debug_assertions).then(|| walked_on(ctx));
            let _laying = laps::within("ways: landmarks laid");
            kept.built[k] = Some(Arc::new(ctx.nav.fastest_ground().landmarks(
                &ctx.map.elevation,
                &|c| wear.factor(c),
                kept.regions[k],
            )));
        }
        kept.built[k].clone()
    }

    /// [`Population::landmarks_to`], if they are laid already.
    pub(super) fn landmarks_laid_to(&self, ctx: &Ctx, to: usize) -> Option<&Landmarks> {
        let kept = self
            .landmarks
            .as_ref()
            .filter(|l| l.laid_on == LaidOn::now(ctx))?;
        let k = region_of(&kept.regions, ctx.map.width as usize, to)?;
        kept.built[k].as_deref()
    }

    /// The landmarks laid, for a test to hold one world's against another's: what they are laid
    /// on, and each region's.
    #[doc(hidden)]
    pub fn landmarks_for_tests(&self) -> Option<LaidForTests> {
        let kept = self.landmarks.as_ref()?;
        let laid_on = (kept.laid_on.survey, kept.laid_on.fastest);
        Some((laid_on, kept.built.clone()))
    }

    /// What a household asking for a walk from cell `from` to cell `to` today is told
    /// ([`Population::route_today`]): its seconds, or whether the search only ran out of its
    /// budget (`Err(true)`) or no walk joins them (`Err(false)`).
    #[doc(hidden)]
    pub fn walk_today_for_tests(&mut self, ctx: &Ctx, from: u32, to: u32) -> Result<f64, bool> {
        match self.route_today(ctx, (from, to)) {
            Ok((seconds, super::giving_up::Reach::Within, _)) => Ok(seconds),
            Ok(_) => Err(true),
            Err(_) => Err(false),
        }
    }
}
