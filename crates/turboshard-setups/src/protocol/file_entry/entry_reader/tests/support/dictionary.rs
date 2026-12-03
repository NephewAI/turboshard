//! The runner's ordinal ignore-case dictionary.

use super::EntryPairs;

/// The dictionary of the entries, an ordinal ignore-case one keeping each
/// name's first spelling, sorted.
pub(in super::super) fn build_dictionary(
    entries: &[(String, String)],
    ignore_case: bool,
) -> EntryPairs {
    let fold = |name: &str| -> String {
        if !ignore_case {
            return name.to_owned();
        }
        name.chars().map(uppercase_character).collect()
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
fn uppercase_character(character: char) -> char {
    let mut upper = character.to_uppercase();
    match (upper.next(), upper.next()) {
        (Some(single), None) => single,
        _ => character,
    }
}
