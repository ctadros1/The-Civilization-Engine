//! What goods do beyond the uses the kernel names one by one, as a closed list of effects
//! (`docs/briefs/breadth-first.md` §5; slice B02): content says which verb a good has, and on
//! what; the kernel reads the verb. The list of verbs is code, the goods that have them are
//! content. A verb nothing reads yet is not in [`LIVE`], and content that uses it is refused, so
//! no good claims to do what it does not.
//!
//! Everything here is a side table of the catalogue ([`Effects`], one field of
//! [`crate::params::Catalog`]), so a good without an effect costs nothing.

/// What an effect does. Closed: a new verb is a change to the kernel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Verb {
    /// Meets a want.
    Serve,
    /// An activity goes faster.
    Work,
    /// A crop grows better in its season.
    Season,
    /// The ground under a crop is fed.
    Soil,
    /// A named risk is lower.
    Health,
    /// An hour of trying counts for more.
    Know,
    /// Word travels.
    Tell,
    /// Turns machines.
    Drive,
    /// Works with no person at it.
    Hands,
}

impl Verb {
    /// Every verb there is, in the order content lists them.
    pub const ALL: [Verb; 9] = [
        Verb::Serve,
        Verb::Work,
        Verb::Season,
        Verb::Soil,
        Verb::Health,
        Verb::Know,
        Verb::Tell,
        Verb::Drive,
        Verb::Hands,
    ];

    /// Its name in content.
    pub fn name(self) -> &'static str {
        match self {
            Verb::Serve => "serve",
            Verb::Work => "work",
            Verb::Season => "season",
            Verb::Soil => "soil",
            Verb::Health => "health",
            Verb::Know => "know",
            Verb::Tell => "tell",
            Verb::Drive => "drive",
            Verb::Hands => "hands",
        }
    }

    /// The verb with a name.
    pub fn from_name(name: &str) -> Option<Verb> {
        Verb::ALL.into_iter().find(|v| v.name() == name)
    }
}

/// The verbs the kernel reads now. The slice that first reads a verb adds it here; until then
/// content that uses it is refused (E3012).
pub const LIVE: &[Verb] = &[Verb::Know, Verb::Serve];

/// The most a household's goods make an hour of trying count for, as a multiple of one without
/// any: books and glasses help those who look, and do not look for them (a tuning value, slice
/// B06).
pub const MOST_KNOW: f64 = 2.0;

/// The risk every person runs each day, of illness or accident by their age: the first the verb
/// `health` lowers (slice B05). A disease or a birth is a risk of its own, named by the slice that
/// reads it.
pub const BASELINE_RISK: &str = "any cause";

/// The least of a good, of one, that still does what it does: a good with an effect wears by its
/// half-life and not by use, so it serves until half of it is left (a tuning value, slice B05).
pub const FIT: f64 = 0.5;

/// The most years ahead a household counts on a good that meets a want: a good that keeps for
/// ever, or nearly, is worth this many of its years (a tuning value, slice B05).
pub const MOST_YEARS: f64 = 20.0;

/// What an effect is aimed at, resolved from its `target` in content by its verb.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// Nothing named: the effect is general.
    Any,
    /// A want, by index in [`Effects::wants`].
    Want(usize),
    /// An activity, by index in the catalogue.
    Activity(usize),
    /// A crop, by index in the catalogue.
    Crop(usize),
    /// A skill, by index in the catalogue.
    Skill(usize),
    /// A risk, by its name in content; the kernel names the risks when it reads `health`.
    Risk(String),
}

/// One thing a good does to its holder while it is held whole.
#[derive(Clone, Debug, PartialEq)]
pub struct GoodEffect {
    /// The good, by index in the catalogue's goods.
    pub good: usize,
    pub verb: Verb,
    pub target: Target,
    /// How much of it one gives, in the verb's own measure (the kernel says which as it comes to
    /// read the verb).
    pub amount: f64,
    /// How good it is at it, 1 for an ordinary one.
    pub quality: f64,
}

