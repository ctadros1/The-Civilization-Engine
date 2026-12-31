//! What a population holds in memory, by structure, for a bench's account of it (live-scale slices
//! L01 and L14). What is in no row is said in words, with its fields
//! ([`Population::NOT_COUNTED`]), and shows as the difference from what the process holds.
//! Nothing that lives the world reads it.

use std::collections::VecDeque;

use civ_core::heap::{list, lists, map, ring, text, tree, tree_of_lists};
use civ_world::nav::TravelField;

use super::firm::DayHands;
use super::{HomeField, Population};
use crate::crime::Order;
use crate::firm::Firm;
use crate::history::{Receipt, Scored};
use crate::person::{Flows, Household, Person};
use crate::polity::Polity;
use crate::seats::Election;

impl HomeField {
    fn heap_bytes(&self) -> usize {
        self.reach.heap_bytes()
            + list(&self.banks)
            + list(&self.springs)
            + lists(&self.places)
            + self.candidates.get().map_or(0, |c| list(&c.0))
    }
}

/// A ring of decision receipts: each option's considerations are most of it.
fn receipts(kept: &VecDeque<Receipt>) -> usize {
    let terms = |s: &Scored| list(&s.terms);
    let own = |r: &Receipt| {
        terms(&r.chosen)
            + r.runner_up.as_ref().map_or(0, terms)
            + list(&r.others)
            + list(&r.excluded)
    };
    ring(kept) + kept.iter().map(own).sum::<usize>()
}

/// A person's lists, but for their receipts ([`receipts`]).
fn person(p: &Person) -> usize {
    let trip = p.trip.as_ref();
    text(&p.given)
        + list(&p.knows)
        + list(&p.skills)
        + list(&p.act.steps)
        + trip.map_or(0, |t| list(&t.points) + list(&t.minutes))
}

/// A household's lists, but for its flow counters.
fn household(h: &Household) -> usize {
    let tallies = [&h.tallies.now, &h.tallies.last].into_iter();
    list(&h.members)
        + list(&h.stores)
        + list(&h.known)
        + list(&h.offers)
        + list(&h.midden.discards)
        + list(&h.flood_losses)
        + list(&h.fire_losses)
        + list(&h.gave_way)
        + list(&h.batches)
        + tallies
            .map(|s| list(&s.hours) + list(&s.lacked))
            .sum::<usize>()
}

/// A firm's lists and its books, but for its flow counters.
fn firm(f: &Firm) -> usize {
    let months = f.books.months.iter().map(|m| list(&m.lines));
    list(&f.lines)
        + list(&f.stores)
        + list(&f.offers)
        + list(&f.batches)
        + ring(&f.books.entries)
        + list(&f.books.months)
        + months.sum::<usize>()
}

/// A list of named lists, the inner lists included.
fn named<K, T>(v: &Vec<(K, Vec<T>)>) -> usize {
    list(v) + v.iter().map(|(_, inner)| list(inner)).sum::<usize>()
}

fn election(e: &Election) -> usize {
    let positions = e.candidates.iter().map(|c| list(&c.positions));
    list(&e.considered)
        + list(&e.candidates)
        + positions.sum::<usize>()
        + named(&e.ballots)
        + list(&e.totals)
        + list(&e.winners)
        + named(&e.endorsements)
        + list(&e.districts)
        + list(&e.alliances)
        + list(&e.let_go.backers)
}

