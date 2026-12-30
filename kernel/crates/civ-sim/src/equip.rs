//! What a labelled scenario's founders find in place on the first day (slice B10; the owner's yes
//! of 2026-12-23): the homes, the mill and the food its start's `[equipped]` table names, set by
//! the kernel's own siting, digging and weighing once the ground is laid down and before anyone has
//! decided what to do. What the ground does not allow is not placed, and the chronicle says so.
//! Everything placed is brought into the world by the accounts, and nothing is given after: the
//! wheel wears, the race and the grain run down, and such a town may fail.

use civ_agents::Founded;
use civ_agents::history::ChronicleKind;
use civ_agents::population::NoHome;
use civ_content::Equipped;

use crate::Sim;

/// What a world made from a labelled scenario says of itself wherever it is shown: its header, the
/// world list, the Progress page and every report.
pub const SCENARIO_MARK: &str = "This world was started with machines and buildings already in \
                                 place. What it shows is not evidence that a world would reach them.";

/// The mark of a world that is `equipped`, or of a start that would make one.
pub fn mark(equipped: bool) -> Option<&'static str> {
    equipped.then_some(SCENARIO_MARK)
}

/// "1 day" or "14 days".
fn days(n: f64) -> String {
    let unit = if n == 1.0 { "day" } else { "days" };
    format!("{n} {unit}")
}

impl Sim {
    /// Sets in place what `equipped` gives each of `bands`, newly founded and waiting: homes
    /// first, which the race then keeps clear of, then machines and stores. Each thing placed or
    /// refused is told in the chronicle, and then everyone decides what to do first.
    pub(crate) fn equip(&mut self, equipped: &Equipped, bands: &[Founded]) {
        for (n, band) in bands.iter().enumerate() {
            self.stand_homes(equipped, n, band);
        }
        for (n, band) in bands.iter().enumerate() {
            self.set_machines(equipped, n, band);
            self.fill_stores(equipped, n, band);
        }
        self.with_ctx(|people, ctx| civ_agents::begin_bands(people, ctx, bands));
    }

    /// Stands a home for each household of `band`, the band founded `n` after the first, that
    /// would lay out one of the programs given it.
    fn stand_homes(&mut self, equipped: &Equipped, n: usize, band: &Founded) {
        let programs: Vec<usize> = (equipped.buildings.iter())
            .filter(|(_, bands)| bands.has(n))
            .map(|&(program, _)| program)
            .collect();
        if programs.is_empty() {
            return;
        }
        let mut refused: Vec<(NoHome, usize)> = Vec::new();
        let mut stood = 0;
        for &household in &band.households {
            match self.with_ctx(|people, ctx| people.stand_home(ctx, household, &programs)) {
                Ok(_) => stood += 1,
                Err(why) => match refused.iter_mut().find(|(w, _)| *w == why) {
                    Some((_, times)) => *times += 1,
                    None => refused.push((why, 1)),
                },
            }
        }
        let of = band.households.len();
        if stood > 0 {
            let told = format!(
                "Homes stood ready at {} for {stood} of its {of} households.",
                band.name
            );
            self.tell_in_place(band, Some(band.hearth), true, told);
        }
        for (why, times) in refused {
            let told = format!(
                "No home stood ready at {} for {times} of its {of} households: {why}.",
                band.name
            );
            self.tell_in_place(band, None, false, told);
        }
    }

    /// Sets each machine given `band` where a household there would choose to.
    fn set_machines(&mut self, equipped: &Equipped, n: usize, band: &Founded) {
        for (wheel, _) in equipped.machines.iter().filter(|(_, bands)| bands.has(n)) {
            let good = &self.rules.catalog.goods[*wheel];
            let name = good.name.to_lowercase();
            let set = self.with_ctx(|people, ctx| people.give_mill(ctx, band.settlement, *wheel));
            match set {
                Ok(mill) => {
                    let told = format!(
                        "A mill stood ready near {}, its race dug and its {name} in place: {:.2} kW \
                         at low water with a fall of {:.1} m, its race {:.0} m long.",
                        band.name, mill.told.kw, mill.told.head_m, mill.told.race_m
                    );
                    self.tell_in_place(band, Some(mill.at), true, told);
                }
                Err(why) => {
                    let why = why.map_or_else(
                        || format!("nobody there knows how to work a {name}"),
                        |w| w.to_string(),
                    );
                    let told = format!("No mill stood ready near {}: {why}.", band.name);
                    self.tell_in_place(band, None, false, told);
                }
            }
        }
    }

    /// Puts the food given `band` in its households' stores, in place of the ready food where the
    /// scenario says so.
    fn fill_stores(&mut self, equipped: &Equipped, n: usize, band: &Founded) {
        let stores: Vec<(usize, f64)> = (equipped.stores.iter())
            .filter(|(_, _, bands)| bands.has(n))
            .map(|&(good, days, _)| (good, days))
            .collect();
        // A band given no store of its own keeps the ready food any founders bring.
        if stores.is_empty() {
            return;
        }
        let ready = equipped.provisions_days;
        self.with_ctx(|people, ctx| {
            for &household in &band.households {
                people.bring_instead(ctx, household, ready, &stores);
            }
        });
        let goods = &self.rules.catalog.goods;
        let held: Vec<String> = (stores.iter())
            .map(|&(g, d)| format!("{} of {}", days(d), goods[g].name.to_lowercase()))
            .collect();
        let ready = ready.unwrap_or(self.rules.people.band.provisions_days);
        let told = format!(
            "The people of {} came with {} of ready food, and with {} in store.",
            band.name,
            days(ready),
            held.join(" and ")
        );
        self.tell_in_place(band, Some(band.hearth), true, told);
    }

    /// Tells `told` in the chronicle of `band`: a thing `placed`, or refused.
    fn tell_in_place(
        &mut self,
        band: &Founded,
        at: Option<(f32, f32)>,
        placed: bool,
        told: String,
    ) {
        let now = self.now();
        let number = f64::from(u8::from(placed));
        self.people.chronicle_push(
            now,
            ChronicleKind::Equipped,
            Vec::new(),
            Some(band.settlement),
            at,
            number,
            told,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The words are the owner's to change, not a refactoring's: they are what keeps a scenario
    /// from being read as evidence.
    #[test]
    fn a_scenario_says_it_is_no_evidence_and_no_other_world_says_anything() {
        assert_eq!(
            mark(true),
            Some(
                "This world was started with machines and buildings already in place. What it \
                 shows is not evidence that a world would reach them."
            )
        );
        assert_eq!(mark(false), None);
    }

    #[test]
    fn days_are_told_as_a_reader_says_them() {
        assert_eq!(days(1.0), "1 day");
        assert_eq!(days(531.0), "531 days");
    }
}
