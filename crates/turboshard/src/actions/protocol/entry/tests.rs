//! Properties of entries.

use bolero::check;

use super::{Entry, EntryFile};
use crate::actions::protocol::delimiter::{Delimiter, Seed};
use crate::actions::protocol::error::ProtocolError;
use crate::actions::protocol::text::{EntryName, EntryValue};

#[test]
fn no_output_value_can_end_its_entry_early() {
    check!().with_type::<(String, String, Seed)>().for_each(
        |(before, after, seed)| {
            let candidate = Delimiter::avoiding("", *seed).to_string();
            for separator in ["", "\n", "\r\n"] {
                let value =
                    format!("{before}{separator}{candidate}{separator}{after}");
                let entry = Entry {
                    name: "name".parse::<EntryName>()?,
                    value: EntryValue::from(value),
                };
                let text = Entry::heredoc(
                    entry.name.as_ref(),
                    entry.value.as_ref(),
                    *seed,
                );
                let read = text.parse::<EntryFile>()?;
                assert_eq!(read.entries(), [entry]);
            }
            Ok::<(), ProtocolError>(())
        },
    );
}
