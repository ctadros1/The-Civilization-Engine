//! Crafts pass between families (slice B19): whom a household asks to teach a craft it cannot do,
//! who agrees and for what, who refuses and why, who is sent, how news of a craft goes about
//! without anyone knowing it the sooner, what two households find between them, and what a record
//! keeps.

use std::path::Path;
use std::sync::OnceLock;

use civ_agents::ChronicleKind;
use civ_agents::better::LEAST_HOURS;
use civ_agents::crime::{Belief, Incident, KnownAmount, Outcome, Source};
use civ_agents::firm::Firm;
use civ_agents::history::{Span, render};
use civ_agents::knowledge::Enrolment;
use civ_agents::ledger::{Channel, Trade};
use civ_agents::params::{Answers, Behavior, Better, Hazard};
use civ_agents::person::KnowSource;
use civ_agents::polity::{self, IssueKind, Law, LawStatus, PolicyKind};
use civ_agents::tallies::Look;
use civ_agents::ties::Act;
use civ_content::ContentRegistry;
use civ_core::PermanentId;
use civ_schema::wire;
use civ_sim::frames::facts::rows;
use civ_sim::frames::people::teaching_words;
use civ_sim::persist;
use civ_sim::{NewWorld, Sim};
use commons_persist::{SaveDir, SaveKind};

/// The core content, with pottery learnt in three hours, and nobody moved to ask for lessons by a
/// trouble or by curiosity: a scene about either says so, and the rest are about what they set up.
fn content() -> &'static ContentRegistry {
    static CONTENT: OnceLock<ContentRegistry> = OnceLock::new();
    CONTENT.get_or_init(|| {
        let root = civ_content::find_content_root(Path::new(env!("CARGO_MANIFEST_DIR")))
            .expect("content/ is above the crate");
        let mut registry = civ_content::load(&root)
            .registry
            .expect("the core content loads");
        let pottery = registry
            .catalog
            .technique_index("core:technique/pottery")
            .expect("pottery");
        registry.catalog.techniques[pottery].learn_h = 3.0;
        let trying = &mut registry.people.params.knowledge.trying;
        trying.curious_share = 0.0;
        trying.least_share = f64::INFINITY;
        trying.least_work_share = f64::INFINITY;
        registry
    })
}

/// A settlement where one person alone can make pots, and a household that has twice bought pots
/// of a pedlar who cannot make them either.
struct Scene {
    sim: Sim,
    settlement: PermanentId,
    pottery: usize,
    pot: u16,
    /// The household that would learn, and its people: the grown first, its children last.
    home: PermanentId,
    members: Vec<PermanentId>,
    /// The potter and their household.
    potter: PermanentId,
    makers: PermanentId,
    /// The household that sold the pots.
    pedlar: PermanentId,
}

const YEAR_MIN: i64 = 365 * 24 * 60;

/// The scene, two days in, with the last `children` of the learning household twelve years old,
/// eleven and so on, and the rest thirty; lived household by household where `resolved`.
fn scene(children: usize, resolved: bool) -> Scene {
    scene_of(children, resolved, 0)
}

/// [`scene`] with a band of `band` people, or of the preset's size for 0.
fn scene_of(children: usize, resolved: bool, band: u32) -> Scene {
    let mut sim = Sim::create_for_tests(
        &NewWorld {
            name: "Learning".to_owned(),
            seed: 3,
            preset_id: "core:worldgen/river_valley".to_owned(),
            size_cells: 512,
            band_size: band,
            neighbours: Vec::new(),
            neighbours_known: false,
            start_id: String::new(),
            cultures: Vec::new(),
            regime_id: String::new(),
        },
        content(),
        [7; 16],
    )
    .expect("generates");
    sim.advance_to_midnight().expect("advances");
    if resolved {
        let all: Vec<PermanentId> = sim.land().settlements.iter().map(|s| s.id).collect();
        sim.set_household_resolved(all);
        sim.advance_minutes(1).expect("advances");
    }
    sim.advance_to_midnight().expect("advances");
    assert_eq!(!sim.household_resolved().is_empty(), resolved);
    let catalog = &sim.rules().catalog;
    let pottery = catalog
        .technique_index("core:technique/pottery")
        .expect("pottery");
    let pot = good(&sim, "core:good/pot");
    let settlement = sim.land().settlements[0].id;
    let now = sim.now();
    let mut homes: Vec<(PermanentId, Vec<PermanentId>)> = sim
        .people()
        .households
        .iter()
        .filter(|(_, x)| x.settlement == Some(settlement) && !x.members.is_empty())
        .map(|(_, x)| (x.id, x.members.clone()))
        .collect();
    let at = homes
        .iter()
        .position(|(_, m)| m.len() > children.max(1))
        .expect("a household large enough");
    let (home, members) = homes.remove(at);
    let grown = |who: &PermanentId| {
        sim.people()
            .person(*who)
            .is_some_and(|p| (20.0..60.0).contains(&p.age_years(now)))
    };
    let at = homes
        .iter()
        .position(|(_, m)| m.iter().any(grown))
        .expect("a household with someone grown");
    let (makers, theirs) = homes.remove(at);
    let potter = *theirs.iter().find(|m| grown(m)).expect("someone grown");
    let pedlar = homes.first().expect("a third household").0;
    let pop = sim.people_mut_for_tests();
    for (_, p) in pop.people.iter_mut() {
        if p.id == potter {
            p.come_to_know(pottery, KnowSource::Founder, now);
        } else {
            p.knows.retain(|k| usize::from(k.technique) != pottery);
        }
        if let Some(i) = members.iter().position(|&m| m == p.id) {
            let child = (i + children).checked_sub(members.len());
            let years = child.map_or(30, |n| 12 - n as i64);
            p.born = now.plus_minutes(-years * YEAR_MIN);
            if let Some(r) = pop.records.get_mut(&p.id) {
                r.born = p.born;
            }
        }
    }
    // The two days lived say nothing of how busy they are.
    for (_, x) in pop.households.iter_mut() {
        if x.id == home {
            x.tallies = Default::default();
        }
    }
    let mut scene = Scene {
        sim,
        settlement,
        pottery,
        pot,
        home,
        members,
        potter,
        makers,
        pedlar,
    };
    scene.sold(pedlar, home, pot, 2);
    scene
}

fn good(sim: &Sim, id: &str) -> u16 {
    sim.rules()
        .catalog
        .goods
        .iter()
        .position(|g| g.id == id)
        .expect("the good") as u16
}