/// A polity's lists, its laws and elections with theirs, but for its flow counters.
fn polity(p: &Polity) -> usize {
    let laws = p
        .laws
        .iter()
        .chain(&p.old_laws)
        .map(|l| list(&l.stances) + list(&l.known));
    let gathering = p.gathering.as_ref();
    let sitting = p.sitting.as_ref();
    let plans = p.plans.iter().map(|(_, laid)| {
        list(&laid.layout.streets)
            + list(&laid.layout.sites)
            + list(&laid.layout.parcels)
            + list(&laid.refused_fields)
    });
    let encroachments = p.encroachments.iter().map(|e| list(&e.seen_by));
    let breaches = p.stubble_breaches.iter().map(|b| list(&b.seen_by));
    let tips = p.tips.iter();
    let tips = tips.map(|t| list(&t.households) + list(&t.discards));
    let rounds = p.rounds.iter().map(|r| {
        let runs = r.runs.iter().map(|run| list(&run.calls) + list(&run.kept));
        list(&r.homes) + list(&r.runs) + runs.sum::<usize>()
    });
    let sewers = p.sewers.iter();
    let sewers = sewers.map(|s| list(&s.cells) + list(&s.connections) + list(&s.loss));
    let laid = list(&p.claimed)
        + list(&p.sites)
        + list(&p.closed)
        + list(&p.wells)
        + list(&p.banks)
        + list(&p.bank_saves)
        + list(&p.bank_given)
        + list(&p.banks_failed)
        + list(&p.bank_keeps)
        + list(&p.enclosures)
        + list(&p.enclosure_saves)
        + list(&p.ways)
        + list(&p.way_saves)
        + list(&p.way_given)
        + list(&p.raises)
        + list(&p.raise_given);
    let kept = list(&p.versions)
        + list(&p.ground_seen)
        + list(&p.held)
        + list(&p.terms)
        + list(&p.seated)
        + list(&p.patron_gifts)
        + list(&p.measured);
    list(&p.stores)
        + list(&p.laws)
        + list(&p.old_laws)
        + laws.sum::<usize>()
        + gathering.map_or(0, |g| list(&g.stakes) + list(&g.present) + list(&g.cases))
        + sitting.map_or(0, |s| named(&s.cases) + list(&s.present))
        + laid
        + kept
        + list(&p.elections)
        + p.elections.iter().map(election).sum::<usize>()
        + list(&p.plans)
        + plans.sum::<usize>()
        + list(&p.encroachments)
        + encroachments.sum::<usize>()
        + list(&p.stubble_breaches)
        + breaches.sum::<usize>()
        + list(&p.tips)
        + tips.sum::<usize>()
        + list(&p.rounds)
        + rounds.sum::<usize>()
        + list(&p.sewers)
        + sewers.sum::<usize>()
}

/// What the book of takings holds: cases, watches and bands, loans and coin with it.
fn order(o: &Order) -> usize {
    let incidents = o.incidents.iter();
    let incidents = incidents.map(|i| list(&i.goods) + list(&i.seen_by));
    let cases = o.cases.iter().map(|c| list(&c.leads) + list(&c.stances));
    let encounters = o.encounters.iter().map(|e| list(&e.met) + list(&e.harms));
    let bands = o.bands.iter().map(|b| {
        list(&b.members)
            + list(&b.asked)
            + list(&b.mustered)
            + list(&b.arrived)
            + list(&b.home)
            + list(&b.taken)
    });
    let clashes = o.clashes.iter().map(|c| list(&c.fighters) + list(&c.blows));
    let purses = o.coinage.purses.iter().map(|p| list(&p.counts));
    list(&o.incidents)
        + incidents.sum::<usize>()
        + list(&o.beliefs)
        + list(&o.responses)
        + list(&o.obligations)
        + list(&o.amounts)
        + list(&o.cases)
        + cases.sum::<usize>()
        + list(&o.sightings)
        + list(&o.encounters)
        + encounters.sum::<usize>()
        + list(&o.bands)
        + bands.sum::<usize>()
        + list(&o.clashes)
        + clashes.sum::<usize>()
        + list(&o.credit.claims)
        + list(&o.coinage.cohorts)
        + list(&o.coinage.purses)
        + purses.sum::<usize>()
        + list(&o.coinage.brought)
        + list(&o.written)
        + list(&o.read_aloud)
        + list(&o.gleaners)
        + o.hurts.heap_bytes()
}

