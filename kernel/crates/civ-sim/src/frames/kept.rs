//! What a host keeps between one snapshot and the next, so that a snapshot does not work out again
//! what has not changed (live-scale slice L01): the numbers that tell a page to ask again, which
//! are hashed over everyone and every offer, and each settlement's past year in words.
//!
//! Nothing here is the world's: it is never saved, the simulation cannot see it, and a snapshot
//! made with a fresh [`Kept`] says the same but for the pages' numbers, which may be up to a
//! simulated hour old while the clock runs.

use std::collections::BTreeMap;

use civ_core::PermanentId;

use super::view::PeopleRows;
use super::{knowledge, markets, people, wealth};
use crate::Sim;

/// The numbers of the pages whose hash reads the whole world.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PageRevs {
    /// [`knowledge::knowledge_rev`].
    pub knowledge: u64,
    /// [`markets::markets_rev`].
    pub markets: u64,
    /// [`wealth::wealth_rev`].
    pub wealth: u64,
}

impl PageRevs {
    fn of(sim: &Sim) -> PageRevs {
        PageRevs {
            knowledge: knowledge::knowledge_rev(sim),
            markets: markets::markets_rev(sim),
            wealth: wealth::wealth_rev(sim),
        }
    }
}

/// Every settlement's past year in words, and while they hold.
#[derive(Debug)]
struct YearWords {
    /// [`civ_agents::Population::accounts_moved`] and the settlements there were.
    of: ((u64, usize), usize),
    /// The minutes from and to which they hold.
    from: i64,
    until: i64,
    words: BTreeMap<PermanentId, String>,
}

/// What a host keeps of one world between its snapshots. Of one world only: a host that puts
/// another in its place starts afresh.
#[derive(Debug, Default)]
pub struct Kept {
    /// The simulated hour the pages' numbers were hashed in, and what they were.
    revs: Option<(i64, PageRevs)>,
    years: Option<YearWords>,
    /// See [`Kept::walks`].
    walks: u64,
}

impl Kept {
    /// The next snapshot hashes the pages' numbers afresh: the observer has changed something, or
    /// the world is newly loaded, and a page open on it asks again only when its number moves.
    pub fn renew(&mut self) {
        self.revs = None;
    }

    /// Everybody living as plain rows, for one snapshot and every answer given from it.
    pub fn people(&mut self, sim: &Sim) -> PeopleRows {
        self.walks += 1;
        PeopleRows::of(sim)
    }

    /// How often everybody has been walked for a snapshot: once each, however many look at it.
    pub fn walks(&self) -> u64 {
        self.walks
    }

    /// The pages' numbers, hashed at most once a simulated hour while the clock runs. A paused
    /// world has no next hour, so its numbers are always its own.
    pub fn page_revs(&mut self, sim: &Sim) -> PageRevs {
        let hour = sim.now().minutes().div_euclid(60);
        if let Some((at, revs)) = self.revs
            && at == hour
            && !sim.paused()
        {
            return revs;
        }
        let revs = PageRevs::of(sim);
        self.revs = Some((hour, revs));
        revs
    }

    /// Each settlement's past year in words ([`people::year_words`]), worked out again only once
    /// someone is born, comes, goes or dies, or what was told is a year past.
    pub(super) fn year_words(&mut self, sim: &Sim) -> Option<&BTreeMap<PermanentId, String>> {
        let now = sim.now().minutes();
        let of = (sim.people.accounts_moved(), sim.land.settlements.len());
        let holds = |k: &YearWords| k.of == of && (k.from..=k.until).contains(&now);
        if !self.years.as_ref().is_some_and(holds) {
            let settlements = sim.land.settlements.iter().map(|s| s.id);
            let (accounts, until) = sim.people.year_accounts(settlements, sim.now());
            let words = accounts
                .iter()
                .map(|(&s, a)| (s, people::accounts_words(sim, a)))
                .collect();
            self.years = Some(YearWords {
                of,
                from: now,
                until,
                words,
            });
        }
        self.years.as_ref().map(|k| &k.words)
    }
}