impl Scene {
    /// The market remembers `times` sales of `good` by `seller` to `buyer`.
    fn sold(&mut self, seller: PermanentId, buyer: PermanentId, good: u16, times: usize) {
        let (at, settlement) = (self.sim.now(), self.settlement);
        let market = self
            .sim
            .people_mut_for_tests()
            .markets
            .iter_mut()
            .find(|m| m.settlement == settlement)
            .expect("a market");
        for _ in 0..times {
            market.recent.push_back(Trade {
                at,
                seller,
                buyer,
                good,
                units: 1.0,
                payment: 0,
                paid: 1.0,
                channel: Channel::Barter,
                from: None,
            });
        }
    }

    /// The potter and the first of the learning household are good friends.
    fn befriend(&mut self) {
        let (a, b) = (self.potter, self.members[0]);
        self.sim.with_ctx_for_tests(|pop, ctx| {
            for _ in 0..4 {
                pop.note_tie_for_tests(ctx, a, b, Act::Traded, 1.0);
                pop.note_tie_for_tests(ctx, b, a, Act::Traded, 1.0);
            }
        });
    }

    fn review(&mut self) {
        let home = self.home;
        self.sim
            .with_ctx_for_tests(|pop, ctx| pop.review_enrolment_for_tests(ctx, home));
    }

    fn enrolments(&self) -> &[Enrolment] {
        &self.sim.people().enrolments
    }

    /// The learning household holds `days` of food in grain and nothing else.
    fn feed(&mut self, days: f64) {
        self.feed_home(self.home, days);
    }

    /// Household `home` holds `days` of food in grain and nothing else.
    fn feed_home(&mut self, home: PermanentId, days: f64) {
        let grain = usize::from(good(&self.sim, "core:good/grain"));
        let rules = self.sim.rules();
        let each = rules.people.household.daily_kcal_per_person;
        let kg = days * each / rules.catalog.goods[grain].kcal_per_kg;
        for (_, x) in self.sim.people_mut_for_tests().households.iter_mut() {
            if x.id == home {
                x.stores.fill(0.0);
                x.stores[grain] = kg * x.members.len() as f64;
            }
        }
    }

    /// The food paid in fees so far, kcal.
    fn fees_paid(&self) -> f64 {
        let goods = &self.sim.rules().catalog.goods;
        (0..goods.len())
            .map(|g| self.sim.people().transfers.get(Channel::Fee, g) * goods[g].kcal_per_kg)
            .sum()
    }

    /// The learning household's youngest is enrolled with the potter since today, for a fee of
    /// `fee_kcal` a lesson; returns them.
    fn enrolled(&mut self, fee_kcal: f64) -> PermanentId {
        let child = *self.members.last().expect("a child");
        let e = Enrolment {
            teacher: self.potter,
            learner: child,
            technique: self.pottery as u16,
            fee_kcal: fee_kcal as f32,
            payer: self.home,
            since: self.sim.now().day_index(),
            paid: -1,
        };
        self.sim.people_mut_for_tests().enrolments.push(e);
        child
    }

    /// Hours `who` has toward pottery.
    fn hours_of(&self, who: PermanentId) -> f64 {
        let p = self.sim.people().person(who).expect("alive");
        p.know(self.pottery).map_or(0.0, |k| f64::from(k.hours))
    }

    /// Lives on until `who` knows pottery, ten days at most, and says how they came to.
    fn learns(&mut self, who: PermanentId) -> Option<KnowSource> {
        for _ in 0..10 {
            self.sim.advance_minutes(24 * 60).expect("advances");
            let p = self.sim.people().person(who).expect("alive");
            if let Some(k) = p.know(self.pottery).filter(|k| k.known) {
                return Some(k.source);
            }
        }
        None
    }

    /// Whether the chronicle tells that `who` learnt a craft from the potter.
    fn told(&self, who: PermanentId) -> bool {
        self.sim
            .people()
            .chronicle
            .iter()
            .any(|e| e.kind == ChronicleKind::TechniqueLearned && e.people == [who, self.potter])
    }

    /// Nobody was enrolled, and the page of `who` says that the potter would not teach it and
    /// `why`. A refusal is no want of a fee, so no school is asked for.
    fn refused(&self, who: PermanentId, why: &str) {
        assert!(self.enrolments().is_empty(), "{:?}", self.enrolments());
        assert!(self.sim.people().untaught.is_empty());
        let words = teaching_words(&self.sim, who);
        let name = self.sim.people().name_of(self.potter);
        assert!(
            words.starts_with("Would learn ") && words.ends_with(&format!(": {name} {why}")),
            "{words}"
        );
    }
}

/// A child is sent to a friend of the household who knows the craft, though the friend sold it
/// nothing, and learns it for a fee less than a stranger's; in both resolutions.
#[test]
fn a_neighbours_child_learns_a_craft_of_a_friend_of_the_household() {
    for resolved in [false, true] {
        let mut s = scene(1, resolved);
        s.befriend();
        s.review();
        let child = *s.members.last().expect("a child");
        let e = *s.enrolments().first().expect("enrolled");
        assert_eq!(
            (e.learner, e.teacher, e.payer, usize::from(e.technique)),
            (child, s.potter, s.home, s.pottery),
            "resolved {resolved}"
        );
        let daily = s.sim.rules().people.household.daily_kcal_per_person;
        let whole = 0.5 * s.members.len() as f64 * daily;
        let fee = f64::from(e.fee_kcal);
        assert!(fee > 0.0 && fee < whole, "{fee} of {whole}");
        assert_eq!(
            s.learns(child),
            Some(KnowSource::Taught(s.potter)),
            "resolved {resolved}"
        );
        assert!(s.told(child), "resolved {resolved}: the chronicle tells it");
        // The potter's page and their household's say whom they taught.
        let name = s.sim.people().name_of(child);
        for (subject, id) in [
            (wire::FactSubject::Person, s.potter),
            (wire::FactSubject::Household, s.makers),
        ] {
            let taught = rows(&s.sim, subject, id.get()).expect("rows");
            let taught = taught.iter().find(|r| r.key == "taught").expect("taught");
            assert!(taught.value.ends_with(&format!(" to {name}")), "{taught:?}");
        }
        assert!(s.enrolments().is_empty(), "the lessons are over");
        let paid = s.fees_paid();
        assert!(paid >= fee - 1.0, "resolved {resolved}: {paid} of {fee}");
    }
}

