//! This module holds the properties of the entry reader, checked against a port
//! of the runner's reader.

mod file_command_parsing;

use bolero::check;

use self::file_command_parsing::{
    EntryPairs, FilePiece, LineEnding, build_dictionary, collect_pairs,
    parse_entries,
};
use crate::protocol::entries::{EntryFile, NameComparison};

#[test]
fn the_entry_reader_agrees_with_the_port_on_any_text() {
    check!().with_type::<String>().for_each(|text| {
        let ours = text.parse::<EntryFile>().ok();
        let read = ours.as_ref().map(collect_pairs);
        assert_eq!(read, parse_entries(text), "{text:?}");
    });
}

#[test]
fn the_entry_reader_agrees_with_the_port_on_files_of_entries_in_any_endings() {
    check!()
        .with_type::<Vec<(FilePiece, LineEnding)>>()
        .for_each(|pieces| {
            let text = FilePiece::build_file(pieces);
            let ours = text.parse::<EntryFile>();
            let theirs = parse_entries(&text);
            let Ok(file) = ours else {
                assert!(theirs.is_none(), "{text:?}");
                return;
            };
            let read = collect_pairs(&file);
            assert_eq!(Some(read.clone()), theirs, "{text:?}");
            for keys in [NameComparison::Exact, NameComparison::IgnoreCase] {
                let expected =
                    build_dictionary(&read, keys == NameComparison::IgnoreCase);
                let latest: EntryPairs = file
                    .latest_values(keys)
                    .into_iter()
                    .map(|(name, value)| (name.to_string(), value.clone()))
                    .collect();
                assert_eq!(latest, expected);
            }
        });
}
