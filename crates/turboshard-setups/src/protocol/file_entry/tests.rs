//! Properties of entries.

use bolero::check;

use super::{EntryFile, FileEntry};
use crate::protocol::entry_name::EntryName;
use crate::protocol::heredoc_delimiter::{DelimiterSeed, HeredocDelimiter};
use crate::protocol::protocol_error::ProtocolError;

#[test]
fn no_output_value_can_end_its_entry_early() {
    check!()
        .with_type::<(String, String, DelimiterSeed)>()
        .for_each(|(before, after, seed)| {
            let candidate =
                HeredocDelimiter::choose_avoiding("", *seed).to_string();
            for separator in ["", "\n", "\r\n"] {
                let value =
                    format!("{before}{separator}{candidate}{separator}{after}");
                let entry = FileEntry {
                    name: "name".parse::<EntryName>()?,
                    value,
                };
                let text = FileEntry::render_heredoc(
                    entry.name.as_ref(),
                    entry.value.as_ref(),
                    *seed,
                );
                let read = text.parse::<EntryFile>()?;
                assert_eq!(read.file_entries(), [entry]);
            }
            Ok::<(), ProtocolError>(())
        });
}

#[test]
fn a_name_borrows_as_its_own_text() {
    check!().with_type::<EntryName>().for_each(|name| {
        let borrowed: &str = std::borrow::Borrow::borrow(name);
        assert_eq!(borrowed, name.to_string());
        let named = std::collections::BTreeSet::from([name.clone()]);
        assert!(named.contains(borrowed));
    });
}