/// A household with no child to send sends someone grown; in both resolutions.
#[test]
fn a_grown_friend_learns_a_craft() {
    for resolved in [false, true] {
        let mut s = scene(0, resolved);
        s.befriend();
        s.review();
        let e = *s.enrolments().first().expect("enrolled");
        assert_eq!((e.teacher, e.payer), (s.potter, s.home));
        assert!(s.members.contains(&e.learner));
        assert_eq!(
            s.learns(e.learner),
            Some(KnowSource::Taught(s.potter)),
            "resolved {resolved}"
        );
        assert!(s.told(e.learner), "resolved {resolved}");
    }
}

/// A friend who lives by selling pots will not teach a rival, and the page says why; their own
/// kin they teach for nothing.
#[test]
fn a_household_that_lives_by_a_craft_refuses_a_rival_and_teaches_its_kin() {
    let mut s = scene(1, false);
    s.befriend();
    let (makers, pedlar, pot) = (s.makers, s.pedlar, s.pot);
    s.sold(makers, pedlar, pot, 40);
    s.review();
    let child = *s.members.last().expect("a child");
    s.refused(child, "lives by selling what it makes");
    // The page says the same while the index of kin waits to be worked out, as after a load.
    s.sim.people_mut_for_tests().forget_kin();
    s.refused(child, "lives by selling what it makes");
    // The same child, the potter's own: no refusal, before the index is worked out or after.
    let potter = s.potter;
    let pop = s.sim.people_mut_for_tests();
    pop.records.get_mut(&child).expect("a record").mother = Some(potter);
    pop.forget_kin();
    assert_eq!(teaching_words(&s.sim, child), "");
    s.review();
    let e = *s.enrolments().first().expect("enrolled");
    assert_eq!((e.teacher, e.learner, e.fee_kcal), (potter, child, 0.0));
}

/// Whoever the potter's household believes took from it is not taught, friend or not.
#[test]
fn a_household_believed_to_have_taken_food_is_not_taught() {
    let mut s = scene(1, false);
    s.befriend();
    let (now, day) = (s.sim.now(), s.sim.now().day_index());
    let (actor, holder, target) = (s.members[0], s.potter, s.makers);
    let order = &mut s.sim.people_mut_for_tests().order;
    let id = order.incidents.last().map_or(1, |i| i.id + 1);
    order.incidents.push(Incident {
        id,
        at: now,
        actor,
        actor_household: s.home,
        target,
        place: (0.0, 0.0),
        outcome: Outcome::Taken,
        goods: Vec::new(),
        kcal: 5_000.0,
        seen_by: Vec::new(),
        noticed: true,
        food_days: f32::NAN,
        richer: f32::NAN,
        across: None,
    });
    order.amounts.push(KnownAmount {
        household: target,
        incident: id,
        kcal: 5_000.0,
        lost: true,
        day,
    });
    s.sim.with_ctx_for_tests(|pop, ctx| {
        pop.come_to_believe_for_tests(
            ctx,
            Belief {
                holder,
                incident: id,
                taker: Some(actor),
                source: Source::Told,
                from: None,
                origin: None,
                day,
            },
        );
    });
    s.review();
    let child = *s.members.last().expect("a child");
    s.refused(child, "believes one of them took what was not theirs");
}

/// Two days' neighbours who are neither kin, friends nor trade partners teach nobody.
#[test]
fn with_no_tie_there_is_no_lesson() {
    let mut s = scene(1, false);
    s.review();
    assert!(s.enrolments().is_empty(), "{:?}", s.enrolments());
    assert!(s.sim.people().untaught.is_empty());
    let child = *s.members.last().expect("a child");
    let words = teaching_words(&s.sim, child);
    assert!(
        words.is_empty() || words.ends_with("hardly knows them"),
        "{words}"
    );
}

/// What a workshop sells is its owners' trade: they are asked, and live by it. What a household
/// buys at its own workshop asks for no lesson.
#[test]
fn a_workshops_sales_are_its_owners_and_ones_own_ask_for_nothing() {
    for own in [false, true] {
        let mut s = scene(1, false);
        let id = s.sim.allocate_id_for_tests();
        let owner = if own { s.home } else { s.makers };
        let (settlement, now, pot, home) = (s.settlement, s.sim.now(), s.pot, s.home);
        let goods = s.sim.rules().catalog.goods.len();
        let pop = s.sim.people_mut_for_tests();
        let founder = pop.household(owner).expect("it").members[0];
        pop.firms.push(Firm::new(
            id,
            owner,
            founder,
            Some(settlement),
            pot,
            goods,
            now,
        ));
        for m in &mut pop.markets {
            m.recent.clear();
        }
        let pedlar = s.pedlar;
        s.sold(id, home, pot, 2);
        s.sold(id, pedlar, pot, 10);
        s.review();
        let child = *s.members.last().expect("a child");
        if own {
            assert!(s.enrolments().is_empty());
            assert_eq!(teaching_words(&s.sim, child), "");
        } else {
            s.refused(child, "lives by selling what it makes");
        }
    }
}

impl Scene {
    /// Nothing the learning household has bought, holds or lacks would send it for lessons, it has
    /// heard of no craft it does not know, and pottery is all its friends the potters could teach.
    fn nothing_asks(&mut self) {
        self.feed(5_000.0);
        let (makers, pottery) = (self.makers, self.pottery);
        let pop = self.sim.people_mut_for_tests();
        for m in &mut pop.markets {
            m.recent.clear();
        }
        for (_, p) in pop.people.iter_mut() {
            if p.household == makers {
                p.knows.retain(|k| usize::from(k.technique) == pottery);
            } else {
                p.knows.retain(|k| k.known);
            }
        }
    }
}

/// A trouble hard enough to set people trying to find a way out of it moves them to ask whoever
/// knows one, too (slice B19, step 9): with nothing bought and nothing wanting, a hungry household
/// sends its child to learn what might ease hunger, and one that is not hungry sends nobody.
#[test]
fn a_trouble_sends_a_household_for_lessons() {
    for hungry in [0.0, 1.0] {
        let mut s = scene(1, false);
        s.befriend();
        s.nothing_asks();
        let pottery = s.pottery;
        let rules = s.sim.rules_mut_for_tests().expect("rules of its own");
        rules.people.knowledge.trying.least_share = 0.05;
        for (t, d) in rules.catalog.techniques.iter_mut().enumerate() {
            d.answers_spoilage.clear();
            d.answers = Answers::default();
            if t == pottery {
                d.answers.hazards.push(Hazard::Hunger);
            }
        }
        let (home, day) = (s.home, s.sim.now().day_index());
        for (_, x) in s.sim.people_mut_for_tests().households.iter_mut() {
            if x.id == home {
                let look = Look {
                    hungry,
                    ..Look::default()
                };
                x.tallies.looked(day, &look);
            }
        }
        s.review();
        let sent: Vec<_> = s
            .enrolments()
            .iter()
            .map(|e| (e.teacher, e.learner))
            .collect();
        let child = *s.members.last().expect("a child");
        let expected = if hungry > 0.0 {
            vec![(s.potter, child)]
        } else {
            Vec::new()
        };
        assert_eq!(sent, expected, "hungry {hungry}");
    }
}