/// Whose a want is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Per {
    /// Each person has it.
    Person,
    /// A household has it once, whatever its size.
    Household,
}

/// Something people want beyond food, fuel, tools and a roof (content kind `want`): what the goods
/// that meet it are worth is reckoned from it (slice B05; `population/worth.rs`).
#[derive(Clone, Debug, PartialEq)]
pub struct WantDef {
    /// Content id, for example `later:want/warmth`.
    pub id: String,
    pub name: String,
    /// What meeting it whole is worth, hours a year of the holder's own work.
    pub hours_per_year: f64,
    pub per: Per,
    /// Techniques one of the household must know, all of them, to have the want at all (reading,
    /// for news), by index in the catalogue; none for a want everyone has.
    pub needs: Vec<usize>,
}

/// The side tables of wants and effects.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Effects {
    /// Wants, in content id order.
    pub wants: Vec<WantDef>,
    /// What goods do, in the order of the goods and then as each lists them.
    pub goods: Vec<GoodEffect>,
    /// What the observer may draw a good as, by good: a word of content's, never read by the
    /// kernel.
    pub looks: Vec<(usize, String)>,
    /// The longest side of a field a tool lets one household work, metres, by good. Read by no
    /// rule yet.
    pub fields: Vec<(usize, f64)>,
}

impl Effects {
    /// What good `g` does.
    pub fn of(&self, g: usize) -> impl Iterator<Item = &GoodEffect> + '_ {
        let from = self.goods.partition_point(|e| e.good < g);
        self.goods[from..].iter().take_while(move |e| e.good == g)
    }

    /// What an hour of trying toward something of skill `domain` counts for in a household that
    /// holds `stores`, as a multiple of one without any good that helps: 1 and each kind of good
    /// held whole by its `amount` times its `quality`, up to [`MOST_KNOW`]. A second of a kind
    /// adds nothing.
    pub fn know(&self, stores: &[f64], domain: Option<usize>) -> f64 {
        let helps = |e: &&GoodEffect| {
            e.verb == Verb::Know
                && match e.target {
                    Target::Any => true,
                    Target::Skill(k) => domain == Some(k),
                    _ => false,
                }
                && stores.get(e.good).copied().unwrap_or(0.0) >= 1.0
        };
        let more: f64 = self
            .goods
            .iter()
            .filter(helps)
            .map(|e| e.amount * e.quality)
            .sum();
        (1.0 + more).min(MOST_KNOW)
    }

    /// Whether any good has an effect of `verb`: what asks of a verb no good has stops here.
    pub fn has(&self, verb: Verb) -> bool {
        self.goods.iter().any(|e| e.verb == verb)
    }

    /// How much more of `verb` a household that holds `stores` has than one without any good that
    /// gives it: each kind of good fit to use by its `amount` times its `quality`, where its
    /// target is one of those `on`. A second of a kind adds nothing.
    fn more(&self, verb: Verb, stores: &[f64], on: &dyn Fn(&Target) -> bool) -> f64 {
        self.goods
            .iter()
            .filter(|e| {
                e.verb == verb && stores.get(e.good).copied().unwrap_or(0.0) >= FIT && on(&e.target)
            })
            .fold(0.0, |sum, e| sum + e.amount * e.quality)
    }

    /// How many times faster the goods in `stores` let an activity be done, `is` saying whether
    /// that is the activity with an index: 1 without any that helps.
    pub fn work(&self, stores: &[f64], is: &dyn Fn(usize) -> bool) -> f64 {
        1.0 + self.more(
            Verb::Work,
            stores,
            &|t| matches!(t, Target::Activity(a) if is(*a)),
        )
    }

    /// How many times what its season's water allows crop `crop` grows for one who holds
    /// `stores`: 1 without any good that helps.
    pub fn season(&self, stores: &[f64], crop: usize) -> f64 {
        1.0 + self.more(Verb::Season, stores, &|t| *t == Target::Crop(crop))
    }

    /// The nitrogen the goods in `stores` add to what the ground under crop `crop` gives it,
    /// kilograms a hectare: never a multiple of the harvest, so that no grain comes of nothing.
    pub fn soil(&self, stores: &[f64], crop: usize) -> f64 {
        self.more(Verb::Soil, stores, &|t| *t == Target::Crop(crop))
    }

    /// The share left of the risk named `risk` to those who hold `stores`: 1 without any good
    /// that lowers it, less the more there is and never none.
    pub fn health(&self, stores: &[f64], risk: &str) -> f64 {
        1.0 / (1.0
            + self.more(
                Verb::Health,
                stores,
                &|t| matches!(t, Target::Risk(r) if r == risk),
            ))
    }

    /// Whether good `good` meets a want.
    pub fn serves(&self, good: usize) -> bool {
        self.of(good)
            .any(|e| e.verb == Verb::Serve && matches!(e.target, Target::Want(_)))
    }

    /// How far want `want` is met by one who holds `held(g)` of each good `g`.
    pub fn met(&self, want: usize, held: &dyn Fn(usize) -> f64) -> Met {
        self.goods
            .iter()
            .filter(|e| e.verb == Verb::Serve && e.target == Target::Want(want))
            .fold(Met::default(), |m, e| {
                m.with(held(e.good), e.amount, e.quality)
            })
    }

    /// The want with content id `id`, by index.
    pub fn want_index(&self, id: &str) -> Option<usize> {
        self.wants.iter().position(|w| w.id == id)
    }
}

