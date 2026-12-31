//! Beasts a household keeps (slice B20d): what they find to eat, what they give, how many are born
//! and die, and what one is worth killed. The arithmetic alone: who holds them, and when each herd
//! lives its week, is in `population/beasts.rs`.
//!
//! A count is in heads of a herd of all ages and both sexes, and may be a fraction, as births and
//! deaths come at their mean rates with no draw: 3.4 is three and one not grown. A household holds
//! none or at least half a head, so that no trace of a beast is kept for ever ([`left_of`]), and
//! only whole ones are killed or change hands ([`killed_of`], [`share_of`]).

use civ_core::Rng64;
use civ_core::time::DAYS_PER_YEAR;

use crate::params::{BeastDef, BroughtBeast};

/// The share of what beasts eat that they can find in the open, by month from January.
///
/// NUDGE (2026-12-31), supposed: grass grows from April to October where people here sow emmer in
/// spring, March and November give half and nothing is found in the three months of winter. No
/// report gives a curve, and the weather does not move this one.
pub const OPEN_BY_MONTH: [f64; 12] = [0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.5, 0.0];

/// Dry matter beasts can take of a hectare of unfarmed ground in a year, kilograms.
///
/// NUDGE (2026-12-31): the second of the four yields research 08-02 §5.4 reckons with (250, 500,
/// 1,000 and 2,000), as much of a valley is under trees.
pub const GRASS_KG_HA_YEAR: f64 = 500.0;

/// What a kilogram of straw is worth to a beast against one of grass.
///
/// NUDGE (2026-12-31), supposed: straw fills a beast and feeds it poorly; no report gives a share.
pub const STRAW_WORTH: f64 = 0.6;

/// The share of its need under which a beast wastes: above it, it only gives less.
///
/// NUDGE (2026-12-31), supposed: about half of what a beast at grass eats goes to keeping it alive.
pub const LIVES_ON: f64 = 0.5;

/// Straw a household keeps back from its beasts for its roof, kilograms.
///
/// NUDGE (2026-12-31), supposed: a patch of roof mended, not a whole new one; a household with
/// building or mending under way feeds none.
pub const ROOF_KEEP_KG: f64 = 200.0;

/// Days of food in hand under which a household whose food will not reach its harvest kills a
/// beast: the days to its herd's next week, and three to spare.
///
/// NUDGE (2026-12-31), supposed: the three to spare. No report says when a family gives up a beast.
pub const KILL_BELOW_DAYS: f64 = 10.0;

/// The fewest heads a household holds: less is none.
///
/// NUDGE (2026-12-31), supposed: a half, so that no beast is killed or handed on as a scrap of one.
pub const FEWEST: f64 = 0.5;

/// What a founding family's beasts may take off the food it carries in, as a share of that food.
///
/// NUDGE (2026-12-31), supposed: nobody sets out on beasts alone.
pub const MOST_OFF_PROVISIONS: f64 = 0.5;

/// Purpose of the draws for the beasts founding families bring.
pub const PURPOSE_HERDS: u64 = 0x6865_7264_7330_3031; // "herds001"

/// The heads left of `count`: none under [`FEWEST`].
pub fn left_of(count: f64) -> f64 {
    if count < FEWEST { 0.0 } else { count }
}

/// The heads taken when a beast of a herd of `count` is killed: one, and with the last whole one
/// whatever young is left.
pub fn killed_of(count: f64) -> f64 {
    if count < 1.0 + FEWEST {
        count.max(0.0)
    } else {
        1.0
    }
}

/// The heads that go with a `share` of a household's people: whole ones, the nearest to that share,
/// and the young with the last of them.
pub fn share_of(count: f64, share: f64) -> f64 {
    let whole = (count * share.clamp(0.0, 1.0)).round();
    if count - whole < FEWEST {
        count.max(0.0)
    } else {
        whole
    }
}

/// Kilograms of grass a day that `ha` hectares give in month `month` (1 to 12): a year's over the
/// months it can be grazed.
pub fn grass_a_day(ha: f64, month: u8) -> f64 {
    let open = open_share(month);
    let months: f64 = OPEN_BY_MONTH.iter().sum();
    ha.max(0.0) * GRASS_KG_HA_YEAR * open / (months * DAYS_PER_YEAR as f64 / 12.0)
}

/// The share of their need beasts can find in the open in month `month` (1 to 12).
pub fn open_share(month: u8) -> f64 {
    OPEN_BY_MONTH
        .get(usize::from(month).saturating_sub(1))
        .copied()
        .unwrap_or(0.0)
}