/// What else a household sees of its own life sends it for lessons (slice B19): a tool it holds and
/// could not make again, a good it has gone without for a season, and work another way would take in
/// far fewer hours; and nobody is sent where none of the three is so, nor where their place has
/// long practised the slow way and has become nearly as quick at it (slice B14a).
#[test]
fn a_tool_a_lack_and_a_slow_way_of_working_send_a_household_for_lessons() {
    for cause in ["none", "holds", "lacks", "slow", "practised"] {
        let mut s = scene(1, false);
        s.befriend();
        s.nothing_asks();
        let craft = match cause {
            "holds" => "core:technique/knapping",
            "slow" | "practised" => "core:technique/rotary_quern",
            _ => "core:technique/pottery",
        };
        let craft = s.sim.rules().catalog.technique_index(craft).expect(craft);
        // A lack is felt, and no other trouble moves anybody.
        let rules = s.sim.rules_mut_for_tests().expect("rules of its own");
        rules.people.knowledge.trying.least_share = 0.05;
        for d in &mut rules.catalog.techniques {
            d.answers_spoilage.clear();
            d.answers = Answers::default();
        }
        // Here the quern's work gets better with a place's practice, by the most any may.
        let quern = rules
            .catalog
            .technique_index("core:technique/quern_grinding");
        let quern = quern.expect("grinding at a quern");
        rules.catalog.techniques[quern].better = Some(Better {
            half_h: 100.0,
            least_hours: LEAST_HOURS,
        });
        let grinding = rules
            .catalog
            .activities
            .iter()
            .position(|a| a.id == "core:activity/grind_grain")
            .expect("grinding") as u16;
        // The potter knows the craft, and nobody of the learning household does.
        let (now, home, potter, pot) = (s.sim.now(), s.home, s.potter, s.pot);
        let (day, place) = (now.day_index(), s.settlement);
        let sickle = usize::from(good(&s.sim, "core:good/sickle"));
        let pop = s.sim.people_mut_for_tests();
        if cause == "practised" {
            pop.levels.rows.insert((place, quern as u16), 10_000.0);
        }
        for (_, p) in pop.people.iter_mut() {
            if s.members.contains(&p.id) {
                p.knows.retain(|k| usize::from(k.technique) != craft);
            } else if p.id == potter {
                p.come_to_know(craft, KnowSource::Founder, now);
            }
        }
        for (_, x) in pop.households.iter_mut().filter(|(_, x)| x.id == home) {
            if cause == "holds" {
                x.stores[sickle] = 1.0;
            }
            let lacked = if cause == "lacks" {
                vec![pot]
            } else {
                Vec::new()
            };
            let look = Look {
                lacked,
                ..Look::default()
            };
            // Ten weeks, some of each day of them at the quern.
            (0..10).for_each(|_| x.tallies.looked(day, &look));
            if cause == "slow" || cause == "practised" {
                x.tallies.worked(day, grinding, 100.0);
            }
        }
        s.review();
        let sent: Vec<_> = s
            .enrolments()
            .iter()
            .map(|e| (e.teacher, e.learner, usize::from(e.technique)))
            .collect();
        let child = *s.members.last().expect("a child");
        let expected = if cause == "none" || cause == "practised" {
            Vec::new()
        } else {
            vec![(potter, child, craft)]
        };
        assert_eq!(sent, expected, "{cause}");
    }
}

/// Curiosity alone sends someone to learn a craft they have heard of (slice B19, step 9), in the
/// share of reviews the content gives it, and nobody for one no member has heard of.
#[test]
fn curiosity_sends_someone_after_a_craft_they_have_heard_of() {
    for (share, heard, sent) in [(1.0, true, 1), (1.0, false, 0), (0.0, true, 0)] {
        let mut s = scene(1, false);
        s.befriend();
        s.nothing_asks();
        let trying = &mut s
            .sim
            .rules_mut_for_tests()
            .expect("rules of its own")
            .people
            .knowledge
            .trying;
        trying.curious_share = share;
        let (now, pottery, potter, grown) = (s.sim.now(), s.pottery, s.potter, s.members[0]);
        if heard {
            for (_, p) in s.sim.people_mut_for_tests().people.iter_mut() {
                if p.id == grown {
                    p.hear_of(pottery, KnowSource::Taught(potter), now);
                }
            }
        }
        s.review();
        assert_eq!(s.enrolments().len(), sent, "share {share}, heard {heard}");
        assert!(
            s.enrolments()
                .iter()
                .all(|e| e.teacher == potter && usize::from(e.technique) == pottery)
        );
    }
}

/// Whoever thinks ill of a household does not teach it, though they sold it what the craft makes.
#[test]
fn one_who_thinks_ill_of_a_household_does_not_teach_it() {
    let mut s = scene(1, false);
    let (makers, home, pot) = (s.makers, s.home, s.pot);
    s.sold(makers, home, pot, 2);
    let (potter, other) = (s.potter, s.members[0]);
    s.sim.with_ctx_for_tests(|pop, ctx| {
        pop.note_tie_for_tests(ctx, potter, other, Act::RefusedRestitution, 1.0);
    });
    s.review();
    let child = *s.members.last().expect("a child");
    s.refused(child, "thinks ill of them");
}

/// A friend who lives farther off than anyone walks to a lesson is not asked.
#[test]
fn a_lesson_is_asked_for_only_within_its_walk() {
    let mut s = scene(1, false);
    s.befriend();
    let rules = s.sim.rules_mut_for_tests().expect("rules of its own");
    let study = rules.catalog.activities.iter_mut();
    let study = study.filter(|a| a.behavior == Behavior::Study);
    let walks: Vec<u32> = study
        .map(|a| std::mem::replace(&mut a.max_walk_minutes, 0))
        .collect();
    assert!(walks.iter().all(|&w| w > 0) && walks.len() == 1);
    s.review();
    assert!(s.enrolments().is_empty(), "{:?}", s.enrolments());
}

