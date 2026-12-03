//! Properties of key comparison.

use bolero::{check, one_value_of, produce};

use super::NameComparison;
use crate::protocol::entry_name::{EntryName, EntryNameError};
use crate::protocol::file_entry::EntryFile;
use crate::protocol::protocol_error::ProtocolError;

#[test]
fn outputs_and_state_keys_ignore_case_and_the_last_write_wins() {
    check!().with_type::<(String, String, String)>().for_each(
        |(name, first, second)| {
            let letters = name.clone();
            let letters = letters.chars().filter(char::is_ascii_alphanumeric);
            let name: String = ::std::iter::once('k').chain(letters).collect();
            let (upper, lower) = (name.to_uppercase(), name.to_lowercase());
            let text = format!(
                "{name}=1\n{upper}={}\n{lower}={}\n",
                first.clone().replace(['\n', '\r'], " "),
                second.clone().replace(['\n', '\r'], " ")
            );
            let read = text.parse::<EntryFile>()?;
            let folded = read.latest_values(NameComparison::IgnoreCase);
            assert_eq!(folded.len(), 1);
            let kept = folded.keys().next().map(ToString::to_string);
            assert_eq!(kept, Some(name));
            let wins = second.clone().replace(['\n', '\r'], " ");
            assert_eq!(
                folded.values().next().map(ToString::to_string),
                Some(wins)
            );
            Ok::<(), ProtocolError>(())
        },
    );
}

#[test]
fn folding_ignoring_case_maps_every_character_to_one_character() {
    let characters = one_value_of(['ß', 'ŉ', 'a', 'é', 'Z']);
    check!()
        .with_generator(
            produce::<Vec<char>>()
                .with()
                .len(1usize..=8)
                .values(characters),
        )
        .for_each(|characters| {
            let name: String = characters.iter().collect();
            let named: EntryName = name.parse()?;
            let folded = NameComparison::IgnoreCase.fold_name(&named);
            assert_eq!(folded.as_ref().chars().count(), characters.len());
            assert_eq!(NameComparison::Exact.fold_name(&named).as_ref(), name);
            Ok::<(), EntryNameError>(())
        });
}
