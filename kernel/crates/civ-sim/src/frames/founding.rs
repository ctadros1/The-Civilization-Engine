//! What a new world may be created with besides its land (wire 1.123; the owner's decisions of
//! 2026-12-10, item 10): the starts, techniques founders bring besides the people profile's
//! (brief `start-technology.md`), and the cultures, priors on how a founding group's founders are
//! drawn (brief `culture-priors.md`). The kernel says what each adds or shifts in words; the
//! observer only shows them.

use civ_content::{ContentRegistry, CultureDef, StartDef};
use civ_schema::flatbuffers::{FlatBufferBuilder, ForwardsUOffset, Vector, WIPOffset};
use civ_schema::wire;

/// A share of founders in words: "one founder in ten", or "35% of founders".
pub fn share_words(share: f64) -> String {
    const WORDS: [&str; 11] = [
        "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve",
    ];
    if share >= 1.0 {
        return "every founder".to_owned();
    }
    if share > 0.0 {
        let n = (1.0 / share).round();
        if (n * share - 1.0).abs() < 1e-9 && n >= 2.0 {
            let n = n as usize;
            return match WORDS.get(n - 2) {
                Some(word) => format!("one founder in {word}"),
                None => format!("one founder in {n}"),
            };
        }
    }
    format!("{:.0}% of founders", share * 100.0)
}

/// `text` with its first letter in lower case, to stand inside a sentence.
fn lower_first(text: &str) -> String {
    let mut out = text.to_owned();
    if let Some(first) = out.get_mut(0..1) {
        first.make_ascii_lowercase();
    }
    out
}

/// `text` with its first letter in upper case, to begin a sentence.
fn upper_first(text: &str) -> String {
    let mut out = text.to_owned();
    if let Some(first) = out.get_mut(0..1) {
        first.make_ascii_uppercase();
    }
    out
}

/// What `start` adds to what founders bring, one sentence each: each technique with the share
/// who also know it, then each skill level it gives those who bring its work, then each crop
/// households grow beside their grain.
pub fn start_adds(content: &ContentRegistry, start: &StartDef) -> Vec<String> {
    let catalog = &content.catalog;
    let mut out = Vec::new();
    for &(t, share) in &start.founders {
        let Some(technique) = catalog.techniques.get(t) else {
            continue;
        };
        out.push(format!(
            "{} also knows {}",
            upper_first(&share_words(share)),
            lower_first(&technique.name)
        ));
    }
    for &(k, [from, to]) in &start.skills {
        let Some(skill) = catalog.skills.get(k) else {
            continue;
        };
        let name = lower_first(&skill.name);
        out.push(format!(
            "Those who know its {name} work bring {name} at {from:.2} to {to:.2}"
        ));
    }
    for second in &start.crops {
        let Some(crop) = catalog.crops.get(second.crop) else {
            continue;
        };
        out.push(format!(
            "Households also grow {}, for up to {:.0}% of the food they plan to grow, and bring \
             seed for it",
            lower_first(&crop.name),
            second.share * 100.0
        ));
    }
    for b in &start.beasts {
        let Some(good) = catalog.goods.get(b.good) else {
            continue;
        };
        out.push(format!(
            "{:.0}% of the families bring {}, from one to {} each, and so much less other food",
            b.share * 100.0,
            lower_first(&good.name),
            b.most
        ));
    }
    out
}

/// What `culture` shifts in how its founders are drawn, one sentence each: each value's and
/// norm's mean moved, and each ideology's founder share replaced.
pub fn culture_shifts(content: &ContentRegistry, culture: &CultureDef) -> Vec<String> {
    let catalog = &content.catalog;
    let prior = &culture.prior;
    let mut out = Vec::new();
    for &(k, offset) in &prior.values {
        let Some(value) = catalog.values.get(usize::from(k)) else {
            continue;
        };
        out.push(format!(
            "Its founders tend to hold {} {} (the mean they are drawn about moved by {offset:+.2}, \
             against a spread of {:.2})",
            value.name,
            if offset > 0.0 { "dearer" } else { "less dear" },
            value.sd
        ));
    }
    for &(k, offset) in &prior.norms {
        let Some(norm) = catalog.norms.get(usize::from(k)) else {
            continue;
        };
        out.push(format!(
            "Its founders tend to endorse “{}” {} (the mean they are drawn about moved by \
             {offset:+.2} in log-odds, against a spread of {:.2})",
            norm.name,
            if offset > 0.0 { "more" } else { "less" },
            norm.endorse_sd
        ));
    }
    for &(k, share) in &prior.ideologies {
        let Some(ideology) = catalog.ideologies.get(usize::from(k)) else {
            continue;
        };
        out.push(format!(
            "{} with no parents among them brings “{}”, against {} as the content draws founders",
            upper_first(&share_words(share)),
            ideology.name,
            share_words(ideology.founders)
        ));
    }
    out
}

/// The welcome's starts (wire 1.123), in the content's id order.
pub fn start_infos<'a>(
    fbb: &mut FlatBufferBuilder<'a>,
    content: &ContentRegistry,
) -> WIPOffset<Vector<'a, ForwardsUOffset<wire::StartInfo<'a>>>> {
    let list: Vec<_> = content
        .starts
        .iter()
        .map(|s| {
            let id = fbb.create_string(&s.id);
            let name = fbb.create_string(&s.name);
            let description = fbb.create_string(&s.description);
            let techniques: Vec<u16> = s
                .founders
                .iter()
                .filter_map(|&(t, _)| u16::try_from(t).ok())
                .collect();
            let techniques = fbb.create_vector(&techniques);
            let adds: Vec<_> = start_adds(content, s)
                .iter()
                .map(|a| fbb.create_string(a))
                .collect();
            let adds = fbb.create_vector(&adds);
            wire::StartInfo::create(
                fbb,
                &wire::StartInfoArgs {
                    id: Some(id),
                    name: Some(name),
                    description: Some(description),
                    techniques: Some(techniques),
                    adds: Some(adds),
                },
            )
        })
        .collect();
    fbb.create_vector(&list)
}

/// The welcome's cultures (wire 1.123), in the content's id order.
pub fn culture_infos<'a>(
    fbb: &mut FlatBufferBuilder<'a>,
    content: &ContentRegistry,
) -> WIPOffset<Vector<'a, ForwardsUOffset<wire::CultureInfo<'a>>>> {
    let list: Vec<_> = content
        .cultures
        .iter()
        .map(|c| {
            let id = fbb.create_string(&c.id);
            let name = fbb.create_string(&c.name);
            let description = fbb.create_string(&c.description);
            let shifts: Vec<_> = culture_shifts(content, c)
                .iter()
                .map(|s| fbb.create_string(s))
                .collect();
            let shifts = fbb.create_vector(&shifts);
            wire::CultureInfo::create(
                fbb,
                &wire::CultureInfoArgs {
                    id: Some(id),
                    name: Some(name),
                    description: Some(description),
                    shifts: Some(shifts),
                },
            )
        })
        .collect();
    fbb.create_vector(&list)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shares_read_as_one_founder_in_some_or_a_percentage() {
        assert_eq!(share_words(0.1), "one founder in ten");
        assert_eq!(share_words(0.25), "one founder in four");
        assert_eq!(share_words(0.5), "one founder in two");
        assert_eq!(share_words(0.05), "one founder in 20");
        assert_eq!(share_words(0.35), "35% of founders");
        assert_eq!(share_words(1.0), "every founder");
        assert_eq!(share_words(0.0), "0% of founders");
    }
}
