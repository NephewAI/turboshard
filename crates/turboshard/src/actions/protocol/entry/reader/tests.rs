//! Properties of the entry reader against a port of the runner's.

mod support;

use bolero::check;

use self::support::{Dictionary, Ending, Entries, Piece, Runner};
use crate::actions::protocol::entry::{EntryFile, Keys};
use crate::actions::protocol::text::Message;

#[test]
fn the_entry_reader_agrees_with_a_port_of_the_runners_on_any_text() {
    check!().with_type::<Message>().for_each(|text| {
        let ours = text.as_ref().parse::<EntryFile>().ok();
        let read = ours.map(|file| Runner::pairs(&file));
        assert_eq!(read, Runner::entries(text.as_ref()));
    });
}

#[test]
fn the_entry_reader_agrees_with_the_port_on_files_of_entries_in_any_endings() {
    check!()
        .with_type::<Vec<(Piece, Ending)>>()
        .for_each(|pieces| {
            let text = Piece::file(pieces);
            let ours = text.parse::<EntryFile>();
            let theirs = Runner::entries(&text);
            let Ok(file) = ours else {
                assert!(theirs.is_none(), "{text:?}");
                return;
            };
            let read = Runner::pairs(&file);
            assert_eq!(Some(read.clone()), theirs, "{text:?}");
            for keys in [Keys::Exact, Keys::IgnoreCase] {
                let expected = Dictionary::of(&read, keys == Keys::IgnoreCase);
                let latest: Entries = file
                    .latest(keys)
                    .into_iter()
                    .map(|(name, value)| (name.to_string(), value.to_string()))
                    .collect();
                assert_eq!(latest, expected);
            }
        });
}
