//! This module holds the properties of the entries of a file command's file.

use bolero::check;
use uuid::Uuid;

use super::{EntryFile, FileEntry};
use crate::SetupError;
use crate::protocol::EntryName;
use crate::protocol::protocol_tests::helpers::HeredocName;

#[test]
fn no_output_value_can_end_its_entry_early() {
    check!()
        .with_type::<(HeredocName, String, String, u128)>()
        .for_each(|(name, before, after, seed)| {
            let seed = Uuid::from_u128(*seed);
            let candidate = format!("turboshard_{}", seed.simple());
            for separator in ["", "\n", "\r\n"] {
                let value =
                    format!("{before}{separator}{candidate}{separator}{after}");
                let entry = FileEntry {
                    name: EntryName::from(name.0.as_str()),
                    value,
                };
                let text = FileEntry::render_heredoc(
                    entry.name.as_ref(),
                    entry.value.as_ref(),
                    seed,
                );
                let read = text.parse::<EntryFile>()?;
                assert_eq!(read.file_entries(), [entry]);
            }
            Ok::<(), SetupError>(())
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
