//! The runner's ordinal ignore-case dictionary.

use super::EntryPairs;

/// An ordinal ignore-case dictionary of entries, the first spelling kept.
pub struct EntryDictionary;

impl EntryDictionary {
    /// The dictionary of the entries, sorted.
    pub fn with_entries(
        entries: &[(String, String)],
        ignore_case: bool,
    ) -> EntryPairs {
        let fold = |name: &str| -> String {
            if !ignore_case {
                return name.to_owned();
            }
            name.chars().map(Self::to_upper_char).collect()
        };
        let mut kept: Vec<(String, String)> = Vec::new();
        for (key, value) in entries {
            let folded = fold(key);
            match kept.iter_mut().find(|(known, _)| fold(known) == folded) {
                Some(found) => found.1.clone_from(value),
                None => kept.push((key.clone(), value.clone())),
            }
        }
        kept.sort();
        kept
    }

    /// A character upper-cased when that is one character.
    fn to_upper_char(character: char) -> char {
        let mut upper = character.to_uppercase();
        match (upper.next(), upper.next()) {
            (Some(single), None) => single,
            _ => character,
        }
    }
}
