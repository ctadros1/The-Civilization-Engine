//! Beasts a household keeps (slice B20d): what they find to eat, what they give, how many are born
//! and die, and what one is worth killed. The arithmetic alone: who holds them, and when each herd
//! lives its week, is in `population/beasts.rs`.
//!
//! A count is in heads of a herd of all ages and both sexes, and may be a fraction, as births and
//! deaths come at their mean rates with no draw: 3.4 is three and one not grown. A household holds
//! none or at least half a head, so that no trace of a beast is kept for ever ([`left_of`]), and
//! only whole ones are killed or change hands ([`killed_of`], [`share_of`]).

use civ_core::Rng64;
use civ_core::time::{DAYS_PER_YEAR, MONTH_STARTS};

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
/// no finished home standing feeds none.
pub const ROOF_KEEP_KG: f64 = 200.0;

/// The month from which a household cuts and carries home the feed its beasts will want in winter,
/// for as long as the winter lasts: field work leaves room for it by then, and what is cut green
/// feeds.
///
/// Shown for leaves, by Rasmussen 1989: cut in July and August, dried and stored. Inferred for grass.
pub const HAY_FROM: u8 = 7;

/// The months in which a household kills the beasts its feed will not carry, while they are fat:
/// the last of the full grass and the first of the failing. Shown as a custom of the autumn
/// (Rasmussen 1989, of Norway); the months are this world's.
pub const AUTUMN: [u8; 2] = [10, 11];

/// Loads of feed a week a household weighing its beasts in autumn counts on still bringing home
/// before December.
///
/// NUDGE (2026-12-31), supposed: two, as the harvest is threshed and the roof mended in the same
/// weeks. No report says how a family reckons it.
pub const LOADS_A_WEEK: f64 = 2.0;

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

/// The months ahead in which beasts find less than they ask, from day `day_of_year` (1 to 365) to
/// the spring after them: of each the share they find in the open, and its days still to come,
/// today among them. In summer these are the whole of the next winter's.
pub fn winter_ahead(day_of_year: u16) -> Vec<(f64, f64)> {
    let today = i64::from(day_of_year).clamp(1, DAYS_PER_YEAR) - 1;
    let now = MONTH_STARTS.iter().rposition(|&s| s <= today).unwrap_or(0);
    let mut out = Vec::new();
    for m in now..now + 12 {
        let open = OPEN_BY_MONTH[m % 12];
        if open < 1.0 {
            let from = if m == now {
                today
            } else {
                MONTH_STARTS[m % 12]
            };
            out.push((open, (MONTH_STARTS[m % 12 + 1] - from) as f64));
        } else if !out.is_empty() {
            break;
        }
    }
    out
}

/// What beasts given `share` of their need all through `winter` ([`winter_ahead`]) want fed beyond
/// what they find, in days of their whole need.
pub fn winter_feed(winter: &[(f64, f64)], share: f64) -> f64 {
    winter.iter().map(|w| w.1 * (share - w.0).max(0.0)).sum()
}

/// The even share of their need, at most 1, that feed worth `held` days of it gives beasts all
/// through `winter`, beside what they find: more of it is fed in the months that give nothing.
pub fn share_held(winter: &[(f64, f64)], held: f64) -> f64 {
    let mut months = winter.to_vec();
    months.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (mut left, mut days) = (held.max(0.0), 0.0);
    for (i, &(open, more)) in months.iter().enumerate() {
        days += more;
        let next = months.get(i + 1).map_or(1.0, |m| m.0);
        if days > 0.0 && (next - open) * days >= left {
            return open + left / days;
        }
        left -= (next - open) * days;
    }
    1.0
}

/// Of the kinds of beasts a household has, each what one of them asks a day, the one it kills when
/// its feed falls short by what `over` kilograms a day ask: the smallest eater whose going is
/// enough, or else the biggest, so that as few as may be are killed.
pub fn too_many(asks: &[f64], over: f64) -> Option<usize> {
    let by = |a: &usize, b: &usize| asks[*a].total_cmp(&asks[*b]).then(a.cmp(b));
    let all = || 0..asks.len();
    all()
        .filter(|&i| asks[i] >= over)
        .min_by(by)
        .or_else(|| all().max_by(by))
}