/// Twelve homes besides kin are asked at most, the best regarded first: a friend who would teach is
/// found behind eleven who live by the craft and refuse, and not behind twelve.
#[test]
fn a_household_asks_twelve_homes_at_most() {
    for (before, sent) in [(11, 1), (12, 0)] {
        let mut s = scene_of(1, false, 100);
        s.nothing_asks();
        // The learning household bought pots of one who does not make them.
        let (home, pedlar, pot, pottery) = (s.home, s.pedlar, s.pot, s.pottery);
        s.sold(pedlar, home, pot, 2);
        // Nobody is anybody's kin.
        let pop = s.sim.people_mut_for_tests();
        for r in pop.records.values_mut() {
            (r.mother, r.father) = (None, None);
        }
        pop.forget_kin();
        // In each of the other homes someone knows the craft; all but the last live by it.
        let (now, settlement) = (s.sim.now(), s.settlement);
        let potters: Vec<(PermanentId, PermanentId)> = s
            .sim
            .people()
            .households
            .iter()
            .filter(|(_, x)| x.settlement == Some(settlement) && ![home, pedlar].contains(&x.id))
            .filter_map(|(_, x)| Some((x.id, *x.members.first()?)))
            .take(before + 1)
            .collect();
        assert_eq!(potters.len(), before + 1, "homes enough");
        for (_, p) in s.sim.people_mut_for_tests().people.iter_mut() {
            p.knows.retain(|k| usize::from(k.technique) != pottery);
            if potters.iter().any(|&(_, q)| q == p.id) {
                p.born = now.plus_minutes(-30 * YEAR_MIN);
                p.come_to_know(pottery, KnowSource::Founder, now);
            }
        }
        for &(o, _) in &potters[..before] {
            s.sold(o, pedlar, pot, 100);
        }
        // The later in the row, the less they and the household think of each other.
        let member = s.members[0];
        s.sim.with_ctx_for_tests(|pop, ctx| {
            for (i, &(_, q)) in potters.iter().enumerate() {
                for _ in 0..(20 - i) {
                    pop.note_tie_for_tests(ctx, member, q, Act::Traded, 1.0);
                    pop.note_tie_for_tests(ctx, q, member, Act::Traded, 1.0);
                }
            }
        });
        s.review();
        let taught_by: Vec<PermanentId> = s.enrolments().iter().map(|e| e.teacher).collect();
        assert_eq!(taught_by.len(), sent, "behind {before}: {taught_by:?}");
        assert!(taught_by.iter().all(|&t| t == potters[before].1));
    }
}

/// Of several answers to one trouble that a friend could teach, each is the first for some
/// households, whatever content lists first, and one answer the fewer changes nothing for those who
/// chose another (slice B19).
#[test]
fn households_with_one_trouble_choose_among_its_answers() {
    let mut s = scene(1, false);
    s.nothing_asks();
    let answers = ["clean_hands", "settling", "vaccination"].map(|t| {
        let id = format!("core:technique/{t}");
        s.sim.rules().catalog.technique_index(&id).expect("it")
    });
    let rules = s.sim.rules_mut_for_tests().expect("rules of its own");
    rules.people.knowledge.trying.least_share = 0.05;
    let (settlement, makers, potter) = (s.settlement, s.makers, s.potter);
    let homes: Vec<(PermanentId, PermanentId)> = s
        .sim
        .people()
        .households
        .iter()
        .filter(|(_, x)| x.settlement == Some(settlement) && x.id != makers)
        .filter_map(|(_, x)| Some((x.id, *x.members.first()?)))
        .collect();
    s.sim.with_ctx_for_tests(|pop, ctx| {
        for &(_, m) in &homes {
            for _ in 0..4 {
                pop.note_tie_for_tests(ctx, potter, m, Act::Traded, 1.0);
                pop.note_tie_for_tests(ctx, m, potter, Act::Traded, 1.0);
            }
        }
    });
    // Food for one learner, and not for two.
    for &(h, _) in &homes {
        s.feed_home(h, 20.0);
    }
    let (now, day) = (s.sim.now(), s.sim.now().day_index());
    let ill = Look {
        ill: 1.0,
        ..Look::default()
    };
    for (_, x) in s.sim.people_mut_for_tests().households.iter_mut() {
        x.tallies = Default::default();
        x.tallies.looked(day, &ill);
    }
    let mut chosen = |known: &[usize]| -> Vec<Option<usize>> {
        for (_, p) in s.sim.people_mut_for_tests().people.iter_mut() {
            p.knows
                .retain(|k| !answers.contains(&usize::from(k.technique)));
            if p.id == potter {
                for &t in known {
                    p.come_to_know(t, KnowSource::Founder, now);
                }
            }
        }
        homes
            .iter()
            .map(|&(h, _)| {
                s.sim.people_mut_for_tests().enrolments.clear();
                s.sim
                    .with_ctx_for_tests(|pop, ctx| pop.review_enrolment_for_tests(ctx, h));
                let sent = &s.sim.people().enrolments;
                assert!(sent.len() <= 1, "{sent:?}");
                sent.first().map(|e| usize::from(e.technique))
            })
            .collect()
    };
    let of_three = chosen(&answers);
    let times = |t: usize| of_three.iter().filter(|&&c| c == Some(t)).count();
    let each = answers.map(times);
    assert!(
        each.iter().sum::<usize>() >= 6,
        "homes enough: {of_three:?}"
    );
    assert!(
        each.iter().filter(|&&n| n > 0).count() >= 2,
        "one answer is everyone's first: {each:?}"
    );
    // The friend knows one the fewer, the first that content lists.
    let of_two = chosen(&answers[1..]);
    for (three, two) in of_three.iter().zip(&of_two) {
        if *three == Some(answers[0]) {
            assert!(two.is_some_and(|t| answers[1..].contains(&t)));
        } else {
            assert_eq!(three, two);
        }
    }
}

