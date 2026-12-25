//! What the world has found, uses and lost (wire 1.124; breadth first, slice B04): each
//! technique anyone knows or has known, once, with who first brought or found it, when and
//! where, how many know it now and when it was lost; the latest finds and losses; the machines,
//! lines and engines that stand and those in use; and each settlement described by what stands
//! there. All of it is read from the saved histories and the world as it is: nothing is kept for
//! it, no age or era is named, and nothing people do can read it, since `civ-agents` cannot see
//! this crate.

use std::collections::BTreeSet;

use civ_agents::knowledge::{KnowledgeEvent, KnowledgeEventKind};
use civ_agents::person::KnowSource;
use civ_core::PermanentId;
use civ_schema::flatbuffers::FlatBufferBuilder;
use civ_schema::wire;

use super::knowledge::{name_of, settlement_name};
use super::{facts, response};
use crate::{Sim, look};

/// The most of the latest finds and losses sent.
pub const LATEST: usize = 20;

/// One technique's story so far.
#[derive(Clone, Debug, PartialEq)]
pub struct Technique {
    /// Its index in the catalogue.
    pub technique: usize,
    /// How it first came to be known.
    pub origin: wire::Origin,
    /// The record of that, if any settlement's tells of it.
    pub first: Option<KnowledgeEvent>,
    /// How many know it now, and in how many settlements.
    pub known_by: u32,
    pub known_in: u32,
    /// When the last who knew it was lost, minutes; `None` while anyone knows it.
    pub lost: Option<i64>,
}

/// Every technique anyone knows or any settlement's record tells of, in the order they first came
/// to be known (those no record tells of first), then the catalogue's.
pub fn techniques(sim: &Sim) -> Vec<Technique> {
    let count = sim.rules.catalog.techniques.len();
    let mut known_by = vec![0u32; count];
    let mut places: Vec<BTreeSet<PermanentId>> = vec![BTreeSet::new(); count];
    for (_, p) in sim.people.people.iter() {
        let at = sim.people.household(p.household).and_then(|h| h.settlement);
        for k in p.knows.iter().filter(|k| k.known) {
            let t = usize::from(k.technique);
            if t < count {
                known_by[t] += 1;
                places[t].extend(at);
            }
        }
    }
    // One pass over the record: the first that tells of each technique, the first that does not say
    // it was brought from another settlement (which is not how the world came by it), and the
    // latest loss.
    let mut any: Vec<Option<&KnowledgeEvent>> = vec![None; count];
    let mut here = any.clone();
    let mut gone = any.clone();
    for e in &sim.people.knowledge {
        let t = usize::from(e.technique);
        if t >= count {
            continue;
        }
        match e.kind {
            KnowledgeEventKind::Known(_) => {
                any[t] = any[t].or(Some(e));
                if e.elsewhere.is_none() {
                    here[t] = here[t].or(Some(e));
                }
            }
            KnowledgeEventKind::Lost => gone[t] = Some(e),
        }
    }
    let mut out: Vec<Technique> = (0..count)
        .filter_map(|t| {
            let first = here[t].or(any[t]).cloned();
            if known_by[t] == 0 && first.is_none() {
                return None;
            }
            let origin = match first.as_ref().map(|e| e.kind) {
                Some(KnowledgeEventKind::Known(source)) => match source {
                    KnowSource::Founder => wire::Origin::Brought,
                    KnowSource::Found => wire::Origin::Found,
                    KnowSource::Observer => wire::Origin::Observer,
                    KnowSource::Upbringing(_)
                    | KnowSource::Taught(_)
                    | KnowSource::Seen(_)
                    | KnowSource::Read(_) => wire::Origin::Learnt,
                },
                _ => wire::Origin::Unrecorded,
            };
            let lost = (known_by[t] == 0).then(|| gone[t].map_or(-1, |e| e.at.minutes()));
            Some(Technique {
                technique: t,
                origin,
                first,
                known_by: known_by[t],
                known_in: places[t].len() as u32,
                lost,
            })
        })
        .collect();
    out.sort_by_key(|x| {
        (
            x.first.as_ref().map_or(i64::MIN, |e| e.at.minutes()),
            x.technique,
        )
    });
    out
}

/// "Worked out by Ash at Ashford in year 3; known by 12 in 2 settlements." How a technique first
/// came to be known, and how it stands.
fn words(sim: &Sim, t: &Technique) -> String {
    let first = match &t.first {
        None => "Known, though no record says how it came".to_owned(),
        Some(e) => {
            let who = name_of(sim, e.person);
            let at = settlement_name(sim, e.settlement);
            let year = e.at.date().year;
            match t.origin {
                wire::Origin::Brought => format!("Brought to {at} by {who} in year {year}"),
                wire::Origin::Found => format!("Worked out by {who} at {at} in year {year}"),
                wire::Origin::Observer => {
                    format!("Taught to {who} of {at} by the observer in year {year}")
                }
                _ => format!("First recorded at {at} in year {year}, where {who} had learnt it"),
            }
        }
    };
    let now = match (t.lost, t.known_by, t.known_in) {
        (Some(at), _, _) if at >= 0 => {
            let year = civ_core::SimTime::from_minutes(at).date().year;
            format!("lost in year {year}: nobody knows it now")
        }
        (Some(_), _, _) => "nobody knows it now".to_owned(),
        (None, n, 0) => format!("known by {n}"),
        (None, n, 1) => format!("known by {n} in one settlement"),
        (None, n, s) => format!("known by {n} in {s} settlements"),
    };
    format!("{first}; {now}.")
}

