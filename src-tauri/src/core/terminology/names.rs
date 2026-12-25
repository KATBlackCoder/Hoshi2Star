//! The short list of a game's names, as a person reads it: the most used
//! first, those that share a name together, and those that contradict each
//! other. What belongs to the list is decided by `names_only`, in
//! [`super::repository::list`].

use std::cmp::Reverse;
use std::collections::{BTreeSet, HashMap};

use super::resolver::respects;
use super::types::{Enforcement, PartOfSpeech, TerminologyEntryView};

/// A name of the list.
#[derive(Debug, Clone)]
pub struct Name {
    pub entry: TerminologyEntryView,
    /// The name this one holds, listed just before with its other holders:
    /// リン for 魔法使いリン.
    pub linked_to: Option<String>,
}

/// Two proper nouns, one inside the other, whose translations do not agree:
/// 魔法使いリン → Rin the Wizard, but リン → Lynn.
#[derive(Debug, Clone, Copy)]
pub struct Contradiction<'a> {
    pub name: &'a TerminologyEntryView,
    pub inside: &'a TerminologyEntryView,
}

/// The names in reading order: by number of lines, each one followed by those
/// that hold it.
pub fn in_order(entries: Vec<TerminologyEntryView>) -> Vec<Name> {
    let heads = heads(&entries);
    // A name used in few lines comes with the one it is linked to.
    let mut weight: HashMap<usize, i64> = HashMap::new();
    for (index, &head) in heads.iter().enumerate() {
        let most = weight.entry(head).or_default();
        *most = entries[index].line_count.max(*most);
    }
    let mut order: Vec<usize> = (0..entries.len()).collect();
    order.sort_by_key(|&index| {
        let head = heads[index];
        (
            Reverse(weight[&head]),
            &entries[head].normalized_text,
            head,
            index != head,
            Reverse(entries[index].line_count),
            &entries[index].normalized_text,
        )
    });
    order
        .into_iter()
        .map(|index| Name {
            entry: entries[index].clone(),
            linked_to: (heads[index] != index)
                .then(|| entries[heads[index]].canonical_text.clone()),
        })
        .collect()
}

/// For each entry, the one that leads its group: itself, or the name it holds
/// that is in the most lines.
fn heads(entries: &[TerminologyEntryView]) -> Vec<usize> {
    let known = Known::of(entries.iter().enumerate());
    let inside: Vec<Option<usize>> = entries
        .iter()
        .map(|entry| {
            known
                .inside(&entry.normalized_text)
                .into_iter()
                .max_by_key(|&other| (entries[other].line_count, Reverse(other)))
        })
        .collect();
    (0..entries.len())
        .map(|index| {
            let mut head = index;
            // Each step is a shorter name: it ends.
            while let Some(shorter) = inside[head] {
                head = shorter;
            }
            head
        })
        .collect()
}

/// The translated proper nouns whose translation leaves out that of a name
/// they hold. Other words are left out: 火の剣 may well not be "… sword".
pub fn contradictions(entries: &[TerminologyEntryView]) -> Vec<Contradiction<'_>> {
    let proper: Vec<_> = entries
        .iter()
        .filter(|entry| entry.part_of_speech == PartOfSpeech::ProperNoun)
        .filter_map(|entry| Some((entry, entry.translation.as_ref()?)))
        .filter(|(_, translation)| translation.enforcement != Enforcement::Contextual)
        .collect();
    let known = Known::of(proper.iter().map(|(entry, _)| *entry).enumerate());
    let mut found = Vec::new();
    for (place, (name, translation)) in proper.iter().enumerate() {
        for other in known.inside(&name.normalized_text) {
            let (inside, expected) = proper[other];
            if !respects(
                &translation.target_text,
                &expected.target_text,
                &expected.accepted_variants,
            ) {
                found.push((other, place, Contradiction { name, inside }));
            }
        }
    }
    // Those of one name together.
    found.sort_by_key(|&(inside, name, _)| (inside, name));
    found.into_iter().map(|(.., found)| found).collect()
}

/// Entries by text: a game has thousands of names, too many to compare each
/// one with all the others.
struct Known<'a>(HashMap<&'a str, Vec<usize>>);