impl Population {
    /// What is in no row of [`Population::heap_bytes`], in words, each with the fields that hold
    /// it. A test holds that every field is in a row, here, or holds nothing.
    pub const NOT_COUNTED: [(&'static str, &'static [&'static str]); 9] = [
        (
            "indexes worked out again from the rest",
            &[
                "settled",
                "offer_index",
                "ever_known",
                "route_tiles",
                "field_index",
                "building_index",
                "field_cells",
                "hired_hands",
                "hire_pools",
                "children",
                "courses",
                "reach_cells",
                "facilities",
            ],
        ),
        (
            "what is kept from one weighing or day to the next",
            &[
                "drops",
                "sites",
                "settlement_homes",
                "home_sites",
                "home_grounds",
                "water_trips",
                "hauls",
                "mend_asks",
                "first_home_for",
                "stage_needs",
                "expansions",
                "views",
                "switched",
                "resolved",
                "held",
                "known_pruned",
                "wants",
                "want_banks",
                "mill_weighed",
            ],
        ),
        (
            "what is held while a day is lived",
            &[
                "emptied",
                "planned",
                "crew_held",
                "alongside",
                "day_queue",
                "at_hearth",
                "bought_today",
                "met",
                "staffed",
                "worked",
                "worked_ground",
                "worked_homes",
                "work_given",
                "boat_wishes",
                "review_due",
            ],
        ),
        (
            "markets and money, and goods sent or in others' keeping",
            &[
                "markets",
                "wealth_years",
                "money",
                "reports",
                "convergence",
                "terms_weighed",
                "terms_kept",
                "consignments",
                "kept",
                "notes",
                "letting",
                "transfers",
            ],
        ),
        (
            "teaching, trying, records and finds",
            &[
                "trying",
                "levels",
                "knowledge",
                "enrolments",
                "taught",
                "studied",
                "untaught",
                "writings",
                "written",
                "deposits_known",
                "ground_looked",
                "ground_borne",
            ],
        ),
        (
            "sickness, fires, floods and shakings",
            &[
                "sickness",
                "contagion",
                "fires",
                "floods",
                "quakes",
                "trust",
                "fire_trust",
            ],
        ),
        (
            "standing, norms, values, creeds, factions and dealings between polities",
            &[
                "standing",
                "deliberation",
                "norms",
                "values",
                "ideologies",
                "factions",
                "influences",
                "polity_views",
                "agreements",
                "founding_ways",
                "founding_priors",
            ],
        ),
        (
            "moves, travel, and places used and claimed",
            &[
                "gone_households",
                "unmatched",
                "leanings",
                "moves",
                "coalitions",
                "seen_away",
                "uses",
                "spring_draws",
                "claims_heard",
                "fords",
                "traffic",
                "travel",
            ],
        ),
        (
            "the day's drives and what is only measured",
            &[
                "drive_days",
                "ovens",
                "vehicles_left",
                "practice",
                "handled_probe",
                "seed_probe",
            ],
        ),
    ];

    /// Travel fields kept, and the bytes they hold.
    pub fn travel_fields(&self) -> (usize, usize) {
        let homes = self.homes.values().map(HomeField::heap_bytes);
        let boats = self.boat_fields.values();
        let boats = boats.map(|b| b.far.heap_bytes() + b.home.heap_bytes());
        let across = self.across_fields.values();
        let across = across.map(|a| TravelField::heap_bytes(&a.field));
        let count = self.homes.len() + 2 * self.boat_fields.len() + self.across_fields.len();
        (count, homes.chain(boats).chain(across).sum())
    }

    /// Bytes it holds, by structure ([`civ_core::heap`]).
    pub fn heap_bytes(&self) -> Vec<(&'static str, usize)> {
        let people = || self.people.iter().map(|(_, p)| p);
        let homes = || self.households.iter().map(|(_, h)| h);
        let flows = homes()
            .map(|h| &h.flows)
            .chain(self.firms.iter().map(|f| &f.flows))
            .chain(self.polities.iter().map(|p| &p.flows))
            .chain([&self.flows_gone, &self.consigned_flows, &self.kept_flows]);
        let records = self.records.values();
        let records = records.map(|r| text(&r.given) + list(&r.residence));
        let route =
            |r: &Option<super::CachedRoute>| r.as_ref().map_or(0, |r| list(&r.0) + list(&r.1));
        let routes: usize = [&self.routes, &self.routes_old]
            .into_iter()
            .map(|m| map(m) + m.values().map(route).sum::<usize>())
            .sum::<usize>()
            + map(&self.traces)
            + self
                .traces
                .values()
                .map(|t| list(&t.points) + size_of_val(&*t.plain) + size_of_val(&*t.along))
                .sum::<usize>();
        let landmarks = self.landmarks.as_ref().map_or(0, |l| l.heap_bytes());
        let yields = self.priors.iter();
        let yields = yields.map(|p| list(&p.per_patch) + p.kept.heap_bytes());
        let chronicle = self.chronicle.iter();
        let chronicle = chronicle.map(|e| list(&e.people) + text(&e.name));
        let blocks: usize = [&self.day_blocks, &self.day_blocks_before]
            .into_iter()
            .map(|m| map(m) + m.values().map(list).sum::<usize>())
            .sum();
        let hands = self.day_hands.values().map(DayHands::heap_bytes);
        let word = &self.word;
        // The walking times, and the room of the maps that keep them.
        let fields = self.travel_fields().1
            + map(&self.homes)
            + map(&self.boat_fields)
            + map(&self.across_fields);
        vec![
            ("travel fields", fields),
            ("route landmarks", landmarks),
            ("route steps", self.steps.heap_bytes()),
            ("routes and walks remembered", routes),
            (
                "places by block",
                list(&self.places) + self.places.iter().map(|p| list(&p.blocks)).sum::<usize>(),
            ),
            (
                "yields expected by patch, and shores",
                list(&self.priors) + yields.sum::<usize>() + list(&self.shore.by),
            ),
            (
                "people",
                self.people.heap_bytes() + map(&self.index) + people().map(person).sum::<usize>(),
            ),
            (
                "decision receipts",
                people().map(|p| receipts(&p.receipts)).sum(),
            ),
            (
                "households",
                self.households.heap_bytes()
                    + map(&self.hh_index)
                    + homes().map(household).sum::<usize>(),
            ),
            ("flow counters", flows.map(Flows::heap_bytes).sum()),
            (
                "firms",
                list(&self.firms)
                    + self.firms.iter().map(firm).sum::<usize>()
                    + map(&self.day_hands)
                    + hands.sum::<usize>(),
            ),
            (
                "polities, their laws and elections",
                list(&self.polities) + self.polities.iter().map(polity).sum::<usize>(),
            ),
            ("takings, cases, bands, debts and coin", order(&self.order)),
            (
                "word",
                list(&word.claims)
                    + word.heard.heap_bytes()
                    + list(&word.grievances)
                    + list(&word.suspicions),
            ),
            ("opinion", list(&self.opinion.positions)),
            (
                "places and ways out known",
                tree_of_lists(&self.known_places.known)
                    + tree_of_lists(&self.known_places.exits)
                    + tree(&self.contacts.years),
            ),
            ("ties", self.ties.heap_bytes()),
            ("workshops by id", self.firm_index.heap_bytes()),
            ("unions", list(&self.unions)),
            (
                "records of everyone",
                tree(&self.records) + records.sum::<usize>(),
            ),
            (
                "chronicle",
                list(&self.chronicle) + chronicle.sum::<usize>(),
            ),
            ("days shown of people by household", blocks),
        ]
    }
}

#[cfg(test)]
mod tests {
    use civ_core::{Handle, PermanentId, SimTime};

    use super::super::ward::POPULATION;
    use super::*;
    use crate::firm::{BookKind, Entry};
    use crate::history::{Reason, Term};
    use crate::opinion::Position;
    use crate::person::{Flow, Target};
    use crate::places::{KnownExit, KnownPlace};
    use crate::polity::PolityParams;
    use crate::word::{Heard, Suspicion};

    /// The fields that hold heap and are in a row of the account.
    const COUNTED: [&str; 33] = [
        "people",
        "households",
        "records",
        "chronicle",
        "unions",
        "index",
        "hh_index",
        "homes",
        "boat_fields",
        "across_fields",
        "shore",
        "places",
        "routes",
        "routes_old",
        "traces",
        "steps",
        "landmarks",
        "priors",
        "day_blocks",
        "day_blocks_before",
        "flows_gone",
        "firms",
        "day_hands",
        "ties",
        "polities",
        "order",
        "word",
        "opinion",
        "known_places",
        "contacts",
        "consigned_flows",
        "kept_flows",
        "firm_index",
    ];

    /// The fields that hold nothing beyond their own few bytes.
    const HOLD_NOTHING: [&str; 36] = [
        "next_trip",
        "settled_stale",
        "routes_rev",
        "route_counts",
        "view_counts",
        "homes_moved",
        "planning",
        "enact_span",
        "resolving",
        "day_blocks_day",
        "days_spread",
        "living_at",
        "fields_indexed",
        "buildings_indexed",
        "buildings_last",
        "fields_celled",
        "field_moves",
        "hire_counts",
        "children_indexed",
        "accounts_moved",
        "margins",
        "time_use",
        "dealt",
        "water_draws",
        "hearths_lit",
        "every_adult_deliberates",
        "participation_every",
        "keep_every_name",
        "giving_up_tally",
        "unwalked",
        "stop_trade_between",
        "errands_unwalked",
        "facilities_rev",
        "finding_pace",
        "enacted_works",
        "mill_trips",
    ];

    #[test]
    fn every_field_is_in_a_row_or_said_to_be_in_none() {
        let not_counted = Population::NOT_COUNTED.iter().flat_map(|(_, f)| *f);
        let sorted: Vec<&str> = COUNTED
            .iter()
            .chain(not_counted)
            .chain(&HOLD_NOTHING)
            .copied()
            .collect();
        for entry in POPULATION.fields {
            let times = sorted.iter().filter(|f| **f == entry.field).count();
            assert_eq!(
                times, 1,
                "`{}` is in {times} lists: count it in a row of Population::heap_bytes and name it \
                 in COUNTED; or name it in NOT_COUNTED, or in HOLD_NOTHING if it holds no list, \
                 map or text",
                entry.field
            );
        }
        for name in &sorted {
            assert!(
                POPULATION.fields.iter().any(|e| e.field == *name),
                "`{name}` is no field of the population"
            );
        }
        for entry in POPULATION.fields {
            let of = (entry.type_name)();
            let holds = ["alloc::", "collections::"].iter().any(|h| of.contains(h));
            assert!(
                !(holds && HOLD_NOTHING.contains(&entry.field)),
                "`{}` holds something: {of}",
                entry.field
            );
        }
    }

    fn id(n: u64) -> PermanentId {
        PermanentId::from_raw(n).expect("not zero")
    }

    fn row(people: &Population, name: &str) -> usize {
        let rows = people.heap_bytes();
        let found: Vec<usize> = rows.iter().filter(|r| r.0 == name).map(|r| r.1).collect();
        assert_eq!(found.len(), 1, "one row called `{name}`");
        found[0]
    }

    /// Fills `people` and holds that the row `name` alone grew, by at least `least` bytes and at
    /// most twice that and a little: lists take room ahead of need.
    fn grows(
        people: &mut Population,
        name: &str,
        least: usize,
        fill: impl FnOnce(&mut Population),
    ) {
        let before = people.heap_bytes();
        fill(people);
        for ((row, then), (_, now)) in before.into_iter().zip(people.heap_bytes()) {
            if row == name {
                let by = now - then;
                assert!(
                    (least..=2 * least + 1024).contains(&by),
                    "`{name}` grew by {by} bytes for {least} put in"
                );
            } else {
                assert_eq!(then, now, "`{row}` moved as `{name}` was filled");
            }
        }
    }

    #[test]
    fn filling_each_thing_grows_its_row_by_about_what_it_holds() {
        let now = SimTime::ZERO;
        let mut people = Population::new();
        assert!(people.heap_bytes().iter().all(|r| r.1 == 0), "empty");

        let moved = |flows: &mut Flows| (0..100).for_each(|g| flows.add(Flow::Got, g, 1.0));
        // A counter is a kind, a good and an amount.
        grows(&mut people, "flow counters", 300 * 16, |p| {
            moved(&mut p.flows_gone);
            moved(&mut p.kept_flows);
            moved(&mut p.consigned_flows);
        });

        let sold = |good| Entry {
            at: now,
            kind: BookKind::Sold,
            good,
            amount: 1.0,
            other: None,
        };
        let firm = size_of::<Firm>()
            + 81 * size_of::<f64>()
            + 200 * (size_of::<Entry>() + size_of::<(BookKind, u16, f32)>());
        grows(&mut people, "firms", firm, |p| {
            let mut f = Firm::new(id(1), id(2), id(3), None, 0, 81, now);
            (0..200).for_each(|g| f.books.record(sold(g), 1.0, 1000));
            p.firms.push(f);
        });
        // What its goods did is with the other counters.
        grows(&mut people, "flow counters", 100 * 16, |p| {
            moved(&mut p.firms[0].flows)
        });
        // Who worked at each on a household-resolved day, and the room of the map of them.
        let hands = 300 * size_of::<Handle<Person>>() + size_of::<(PermanentId, DayHands)>();
        grows(&mut people, "firms", hands, |p| {
            let of = p.day_hands.entry(id(1)).or_default();
            (0..300).for_each(|n| of.worked(Handle::from_raw_parts(n, 0), 1));
        });

        let polity = size_of::<Polity>() + 500 * size_of::<PermanentId>();
        grows(
            &mut people,
            "polities, their laws and elections",
            polity,
            |p| {
                let mut one = Polity::found(id(4), id(5), now, &PolityParams::core());
                one.banks_failed = (1..=500).map(id).collect();
                p.polities.push(one);
            },
        );

        grows(&mut people, "word", 900 * size_of::<Heard>(), |p| {
            for holder in 1..=3 {
                for claim in 1..=300 {
                    p.word.hear(id(holder), claim, 0, None, None);
                }
            }
        });
        grows(&mut people, "word", 100 * size_of::<Suspicion>(), |p| {
            p.word.suspicions.reserve_exact(100)
        });

        grows(&mut people, "opinion", 400 * size_of::<Position>(), |p| {
            for policy in 0..400 {
                p.opinion.insert(Position {
                    holder: id(1),
                    policy,
                    x: 0.5,
                    anchor: 0.5,
                    salience: 0.3,
                    since: 0,
                    heard: 0,
                });
            }
        });

        let known = 50 * size_of::<KnownPlace>() + 50 * size_of::<KnownExit>();
        grows(&mut people, "places and ways out known", known, |p| {
            let places = Vec::with_capacity(50);
            p.known_places.known.insert(id(1), places);
            p.known_places.exits.insert(id(1), Vec::with_capacity(50));
        });

        let loans = 40 * size_of::<crate::credit::Claim>();
        grows(
            &mut people,
            "takings, cases, bands, debts and coin",
            loans,
            |p| p.order.credit.claims.reserve_exact(40),
        );
        let couples = 60 * size_of::<crate::history::Union>();
        grows(&mut people, "unions", couples, |p| {
            p.unions.reserve_exact(60)
        });
        assert_eq!(row(&people, "decision receipts"), 0, "nobody has chosen");
    }

    #[test]
    fn a_receipt_is_counted_with_every_consideration_it_lists() {
        let term = Term {
            reason: Reason::Hunger,
            points: 1.0,
        };
        let scored = |n: usize| Scored {
            def: 0,
            target: Target::None,
            total: 1.0,
            terms: vec![term; n],
        };
        let mut kept = VecDeque::from([Receipt {
            at: SimTime::ZERO,
            chosen: scored(9),
            runner_up: None,
            others: vec![(1, 0.5); 4],
            excluded: vec![(2, Reason::Sleep); 3],
            probability: 0.5,
            temperature: 1.0,
            needs: [0.0; 5],
        }]);
        let lists = 4 * size_of::<(u16, f32)>() + 3 * size_of::<(u16, Reason)>();
        let one = ring(&kept) + 9 * size_of::<Term>() + lists;
        assert_eq!(receipts(&kept), one);
        kept[0].runner_up = Some(scored(7));
        assert_eq!(receipts(&kept), one + 7 * size_of::<Term>());
    }
}