/// The latest finds (someone worked it out or the observer taught it) and losses, newest first,
/// each in words.
fn latest(sim: &Sim) -> Vec<(&KnowledgeEvent, String)> {
    sim.people
        .knowledge
        .iter()
        .rev()
        .filter_map(|e| {
            let year = e.at.date().year;
            let name = sim
                .rules
                .catalog
                .techniques
                .get(usize::from(e.technique))?
                .name
                .to_lowercase();
            let who = name_of(sim, e.person);
            let at = settlement_name(sim, e.settlement);
            let words = match (e.kind, e.elsewhere) {
                (KnowledgeEventKind::Known(KnowSource::Found), None) => {
                    format!("Year {year}: {who} of {at} worked out {name}.")
                }
                (KnowledgeEventKind::Known(KnowSource::Observer), None) => {
                    format!("Year {year}: the observer taught {who} of {at} {name}.")
                }
                (KnowledgeEventKind::Lost, _) => {
                    format!("Year {year}: {at} lost {name} with {who}.")
                }
                _ => return None,
            };
            Some((e, words))
        })
        .take(LATEST)
        .collect()
}

/// A `Response` with the world's progress.
pub fn progress_response(sim: &Sim) -> Vec<u8> {
    let mut fbb = FlatBufferBuilder::new();
    let list: Vec<_> = techniques(sim)
        .iter()
        .map(|t| {
            let text = fbb.create_string(&words(sim, t));
            let e = t.first.as_ref();
            let person = fbb.create_string(&e.map_or_else(String::new, |e| name_of(sim, e.person)));
            let settlement = fbb
                .create_string(&e.map_or_else(String::new, |e| settlement_name(sim, e.settlement)));
            wire::TechniqueProgress::create(
                &mut fbb,
                &wire::TechniqueProgressArgs {
                    technique: t.technique as u16,
                    origin: t.origin,
                    minute: e.map_or(-1, |e| e.at.minutes()),
                    person: e.map_or(0, |e| e.person.get()),
                    person_name: Some(person),
                    settlement: e.map_or(0, |e| e.settlement.get()),
                    settlement_name: Some(settlement),
                    known_by: t.known_by,
                    known_in: t.known_in,
                    lost_minute: t.lost.unwrap_or(-1),
                    words: Some(text),
                },
            )
        })
        .collect();
    let techniques = fbb.create_vector(&list);
    let list: Vec<_> = latest(sim)
        .into_iter()
        .map(|(e, text)| {
            let text = fbb.create_string(&text);
            wire::ProgressEvent::create(
                &mut fbb,
                &wire::ProgressEventArgs {
                    technique: e.technique,
                    minute: e.at.minutes(),
                    lost: e.kind == KnowledgeEventKind::Lost,
                    settlement: e.settlement.get(),
                    words: Some(text),
                },
            )
        })
        .collect();
    let latest = fbb.create_vector(&list);
    let list: Vec<_> = look::installed(sim, None)
        .iter()
        .map(|m| {
            let key = fbb.create_string(&m.key);
            let name = fbb.create_string(if m.standing == 1 { &m.one } else { &m.many });
            let why = fbb.create_string(m.why);
            wire::InstallationRow::create(
                &mut fbb,
                &wire::InstallationRowArgs {
                    key: Some(key),
                    name: Some(name),
                    standing: m.standing,
                    in_use: m.in_use.map_or(-1, |n| n as i32),
                    why: Some(why),
                },
            )
        })
        .collect();
    let installations = fbb.create_vector(&list);
    let list: Vec<_> = sim
        .land
        .settlements
        .iter()
        .zip(look::describe_all(sim))
        .map(|(s, text)| {
            let name = fbb.create_string(&s.name);
            let text = fbb.create_string(&text);
            wire::PlaceRow::create(
                &mut fbb,
                &wire::PlaceRowArgs {
                    settlement: s.id.get(),
                    name: Some(name),
                    words: Some(text),
                },
            )
        })
        .collect();
    let places = fbb.create_vector(&list);
    let world = facts::facts(&mut fbb, &facts::world_rows(sim));
    let pace = facts::fact(&mut fbb, &facts::pace_row(sim));
    let body = wire::Progress::create(
        &mut fbb,
        &wire::ProgressArgs {
            techniques: Some(techniques),
            latest: Some(latest),
            installations: Some(installations),
            places: Some(places),
            facts: Some(world),
            pace: Some(pace),
            // Its place is kept here for the slice that gives a world a labelled beginning (B10).
            scenario: None,
        },
    );
    response(fbb, wire::ResponseBody::Progress, body)
}