/// How far a want is met by the goods held for it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Met {
    /// People served, each as often as there is a good for them: a household's one want counts as
    /// one person's.
    pub people: f64,
    /// Those servings, each by the quality it is served at.
    pub quality: f64,
}

impl Met {
    /// With `units` more of a good that serves `amount` people each at `quality`.
    pub fn with(self, units: f64, amount: f64, quality: f64) -> Met {
        let served = units.max(0.0) * amount;
        Met {
            people: self.people + served,
            quality: self.quality + served * quality,
        }
    }

    /// Whether some of `people` go without.
    pub fn leaves_some(&self, people: f64) -> bool {
        self.people < people
    }

    /// What one more good, serving `amount` people at `quality`, adds to how well `people` are
    /// served, in people whose want is met whole: for each it is the first for, the logarithm of
    /// one more than its quality, and for each who had one, what it adds to theirs in the same
    /// measure. So better is always worth a little more, with no ceiling, and one that serves
    /// nobody new is worth less than the last.
    pub fn gain(&self, people: f64, amount: f64, quality: f64) -> f64 {
        let people = people.max(0.0);
        let served = self.people.min(people);
        let had = if served > 0.0 {
            self.quality / served
        } else {
            0.0
        };
        let reached = amount.min(people);
        let anew = reached.min(people - served);
        let more = (had + quality).ln_1p() - had.ln_1p();
        anew * quality.ln_1p() + (reached - anew) * more
    }
}