/// What a herd ate, kilograms of dry matter, and the share of its need that met.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Fed {
    pub grass_kg: f64,
    pub straw_kg: f64,
    pub share: f64,
}

/// A herd that needs `need_kg` eats what grass it finds (`grass_kg`), and then straw, as far as
/// `straw_kg` goes and no more than fills it.
pub fn feed(need_kg: f64, grass_kg: f64, straw_kg: f64) -> Fed {
    if need_kg <= 0.0 {
        return Fed {
            share: 1.0,
            ..Fed::default()
        };
    }
    let grass = grass_kg.clamp(0.0, need_kg);
    let straw = straw_kg.clamp(0.0, need_kg - grass);
    Fed {
        grass_kg: grass,
        straw_kg: straw,
        share: (grass + straw * STRAW_WORTH) / need_kg,
    }
}

/// What a herd gave over some days, and how it changed.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Lived {
    pub milk_kg: f64,
    pub wool_kg: f64,
    /// Nitrogen of its dung that reached the heap, kilograms.
    pub dung_n_kg: f64,
    /// Heads born and heads dead.
    pub born: f64,
    pub died: f64,
}

/// `count` heads of `def` over `days` days, `fed` that share of what they need and given `care`
/// (0 to 1) of the hours they ask. Underfed they give and bear by the share they were fed, and
/// under [`LIVES_ON`] of it they waste, the faster the less they had. Untended they give nothing.
pub fn live(def: &BeastDef, count: f64, fed: f64, care: f64, days: f64) -> Lived {
    let (fed, care) = (fed.clamp(0.0, 1.0), care.clamp(0.0, 1.0));
    let years = days.max(0.0) / DAYS_PER_YEAR as f64;
    let of = |kg: f64| count * kg * years * fed;
    let wasting = ((LIVES_ON - fed) / LIVES_ON).max(0.0) * days.max(0.0) / def.starve_days.max(1.0);
    let died = count * (1.0 - (-(def.deaths_year * years + wasting)).exp());
    Lived {
        milk_kg: of(def.milk.map_or(0.0, |y| y.kg)) * care,
        wool_kg: of(def.wool.map_or(0.0, |y| y.kg)) * care,
        dung_n_kg: of(def.dung_n_kg_year),
        born: of(def.births_year),
        died,
    }
}

/// Of `kg` of meat that loses half of itself in `half_life` days, what people who eat `a_day` of it
/// get to eat before it is gone; all of it where it keeps.
pub fn eaten_before_it_rots(kg: f64, a_day: f64, half_life: f64) -> f64 {
    let kg = kg.max(0.0);
    if half_life <= 0.0 {
        return kg;
    }
    if a_day <= 0.0 {
        return 0.0;
    }
    let loss = std::f64::consts::LN_2 / half_life;
    a_day / loss * (1.0 + loss * kg / a_day).ln()
}

