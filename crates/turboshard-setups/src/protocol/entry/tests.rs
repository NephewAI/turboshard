//! Properties of entries.

use bolero::check;

use super::{EntryFile, FileEntry};
use crate::protocol::delimiter::{DelimiterSeed, HeredocDelimiter};
use crate::protocol::error::ProtocolError;
use crate::protocol::text::EntryName;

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