/// A herd that needs `need_kg` eats what grass it finds (`grass_kg`), and is then given straw until
/// it has had `share` of its need, as far as `straw_kg` goes and no more than fills it.
pub fn feed(need_kg: f64, grass_kg: f64, straw_kg: f64, share: f64) -> Fed {
    if need_kg <= 0.0 {
        return Fed {
            share: 1.0,
            ..Fed::default()
        };
    }
    let grass = grass_kg.clamp(0.0, need_kg);
    let given = ((share * need_kg - grass) / STRAW_WORTH).clamp(0.0, need_kg - grass);
    let straw = straw_kg.clamp(0.0, given);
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
        let summer = feed(100.0, 100.0, 50.0, 1.0);
        assert_eq!(
            (summer.grass_kg, summer.straw_kg, summer.share),
            (100.0, 0.0, 1.0)
        );
        let spring = feed(100.0, 50.0, 500.0, 1.0);
        assert_eq!((spring.grass_kg, spring.straw_kg), (50.0, 50.0));
        assert!((spring.share - 0.8).abs() < 1e-12);
        let winter = feed(100.0, 0.0, 500.0, 1.0);
        assert_eq!(winter.straw_kg, 100.0);
        assert!(winter.share > LIVES_ON);
        assert_eq!(feed(100.0, 0.0, 0.0, 1.0).share, 0.0);
        assert_eq!(feed(0.0, 0.0, 0.0, 1.0).share, 1.0);
    }

    #[test]
    fn feed_is_spread_evenly_over_the_winter_ahead() {
        // Asked in July, in the middle of January and at the end of March.
        let whole = winter_ahead(182);
        assert_eq!(
            whole,
            [
                (0.5, 30.0),
                (0.0, 31.0),
                (0.0, 31.0),
                (0.0, 28.0),
                (0.5, 31.0)
            ]
        );
        assert_eq!(winter_ahead(15), [(0.0, 17.0), (0.0, 28.0), (0.5, 31.0)]);
        assert_eq!(winter_ahead(90), [(0.5, 1.0)]);
        // Half their need asks nothing where grass gives half, and all of it asks some there.
        assert_eq!(winter_feed(&whole, 0.5), 45.0);
        assert_eq!(winter_feed(&whole, 1.0), 120.5);
        for share in [0.1, 0.5, 0.6, 0.9, 1.0] {
            let held = winter_feed(&whole, share);
            assert!((share_held(&whole, held) - share).abs() < 1e-12, "{share}");
        }
        assert_eq!(
            (share_held(&whole, 500.0), share_held(&[], 0.0)),
            (1.0, 1.0)
        );
        assert_eq!(share_held(&whole, -1.0), 0.0);
        // Rationed, a herd is given no more than its share, though more lies there.
        let rationed = feed(100.0, 0.0, 500.0, LIVES_ON);
        assert!((rationed.share - LIVES_ON).abs() < 1e-12 && rationed.straw_kg < 100.0);
        assert_eq!(feed(100.0, 50.0, 500.0, LIVES_ON).straw_kg, 0.0);
    }

    #[test]
    fn as_few_beasts_as_may_be_go_in_autumn() {
        let (cow, sheep) = (6.25, 0.7);
        assert_eq!(too_many(&[cow, sheep], 0.3), Some(1), "a sheep is enough");
        assert_eq!(
            too_many(&[cow, sheep], 3.0),
            Some(0),
            "one cow, not four sheep"
        );
        assert_eq!(too_many(&[cow, sheep], 9.0), Some(0), "the cow first");
        assert_eq!(
            (too_many(&[sheep], 9.0), too_many(&[], 1.0)),
            (Some(0), None)
        );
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