impl<'a> Known<'a> {
    fn of(entries: impl Iterator<Item = (usize, &'a TerminologyEntryView)>) -> Self {
        let mut known: HashMap<&str, Vec<usize>> = HashMap::new();
        for (index, entry) in entries {
            let same = known.entry(&entry.normalized_text).or_default();
            same.push(index);
        }
        Self(known)
    }

    /// The entries that `name` holds, each one once.
    fn inside(&self, name: &str) -> BTreeSet<usize> {
        let ends = |start: usize| {
            let rest = name[start..].char_indices().skip(1);
            rest.map(move |(end, _)| start + end).chain([name.len()])
        };
        name.char_indices()
            .flat_map(|(start, _)| ends(start).map(move |end| &name[start..end]))
            .filter_map(|part| self.0.get(part).filter(|_| holds(name, part)))
            .flatten()
            .copied()
            .collect()
    }
}

/// Whether `name` holds `other` as a name of its own. リン is one in
/// 魔法使いリン, not in プリン: kana, and letters, that go on are one word. A
/// single character is too little to tell.
fn holds(name: &str, other: &str) -> bool {
    if name == other || other.chars().nth(1).is_none() {
        return false;
    }
    name.match_indices(other).any(|(start, _)| {
        let end = start + other.len();
        !goes_on(name[..start].chars().next_back(), other.chars().next())
            && !goes_on(other.chars().next_back(), name[end..].chars().next())
    })
}

fn goes_on(before: Option<char>, after: Option<char>) -> bool {
    #[derive(PartialEq)]
    enum Script {
        Hiragana,
        Katakana,
        Spaced,
        Other,
    }
    let script = |character: char| match character {
        '\u{3041}'..='\u{309f}' => Script::Hiragana,
        // Without the dot between two names (・).
        '\u{30a1}'..='\u{30fa}' | '\u{30fc}'..='\u{30ff}' => Script::Katakana,
        '\u{2e80}'..='\u{9fff}' | '\u{f900}'..='\u{faff}' | '\u{20000}'.. => Script::Other,
        other if other.is_alphanumeric() => Script::Spaced,
        _ => Script::Other,
    };
    match (before.map(script), after.map(script)) {
        (Some(before), Some(after)) => before == after && before != Script::Other,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::terminology::types::{EntryStatus, TermOrigin, TerminologyTranslationView};

    fn entry(source: &str, target: &str, lines: i64) -> TerminologyEntryView {
        TerminologyEntryView {
            id: source.to_string(),
            source_language: "ja".into(),
            canonical_text: source.to_string(),
            normalized_text: source.to_string(),
            reading: None,
            part_of_speech: PartOfSpeech::ProperNoun,
            semantic_type: "character".into(),
            sense_key: String::new(),
            status: EntryStatus::Active,
            origin: TermOrigin::Engine,
            confidence: 1.0,
            occurrence_count: lines,
            line_count: lines,
            translation: (!target.is_empty()).then(|| TerminologyTranslationView {
                id: format!("t-{source}"),
                target_language: "en".into(),
                project_id: None,
                target_text: target.to_string(),
                enforcement: Enforcement::Preferred,
                confidence: 1.0,
                provider_id: None,
                model: None,
                accepted_variants: Vec::new(),
            }),
            has_project_translation: false,
            has_global_translation: false,
            contexts: Vec::new(),
        }
    }

    #[test]
    fn a_name_is_found_inside_another_as_a_word() {
        for (name, other, inside) in [
            ("魔法使いリン", "リン", true),
            ("リンの村", "リン", true),
            ("リン・アオイ", "リン", true),
            ("プリン", "リン", false),
            ("リンゴ村", "リン", false),
            ("リンー", "リン", false),
            ("星の村の城", "星の村", true),
            ("リン", "リン", false),
            ("村長", "村", false),
            ("dark knight", "dark", true),
            ("darkness", "dark", false),
        ] {
            assert_eq!(holds(name, other), inside, "{name} / {other}");
        }
    }

    #[test]
    fn the_most_used_names_come_first_with_those_linked_to_them() {
        let names = in_order(vec![
            entry("アオイ", "", 5),
            entry("勇者アオイ", "", 1),
            entry("案内人", "", 7),
            entry("魔法使いリン", "", 9),
            entry("リン", "", 2),
            entry("魔法使いリンの家", "", 1),
        ]);
        let read: Vec<_> = names
            .iter()
            .map(|name| (name.entry.id.as_str(), name.linked_to.as_deref()))
            .collect();
        assert_eq!(
            read,
            [
                ("リン", None),
                ("魔法使いリン", Some("リン")),
                ("魔法使いリンの家", Some("リン")),
                ("案内人", None),
                ("アオイ", None),
                ("勇者アオイ", Some("アオイ")),
            ]
        );
    }

    #[test]
    fn only_proper_nouns_that_disagree_are_pointed_out() {
        let mut names = vec![
            entry("リン", "Lynn", 1),
            entry("魔法使いリン", "Rin the Wizard", 1),
            entry("リンの家", "LYNN's house", 1),
            entry("プリン", "Pudding", 1),
            entry("リンの剣", "", 1),
        ];
        let pairs = |names: &[TerminologyEntryView]| -> Vec<(String, String)> {
            contradictions(names)
                .into_iter()
                .map(|found| (found.name.id.clone(), found.inside.id.clone()))
                .collect()
        };
        assert_eq!(
            pairs(&names),
            [("魔法使いリン".to_string(), "リン".to_string())]
        );
        // Another accepted translation is not a contradiction.
        let known = names[0].translation.as_mut().unwrap();
        known.accepted_variants = vec!["Rin".into()];
        assert!(pairs(&names).is_empty());
        names[0] = entry("リン", "Lynn", 1);
        names[0].part_of_speech = PartOfSpeech::Noun;
        assert!(pairs(&names).is_empty());
    }
}