/// The heads of each of `brought` that founding household `household` drives in, by a draw of its
/// own for each, so that nothing else drawn for the band changes with them.
pub fn brought_by(seed: u64, household: u64, brought: &[BroughtBeast]) -> Vec<(usize, u32)> {
    brought
        .iter()
        .enumerate()
        .filter_map(|(i, b)| {
            let mut rng = Rng64::from_key(&[seed, PURPOSE_HERDS, household, i as u64]);
            if !rng.chance(b.share) {
                return None;
            }
            let heads = 1 + rng.below(u64::from(b.most.max(1))) as u32;
            Some((b.good, heads))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::params::BeastYield;

    fn cow() -> BeastDef {
        let of = |kg| BeastYield { good: Some(0), kg };
        BeastDef {
            live_kg: 250.0,
            feed_kg_day: 6.25,
            care_h_day: 0.5,
            milk: Some(of(74.0)),
            wool: None,
            meat: of(87.0),
            hide: Some(of(15.0)),
            dung_n_kg_year: 5.0,
            births_year: 0.29,
            deaths_year: 0.12,
            starve_days: 90.0,
        }
    }

    #[test]
    fn a_herd_eats_grass_first_and_then_straw() {
        let summer = feed(100.0, 100.0, 50.0);
        assert_eq!(
            (summer.grass_kg, summer.straw_kg, summer.share),
            (100.0, 0.0, 1.0)
        );
        let spring = feed(100.0, 50.0, 500.0);
        assert_eq!((spring.grass_kg, spring.straw_kg), (50.0, 50.0));
        assert!((spring.share - 0.8).abs() < 1e-12);
        let winter = feed(100.0, 0.0, 500.0);
        assert_eq!(winter.straw_kg, 100.0);
        assert!(winter.share > LIVES_ON);
        assert_eq!(feed(100.0, 0.0, 0.0).share, 0.0);
        assert_eq!(feed(0.0, 0.0, 0.0).share, 1.0);
    }

    #[test]
    fn a_fed_herd_grows_and_one_with_nothing_wastes_away() {
        let fed = live(&cow(), 4.0, 1.0, 1.0, 365.0);
        assert!(fed.born > fed.died && fed.died > 0.0);
        assert!((fed.milk_kg - 4.0 * 74.0).abs() < 1e-9);
        // Straw alone keeps it, giving less.
        let straw = live(&cow(), 4.0, STRAW_WORTH, 1.0, 90.0);
        let summer = live(&cow(), 4.0, 1.0, 1.0, 90.0);
        assert_eq!(straw.died, summer.died);
        assert!(straw.milk_kg < summer.milk_kg);
        // Nothing for its days to starve leaves about a third, and no milk.
        let starved = live(&cow(), 4.0, 0.0, 1.0, 90.0);
        assert!((0.3..0.4).contains(&(1.0 - starved.died / 4.0)));
        assert_eq!(
            (starved.milk_kg, starved.born, starved.dung_n_kg),
            (0.0, 0.0, 0.0)
        );
        // Untended it lives and gives nothing.
        let alone = live(&cow(), 4.0, 1.0, 0.0, 90.0);
        assert_eq!((alone.milk_kg, alone.died), (0.0, summer.died));
    }

    #[test]
    fn the_dung_of_a_beast_weighs_less_than_what_it_ate() {
        let c = cow();
        // At the strength of a household's heap, a kilogram of nitrogen in 182.5 (0.5 kg a day and
        // 1 kg of nitrogen a year a person).
        assert!(c.dung_n_kg_year * 182.5 < c.feed_kg_day * 365.0);
    }

    #[test]
    fn beasts_are_killed_and_shared_whole_and_no_trace_is_left() {
        assert_eq!(
            (killed_of(3.4), killed_of(1.4), killed_of(0.7)),
            (1.0, 1.4, 0.7)
        );
        assert_eq!(
            (share_of(3.4, 0.5), share_of(1.0, 0.4), share_of(1.2, 1.0)),
            (2.0, 0.0, 1.2)
        );
        assert_eq!((share_of(2.3, 0.9), share_of(0.0, 0.5)), (2.3, 0.0));
        assert_eq!((left_of(0.4), left_of(0.5)), (0.0, 0.5));
        for tenths in 0..60 {
            let count = left_of(f64::from(tenths) / 10.0);
            for share in [0.0, 0.2, 0.5, 0.8, 1.0] {
                let goes = share_of(count, share);
                assert!(goes == 0.0 || goes >= FEWEST, "{count} {share}");
                assert_eq!(left_of(count - goes), count - goes, "{count} {share}");
            }
            assert_eq!(left_of(count - killed_of(count)), count - killed_of(count));
        }
    }

    #[test]
    fn a_carcass_is_eaten_the_less_whole_the_bigger_it_is() {
        // Four or five people who live on it eat 6 kg a day.
        let share = |kg: f64| eaten_before_it_rots(kg, 6.0, 3.0) / kg;
        assert!((0.80..0.90).contains(&share(10.0)), "{}", share(10.0));
        assert!((0.40..0.50).contains(&share(87.0)), "{}", share(87.0));
        assert_eq!(eaten_before_it_rots(87.0, 6.0, 0.0), 87.0);
        assert_eq!(eaten_before_it_rots(87.0, 0.0, 3.0), 0.0);
    }

    #[test]
    fn the_months_grass_comes_to_a_years() {
        let year: f64 = (1..=12)
            .map(|m| grass_a_day(10.0, m) * DAYS_PER_YEAR as f64 / 12.0)
            .sum();
        assert!((year - 10.0 * GRASS_KG_HA_YEAR).abs() < 1e-6, "{year}");
        assert_eq!((grass_a_day(10.0, 1), open_share(0)), (0.0, 0.0));
    }

    #[test]
    fn founders_bring_few_beasts_and_unevenly() {
        let brought = [BroughtBeast {
            good: 7,
            share: 0.5,
            most: 4,
        }];
        let of = |h: u64| brought_by(3, h, &brought);
        let some: Vec<u32> = (0..400)
            .flat_map(of)
            .map(|(g, n)| {
                assert_eq!(g, 7);
                n
            })
            .collect();
        assert!((150..250).contains(&some.len()), "{}", some.len());
        assert!(some.iter().all(|n| (1..=4).contains(n)));
        assert!((1..=4).all(|n| some.contains(&n)));
        assert_eq!(of(11), of(11));
        assert!(brought_by(3, 11, &[]).is_empty());
    }
}