/// A second child is sent for a second craft where there is food for both, and not where there is
/// food for one, nor where its people have no hands to spare, nor with its harvest at hand.
#[test]
fn a_household_sends_a_second_learner_only_with_the_food_and_hands_for_it() {
    for (days, busy, ripe, sent) in [
        (20.0, false, false, 1),
        (5_000.0, false, false, 2),
        (5_000.0, true, false, 1),
        (5_000.0, false, true, 1),
    ] {
        let mut s = scene(2, false);
        s.befriend();
        let knapping = s
            .sim
            .rules()
            .catalog
            .technique_index("core:technique/knapping")
            .expect("knapping");
        // The pedlar's household knaps, and sold the sickle it made; the learners' cannot.
        let now = s.sim.now();
        let knapper = s
            .sim
            .people()
            .household(s.pedlar)
            .expect("the pedlar's household")
            .members[0];
        for (_, p) in s.sim.people_mut_for_tests().people.iter_mut() {
            if s.members.contains(&p.id) {
                p.knows.retain(|k| usize::from(k.technique) != knapping);
            } else if p.id == knapper {
                p.born = now.plus_minutes(-30 * YEAR_MIN);
                p.come_to_know(knapping, KnowSource::Founder, now);
            }
        }
        let sickle = good(&s.sim, "core:good/sickle");
        let (pedlar, home) = (s.pedlar, s.home);
        s.sold(pedlar, home, sickle, 1);
        s.feed(days);
        if busy {
            let day = now.day_index();
            for (_, x) in s.sim.people_mut_for_tests().households.iter_mut() {
                if x.id == home {
                    x.tallies.looked(day, &Look::default());
                    x.tallies.worked(day, 0, 1_000.0);
                }
            }
        }
        if ripe {
            // Whatever is sown today comes in within the fortnight.
            let rules = s.sim.rules_mut_for_tests().expect("rules of its own");
            let crop = rules.people.farm.crop;
            let crop = &mut rules.catalog.crops[crop];
            (crop.sow_from_day, crop.sow_until_day, crop.grow_days) = (0, 365, 7);
        }
        s.review();
        let crafts: Vec<usize> = s
            .enrolments()
            .iter()
            .map(|e| usize::from(e.technique))
            .collect();
        assert_eq!(
            crafts.len(),
            sent,
            "with {days} days of food, busy {busy}, ripe {ripe}: {crafts:?}"
        );
        let mut learners: Vec<PermanentId> = s.enrolments().iter().map(|e| e.learner).collect();
        learners.sort_unstable();
        learners.dedup();
        assert_eq!(learners.len(), sent, "each a learner of their own");
    }
}

/// Where an office is paid that asks letters, a child still free is sent for them beside the one
/// sent for a craft, where the household has the food for both; where it has not, the craft comes
/// first (slice B19).
#[test]
fn letters_are_learnt_beside_a_craft_where_there_is_food_for_both() {
    for (days, both) in [(5_000.0, true), (20.0, false)] {
        let mut s = scene(2, false);
        s.befriend();
        let index = |id: &str| s.sim.rules().catalog.technique_index(id).expect(id);
        let letters = [
            "core:technique/reckoning",
            "core:technique/reading",
            "core:technique/writing",
        ]
        .map(index);
        // The potter writes down the sick, and work done in common is paid.
        let now = s.sim.now();
        for (_, p) in s.sim.people_mut_for_tests().people.iter_mut() {
            p.knows
                .retain(|k| !letters.contains(&usize::from(k.technique)));
            if p.id == s.potter {
                for t in letters {
                    p.come_to_know(t, KnowSource::Observer, now);
                }
            }
        }
        let register = s
            .sim
            .rules()
            .catalog
            .policies
            .iter()
            .position(|d| d.holder_needs == Some(letters[2]))
            .expect("an office asking for writing");
        let pay = s
            .sim
            .rules()
            .catalog
            .policies
            .iter()
            .position(|d| d.kind == PolicyKind::PayWork)
            .expect("a law of pay");
        s.in_force(register, Some(s.potter));
        s.in_force(pay, None);
        s.feed(days);
        s.review();
        let sent: Vec<usize> = s
            .enrolments()
            .iter()
            .map(|e| usize::from(e.technique))
            .collect();
        let expected = if both {
            vec![s.pottery, letters[0]]
        } else {
            vec![s.pottery]
        };
        assert_eq!(sent, expected, "with {days} days of food");
        if let [a, b] = s.enrolments() {
            assert_ne!(a.learner, b.learner, "each a learner of their own");
        }
    }
}

impl Scene {
    /// The law of the `policy`th template stands in force in the settlement's polity, held by
    /// `holder`.
    fn in_force(&mut self, policy: usize, holder: Option<PermanentId>) {
        let def = &self.sim.rules().catalog.policies[policy];
        let (kind, issue) = (def.kind, def.answers.first().copied());
        let id = self.sim.allocate_id_for_tests();
        let (now, settlement, sponsor) = (self.sim.now(), self.settlement, self.potter);
        let polities = &mut self.sim.people_mut_for_tests().polities;
        let polity = polities.iter_mut().find(|p| p.settlement == settlement);
        polity.expect("a polity").laws.push(Law {
            id,
            policy: policy as u16,
            kind,
            levy_share: 0.0,
            holder,
            relief_days: 0.0,
            sanction: Default::default(),
            hours: (0, 0),
            status: LawStatus::InForce,
            sponsor,
            proposed: now,
            issue: issue.unwrap_or(IssueKind::FoodShort),
            meets_day: now.day_index(),
            decided: Some(now),
            outcome: Some(polity::Outcome::Passed),
            eligible: 1,
            let_go: Default::default(),
            stances: Vec::new(),
            known: Vec::new(),
            compliance: Default::default(),
            watch: Default::default(),
            body: None,
            ends: None,
            agreement: None,
            target: None,
        });
    }
}

/// A learner who comes to a teacher who holds no lesson is taught nothing and owes nothing, and one
/// who has a lesson owes the fee for it (slice B19).
#[test]
fn a_fee_is_owed_only_for_a_lesson_had() {
    for held in [true, false] {
        let mut s = scene(1, false);
        let rules = s.sim.rules_mut_for_tests().expect("rules of its own");
        if !held {
            for a in &mut rules.catalog.activities {
                if a.behavior == Behavior::Teach {
                    a.min_age_years = 200.0;
                }
            }
        }
        s.feed(100.0);
        let child = s.enrolled(1_000.0);
        // To an hour before midnight, when the day's sessions are still noted.
        s.sim.advance_minutes(23 * 60).expect("advances");
        let studied = &s.sim.people().studied;
        assert!(studied.iter().any(|x| x.person == child), "the child came");
        s.sim.advance_minutes(60).expect("advances");
        assert_eq!(s.hours_of(child) > 0.0, held);
        let paid = s.fees_paid();
        let owed = if held { 1_000.0 } else { 0.0 };
        assert!((paid - owed).abs() < 1.0, "held {held}: paid {paid}");
        let course = s.enrolments().first().expect("the course goes on");
        assert_eq!(course.paid >= 0, held);
    }
}