/// Years a good that halves every `half_life_days` serves, over its whole life, as one kept new
/// would: its mean life, at most [`MOST_YEARS`]. Goods that meet a want wear so, never by work
/// (`make::wear`).
pub fn years_of_use(half_life_days: f64) -> f64 {
    if half_life_days <= 0.0 {
        return MOST_YEARS;
    }
    (half_life_days / std::f64::consts::LN_2 / civ_core::time::DAYS_PER_YEAR as f64).min(MOST_YEARS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verbs_have_one_name_each_and_read_back() {
        for v in Verb::ALL {
            assert_eq!(Verb::from_name(v.name()), Some(v));
        }
        assert_eq!(Verb::from_name("conquer"), None);
        assert!(LIVE.iter().all(|v| Verb::ALL.contains(v)));
    }

    #[test]
    fn goods_that_help_people_know_count_whole_for_their_skill_and_up_to_a_ceiling() {
        let e = |good, target, amount, quality| GoodEffect {
            good,
            verb: Verb::Know,
            target,
            amount,
            quality,
        };
        let x = Effects {
            goods: vec![
                e(0, Target::Any, 0.2, 1.0),
                e(1, Target::Skill(3), 0.2, 1.5),
                e(2, Target::Any, 5.0, 1.0),
                GoodEffect {
                    verb: Verb::Tell,
                    ..e(3, Target::Any, 1.0, 1.0)
                },
            ],
            ..Effects::default()
        };
        let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-12, "{a} for {b}");
        near(x.know(&[0.0; 4], None), 1.0);
        near(x.know(&[0.9, 0.0, 0.0, 9.0], None), 1.0);
        // Two of a kind are no better than one.
        near(x.know(&[2.0, 1.0, 0.0, 0.0], None), 1.2);
        near(x.know(&[2.0, 1.0, 0.0, 0.0], Some(4)), 1.2);
        near(x.know(&[2.0, 1.0, 0.0, 0.0], Some(3)), 1.5);
        near(x.know(&[1.0; 4], Some(3)), MOST_KNOW);
        near(Effects::default().know(&[1.0; 4], Some(3)), 1.0);
    }

    #[test]
    fn a_good_is_worth_more_the_better_it_is_and_less_when_it_serves_nobody_new() {
        let none = Met::default();
        // Better is worth more at every quality, by less and less.
        let of = |q: f64| none.gain(4.0, 1.0, q);
        let mut last = f64::INFINITY;
        for q in 1..200 {
            let step = of(f64::from(q) + 1.0) - of(f64::from(q));
            assert!(step > 0.0 && step < last, "at {q}: {step} after {last}");
            last = step;
        }
        assert!((of(1.0) - 2f64.ln()).abs() < 1e-12);
        // Each of four people's first is worth the same; the fifth serves nobody new.
        let after = |n: f64| none.with(n, 1.0, 1.0).gain(4.0, 1.0, 1.0);
        for n in 0..4 {
            assert!((after(f64::from(n)) - 2f64.ln()).abs() < 1e-12);
        }
        assert!(after(4.0) > 0.0 && after(4.0) < 0.6 * after(3.0));
        assert!(after(8.0) < after(4.0));
        // Half worn out, three serve one and a half, and the next serves another whole.
        assert!((after(1.5) - after(0.0)).abs() < 1e-12);
        // One that serves a hundred serves the four there are; to nobody it is nothing.
        assert!((none.gain(4.0, 100.0, 1.0) - 4.0 * 2f64.ln()).abs() < 1e-12);
        assert_eq!(none.gain(0.0, 1.0, 1.0), 0.0);
    }

    #[test]
    fn a_good_serves_for_its_mean_life_and_no_longer_than_people_look_ahead() {
        // Halving every year, it serves 1/ln 2 years in all.
        assert!((years_of_use(365.0) - 1.0 / std::f64::consts::LN_2).abs() < 1e-9);
        assert_eq!(years_of_use(0.0), MOST_YEARS);
        assert_eq!(years_of_use(1.0e9), MOST_YEARS);
    }

    #[test]
    fn a_goods_effects_are_found_among_others() {
        let e = |good, amount| GoodEffect {
            good,
            verb: Verb::Know,
            target: Target::Any,
            amount,
            quality: 1.0,
        };
        let x = Effects {
            goods: vec![e(2, 1.0), e(4, 2.0), e(4, 3.0), e(9, 4.0)],
            ..Effects::default()
        };
        let of = |g| x.of(g).map(|e| e.amount).collect::<Vec<_>>();
        assert_eq!(of(4), [2.0, 3.0]);
        assert_eq!(of(9), [4.0]);
        assert!(of(0).is_empty() && of(5).is_empty() && of(10).is_empty());
    }
}
