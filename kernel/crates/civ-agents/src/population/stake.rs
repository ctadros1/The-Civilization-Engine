//! A duty weighed by one who sells its goods, without working out what it would bring everyone
//! else (live-scale slice L05b, its first part). One member's stake in a law read the whole
//! town's trade forecast, with every household's costs in it; of that the duty's sums
//! ([`TradeForecast::duty`]) read only what the member's own household makes a unit worth, who
//! bought such goods elsewhere, how many offer them at home and who among the buyers is spared.
//! This works out those and nothing else, and the sums are the same ones, over the same purchases
//! in the same order: an exact cut (ADR-0028 §1), checked against the whole forecast under debug
//! assertions.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use super::duties::BoughtAway;
use super::polity::TradeForecast;
use super::*;

/// The purchases made away from home within a year, by the buyers' settlement: what
/// [`Population::bought_away`] gives for each, listed once for a day's reviews, at the first that
/// asks.
pub(super) type BoughtToday = OnceLock<BTreeMap<PermanentId, Vec<BoughtAway>>>;

impl Population {
    /// The purchases by households of `settlement` elsewhere within a year
    /// ([`Self::bought_away`]): from the day's list while a day's reviews are held, which no
    /// review changes, or else read afresh.
    fn bought_within_a_year(
        &self,
        ctx: &Ctx,
        settlement: PermanentId,
    ) -> std::borrow::Cow<'_, [BoughtAway]> {
        let since = ctx.now.day_index() - DAYS_PER_YEAR;
        let Some(today) = &self.bought_today else {
            return self.bought_away(settlement, since).into();
        };
        let list = today
            .get_or_init(|| self.bought_away_by_settlement(since))
            .get(&settlement)
            .map_or(&[][..], Vec::as_slice);
        debug_assert_eq!(list, self.bought_away(settlement, since));
        list.into()
    }

    /// [`Self::bought_away`] of every settlement whose people bought elsewhere, from one reading
    /// of the markets.
    fn bought_away_by_settlement(&self, since: i64) -> BTreeMap<PermanentId, Vec<BoughtAway>> {
        let mut out: BTreeMap<PermanentId, Vec<BoughtAway>> = BTreeMap::new();
        for m in &self.markets {
            for t in m.recent.iter().filter(|t| t.at.day_index() >= since) {
                if let Some(from) = t.from.filter(|&s| s != m.settlement) {
                    out.entry(from).or_default().push(BoughtAway::of(m, t));
                }
            }
        }
        out
    }

    /// What household `h` weighs a duty on goods of `purpose` by, in polity `pi`: as much of
    /// [`Self::trade_forecast`], for the households of the polity's seat, as
    /// [`TradeForecast::duty`] reads for `h` and that purpose, and nothing more. `h` may live in a
    /// place the polity took in, whose households no forecast of its seat holds: it then sells
    /// nothing there, and a unit is worth nothing to it, as in the whole one.
    pub(super) fn duty_forecast(
        &self,
        ctx: &Ctx,
        pi: usize,
        h: PermanentId,
        purpose: GoodUse,
    ) -> TradeForecast {
        let seat = self.polities[pi].settlement;
        let all_away = self.bought_within_a_year(ctx, seat);
        if all_away.is_empty() && self.licensed_sales(ctx, seat).next().is_none() {
            return TradeForecast::default();
        }
        let goods = &ctx.catalog.goods;
        let of = |g: usize| goods.get(g).is_some_and(|d| d.purpose == purpose);
        let away: Vec<BoughtAway> = all_away.iter().filter(|b| of(b.good)).copied().collect();
        let at_seat = |x: &Household| x.settlement == Some(seat) && !x.members.is_empty();
        let me = self.household(h).filter(|x| at_seat(x));
        let mut fc = TradeForecast::of_goods(goods, away);
        if fc.away.is_empty() {
            // Nothing is summed: only whether `h` sells such goods, and is spared, is asked.
            if me.is_some() && self.offers_at_home(ctx, h, purpose) {
                fc.sellers.push((h, purpose));
            }
            fc.households = 1;
        } else {
            // Whose workshops offer them, from one reading of the workshops.
            let mut owners: Vec<PermanentId> = self
                .firms
                .iter()
                .filter(|f| f.closed.is_none())
                .filter(|f| f.offers.iter().any(|o| of(usize::from(o.good))))
                .map(|f| f.owner)
                .collect();
            owners.sort_unstable();
            for x in self.households_in(seat).filter(|x| at_seat(x)) {
                fc.households += 1;
                if x.offers.iter().any(|o| of(usize::from(o.good)))
                    || owners.binary_search(&x.id).is_ok()
                {
                    fc.sellers.push((x.id, purpose));
                }
            }
            if let Some(x) = me {
                let mut bought: Vec<usize> = fc.away.iter().map(|b| b.good).collect();
                bought.sort_unstable();
                bought.dedup();
                self.worth_of_units(ctx, x, &bought, &fc.away, &mut fc.unit);
            }
        }
        let mut asked: Vec<PermanentId> = fc
            .away
            .iter()
            .map(|b| b.household)
            .chain([h])
            .filter(|&b| self.household(b).is_some_and(at_seat))
            .collect();
        asked.sort_unstable();
        asked.dedup();
        fc.orgs = self.stake_organizations_among(pi, &asked);
        fc
    }

    /// Panics unless `lean` gives household `h` for each of `duties` (a rate, and whether it
    /// spares sellers) what the whole forecast of the polity's seat gives it, to the bit.
    #[cfg(debug_assertions)]
    pub(super) fn check_duty_forecast(
        &self,
        ctx: &Ctx,
        pi: usize,
        lean: &TradeForecast,
        (h, purpose): (PermanentId, GoodUse),
        duties: &[(f64, bool)],
    ) {
        let counted = counted::so_far();
        let at = self.polities[pi].settlement;
        let households: Vec<PermanentId> = self
            .households
            .iter()
            .filter(|(_, y)| y.settlement == Some(at) && !y.members.is_empty())
            .map(|(_, y)| y.id)
            .collect();
        let whole = self.trade_forecast(ctx, pi, &households);
        let margin = ctx.params.market.margin;
        for &(rate, exempt) in duties {
            let bits = |f: &TradeForecast| {
                let (gain, owes) = f.duty(h, rate, purpose, exempt, margin);
                (gain.to_bits(), owes.to_bits())
            };
            assert_eq!(
                bits(lean),
                bits(&whole),
                "household {h}'s stake in a duty of {rate} on {purpose:?} (sellers spared: \
                 {exempt}) is not what the whole forecast gives"
            );
        }
        counted::put_back(counted);
    }
}