/// The fee of a lesson had is paid whole, though the day's meals have eaten into what the household
/// could spare when it asked for it; the next lesson waits.
#[test]
fn the_fee_of_a_lesson_had_is_paid_whole() {
    let mut s = scene(1, false);
    let household = &s.sim.rules().people.household;
    let fee = 0.5 * household.daily_kcal_per_person * s.members.len() as f64;
    let kept = household.food_target_days;
    // The fee beyond what it keeps, and besides it enough that the lesson is had before the day's
    // meals have come to it.
    s.feed(kept + 1.7);
    let child = s.enrolled(fee);
    s.sim.advance_minutes(24 * 60).expect("advances");
    let hours = s.hours_of(child);
    assert!(hours > 0.0, "a lesson was had");
    let paid = s.fees_paid();
    assert!((paid - fee).abs() < 1.0, "paid {paid} of {fee}");
    let (goods, x) = (
        &s.sim.rules().catalog.goods,
        s.sim.people().household(s.home).expect("it"),
    );
    let left: f64 = x
        .stores
        .iter()
        .zip(goods)
        .map(|(kg, g)| kg * g.kcal_per_kg)
        .sum();
    assert!(left < kept * 2.0 * fee, "the meals had eaten into it");
}

/// A course waits while its fee cannot be spared, with nothing taught and nothing paid; one that
/// has had no lesson for ninety days ends.
#[test]
fn a_course_waits_for_its_fee_and_lapses_when_nobody_keeps_it() {
    for (ago, stays) in [(0, true), (95, false)] {
        let mut s = scene(1, false);
        let child = *s.members.last().expect("a child");
        let day = s.sim.now().day_index();
        // Two days of food: less than it tries to keep.
        s.feed(2.0);
        let (teacher, payer, technique) = (s.potter, s.home, s.pottery as u16);
        let pop = s.sim.people_mut_for_tests();
        pop.enrolments.push(Enrolment {
            teacher,
            learner: child,
            technique,
            fee_kcal: 1_000.0,
            payer,
            since: day - ago,
            paid: -1,
        });
        s.sim.advance_minutes(24 * 60).expect("advances");
        assert_eq!(!s.enrolments().is_empty(), stays, "begun {ago} days ago");
        assert!(s.enrolments().iter().all(|e| e.paid == -1), "no lesson had");
        let p = s.sim.people().person(child).expect("alive");
        assert!(
            p.know(s.pottery).is_none_or(|k| k.hours == 0.0),
            "nothing was taught"
        );
    }
}

/// Told of a craft in talk, someone knows there is such a thing and who told them, and nothing of
/// how it is done; told again, nothing changes; and children are not told.
#[test]
fn talk_carries_news_of_a_craft_and_no_skill_in_it() {
    let mut s = scene(1, false);
    s.sim
        .rules_mut_for_tests()
        .expect("rules of its own")
        .people
        .word
        .share_routine = 1.0;
    let (potter, grown, child) = (s.potter, s.members[0], *s.members.last().expect("a child"));
    s.sim.with_ctx_for_tests(|pop, ctx| {
        pop.share_crafts_for_tests(ctx, potter, grown);
        pop.share_crafts_for_tests(ctx, potter, child);
    });
    let knows = |s: &Scene, who| {
        let p = s.sim.people().person(who).expect("alive");
        p.know(s.pottery).copied()
    };
    let heard = knows(&s, grown).expect("heard of it");
    assert!(!heard.known && heard.hours == 0.0, "{heard:?}");
    assert_eq!(heard.source, KnowSource::Taught(potter));
    assert!(knows(&s, child).is_none(), "a child is not told");
    s.sim
        .with_ctx_for_tests(|pop, ctx| pop.share_crafts_for_tests(ctx, grown, potter));
    assert_eq!(knows(&s, grown), Some(heard));
}

/// Two households whose people are friends find between them what neither could alone, one shaping
/// stone and the other wood, and the chronicle and the page name whoever showed the finder the rest;
/// two that hardly know each other do not (slice B19, step 10); in both resolutions.
#[test]
fn two_tied_households_find_together_what_neither_could_alone() {
    for (resolved, friends) in [(false, true), (true, true), (false, false)] {
        let mut s = scene(0, resolved);
        if friends {
            s.befriend();
        }
        let index = |id: &str| s.sim.rules().catalog.technique_index(id).expect(id);
        let [quern, stone, wood] = [
            "core:technique/rotary_quern",
            "core:technique/stone_shaping",
            "core:technique/wood_shaping",
        ]
        .map(index);
        // Nothing but the quern can be found, by trying alone, as the way out of hunger, and the
        // two households are as hungry as can be and try every day.
        let rules = s.sim.rules_mut_for_tests().expect("rules of its own");
        for (t, d) in rules.catalog.techniques.iter_mut().enumerate() {
            d.answers_spoilage.clear();
            d.answers = Answers::default();
            d.tried_in.clear();
            d.e50_h = 1e15;
            if t == quern {
                d.answers.hazards.push(Hazard::Hunger);
                d.needs.clear();
                d.needs_known.clear();
                d.e50_h = 1e-3;
            }
        }
        let k = &mut rules.people.knowledge;
        (k.w_try, k.trying.w_least) = (20.0, 20.0);
        (k.try_gap_days, k.trying.hard_gap_days) = (1.0, 1.0);
        (k.trying.least_share, k.trying.blind_share) = (0.05, 0.0);
        // One household shapes stone, the other wood, and nobody else either.
        let (now, day) = (s.sim.now(), s.sim.now().day_index());
        let (shaper, potter) = (s.members[0], s.potter);
        let pop = s.sim.people_mut_for_tests();
        for (_, p) in pop.people.iter_mut() {
            p.knows
                .retain(|k| ![quern, stone, wood].contains(&usize::from(k.technique)));
            for (who, t) in [(shaper, stone), (potter, wood)] {
                if p.id == who {
                    p.come_to_know(t, KnowSource::Founder, now);
                }
            }
        }
        for (_, x) in pop.households.iter_mut() {
            if x.id == s.home || x.id == s.makers {
                let look = Look {
                    hungry: 1.0,
                    ..Look::default()
                };
                (0..1_000).for_each(|_| x.tallies.looked(day, &look));
            }
        }
        // Neither could by itself; in company the shaper could, and the page says with whom.
        let (people, rules) = (s.sim.people(), s.sim.rules());
        let ground = (s.sim.land(), &rules.land, &**s.sim.map());
        let stores = vec![0.0; rules.catalog.goods.len()];
        for who in [shaper, potter] {
            let p = people.person(who).expect("alive");
            assert!(!people.could_try(ground, &rules.catalog, p, quern, &stores));
        }
        let p = people.person(shaper).expect("alive");
        let with = people.could_try_with(
            (&rules.people, &rules.catalog, now),
            ground,
            p,
            &[quern],
            &stores,
        );
        let expected = if friends {
            vec![(quern, potter)]
        } else {
            Vec::new()
        };
        assert_eq!(with, expected);
        let told = rows(&s.sim, wire::FactSubject::Household, s.home.get())
            .expect("rows")
            .into_iter()
            .find(|r| r.key == "find.core:technique/rotary_quern")
            .map(|r| r.why);
        let named = format!("together with {}", people.name_of(potter));
        assert_eq!(told.is_some_and(|w| w.contains(&named)), friends);
        // They live on until someone finds it, or for some days.
        let before = people.chronicle.len();
        let mut found = None;
        for _ in 0..6 {
            s.sim.advance_minutes(24 * 60).expect("advances");
            found = s.sim.people().chronicle[before..]
                .iter()
                .find(|e| e.kind == ChronicleKind::TechniqueFound)
                .cloned();
            if found.is_some() {
                break;
            }
        }
        assert_eq!(found.is_some(), friends, "resolved {resolved}: {found:?}");
        let Some(found) = found else {
            continue;
        };
        let home_of = |who: PermanentId| s.sim.people().person(who).expect("alive").household;
        let &[finder, helper] = found.people.as_slice() else {
            panic!("the finder and who showed them the rest: {found:?}");
        };
        let mut homes = [home_of(finder), home_of(helper)];
        homes.sort_unstable();
        let mut two = [s.home, s.makers];
        two.sort_unstable();
        assert_eq!(homes, two, "resolved {resolved}");
        let spans = render(&found, &|id| s.sim.people().name_of(id));
        let named: Vec<PermanentId> = spans
            .iter()
            .filter_map(|x| match x {
                Span::Person(id, _) => Some(*id),
                _ => None,
            })
            .collect();
        assert_eq!(named, [finder, helper], "the chronicle names both");
        let k = s.sim.people().person(finder).expect("alive").know(quern);
        assert_eq!(k.map(|k| k.source), Some(KnowSource::Found));
        assert!(
            !s.sim.people().person(helper).expect("alive").knows(quern),
            "the find is the finder's"
        );
    }
}

