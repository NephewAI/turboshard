//! Properties of the entry reader against a port of the runner's.

mod support;

use bolero::check;

use self::support::{
    EntryPairs, FilePiece, LineEnding, build_dictionary, collect_pairs,
    parse_entries,
};
use crate::protocol::file_entry::{EntryFile, NameComparison};

#[test]
fn the_entry_reader_agrees_with_a_port_of_the_runners_on_any_text() {
    check!().with_type::<String>().for_each(|text| {
        let ours = text.as_str().parse::<EntryFile>().ok();
        let read = ours.map(|file| collect_pairs(&file));
        assert_eq!(read, parse_entries(text.as_ref()));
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
