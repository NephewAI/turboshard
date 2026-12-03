//! Properties of the entry reader against a port of the runner's.

mod support;

use bolero::check;

use self::support::{
    EntryDictionary, EntryPairs, FileCommandRunner, FilePiece, LineEnding,
};
use crate::protocol::file_entry::{EntryFile, NameComparison};

#[test]
fn the_entry_reader_agrees_with_a_port_of_the_runners_on_any_text() {
    check!().with_type::<String>().for_each(|text| {
        let ours = text.as_str().parse::<EntryFile>().ok();
        let read = ours.map(|file| FileCommandRunner::collect_pairs(&file));
        assert_eq!(read, FileCommandRunner::parse_entries(text.as_ref()));
    });
}

#[test]
fn the_entry_reader_agrees_with_the_port_on_files_of_entries_in_any_endings() {
    check!()
        .with_type::<Vec<(FilePiece, LineEnding)>>()
        .for_each(|pieces| {
            let text = FilePiece::build_file(pieces);
            let ours = text.parse::<EntryFile>();
            let theirs = FileCommandRunner::parse_entries(&text);
            let Ok(file) = ours else {
                assert!(theirs.is_none(), "{text:?}");
                return;
            };
            let read = FileCommandRunner::collect_pairs(&file);
            assert_eq!(Some(read.clone()), theirs, "{text:?}");
            for keys in [NameComparison::Exact, NameComparison::IgnoreCase] {
                let expected = EntryDictionary::with_entries(
                    &read,
                    keys == NameComparison::IgnoreCase,
                );
                let latest: EntryPairs = file
                    .latest_values(keys)
                    .into_iter()
                    .map(|(name, value)| (name.to_string(), value.clone()))
                    .collect();
                assert_eq!(latest, expected);
            }
        });
}