/// A craft written down outlives the last who knew it (slices EC and B19): lost with them, it is
/// known again once someone of the household that keeps the record has read it through; where nothing
/// was written it stays lost.
#[test]
fn a_craft_written_down_outlives_its_last_knower() {
    for written in [true, false] {
        let mut s = scene(0, false);
        let index = |id: &str| s.sim.rules().catalog.technique_index(id).expect(id);
        let [quern, reckoning, reading, writing] = [
            "core:technique/rotary_quern",
            "core:technique/reckoning",
            "core:technique/reading",
            "core:technique/writing",
        ]
        .map(index);
        // How far the quern can be learnt from a page is the content's own; how long it takes to
        // learn at all is cut short, and nobody comes on it by themselves.
        let rules = s.sim.rules_mut_for_tests().expect("rules of its own");
        let d = &mut rules.catalog.techniques[quern];
        assert!(d.codified >= 1.0, "it can be learnt from a page");
        (d.learn_h, d.e50_h) = (0.5, 1e15);
        let minutes = 60.0 * rules.people.knowledge.record_h;
        let (now, writer, reader) = (s.sim.now(), s.members[0], s.members[1]);
        for (_, p) in s.sim.people_mut_for_tests().people.iter_mut() {
            p.knows.retain(|k| usize::from(k.technique) != quern);
            if p.id == writer || p.id == reader {
                p.come_to_know(reckoning, KnowSource::Observer, now);
                p.come_to_know(reading, KnowSource::Observer, now);
            }
            if p.id == writer {
                p.come_to_know(writing, KnowSource::Observer, now);
            }
        }
        s.sim
            .introduce_technique(writer, "core:technique/rotary_quern", false)
            .expect("introduced");
        assert!(s.sim.people().known_in(s.settlement, quern));
        if written {
            s.sim.with_ctx_for_tests(|pop, ctx| {
                pop.finish_write_for_tests(ctx, writer, quern as u16, minutes);
            });
            let record = s.sim.people().writings.first().expect("a record");
            assert_eq!(usize::from(record.technique), quern);
        }
        s.sim.die_for_tests(writer);
        assert!(!s.sim.people().known_in(s.settlement, quern), "lost");
        for _ in 0..30 {
            s.sim.advance_minutes(24 * 60).expect("advances");
            if s.sim.people().known_in(s.settlement, quern) {
                break;
            }
        }
        assert_eq!(s.sim.people().known_in(s.settlement, quern), written);
        let k = s.sim.people().person(reader).and_then(|p| p.know(quern));
        assert_eq!(
            k.filter(|k| k.known).map(|k| k.source),
            written.then_some(KnowSource::Read(writer))
        );
    }
}

/// A world saved in the middle of a course and loaded goes on as the one it was saved from.
#[test]
fn a_world_loaded_in_the_middle_of_a_course_goes_on_alike() {
    use std::hash::{Hash, Hasher};
    let digest = |sim: &Sim| -> Vec<(String, u64)> {
        persist::encode_sections(sim)
            .iter()
            .map(|x| {
                let mut h = std::collections::hash_map::DefaultHasher::new();
                x.bytes.hash(&mut h);
                (format!("{}#{}", x.tag, x.index), h.finish())
            })
            .collect()
    };
    let mut s = scene(1, false);
    s.befriend();
    s.review();
    assert_eq!(s.enrolments().len(), 1);
    // To the middle of the first day of lessons.
    s.sim.advance_minutes(13 * 60).expect("advances");
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("temp dir");
    let saves = SaveDir::create(dir.path(), civ_schema::SAVE_EXTENSION).expect("dir");
    let saved = persist::save(&mut s.sim, &saves, SaveKind::Manual, "course").expect("saves");
    let mut loaded = persist::load(&saved.path, content()).expect("loads");
    assert_eq!(loaded.people().enrolments, s.sim.people().enrolments);
    for _ in 0..3 {
        s.sim.advance_minutes(24 * 60).expect("advances");
        loaded.advance_minutes(24 * 60).expect("advances");
        let differ: Vec<String> = digest(&loaded)
            .into_iter()
            .zip(digest(&s.sim))
            .filter(|(a, b)| a != b)
            .map(|(a, _)| a.0)
            .collect();
        assert!(differ.is_empty(), "{differ:?} differ");
    }
}
