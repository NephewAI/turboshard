//! Properties of reading a file command's file.

use std::collections::BTreeMap;

use bolero::check;

use super::{EntryFile, Keys};
use crate::actions::protocol::error::ProtocolError;
use crate::actions::protocol::position::Line;
use crate::actions::protocol::text::{EntryName, EntryValue, Message};

#[test]
fn name_value_lines_read_with_the_last_write_winning() {
    check!().with_type::<Vec<(u8, String)>>().for_each(|pairs| {
        let flat = |value: &String| value.replace(['\n', '\r'], " ");
        let lines: Vec<String> = pairs
            .iter()
            .map(|(name, value)| format!("k{name}={}\n", flat(value)))
            .collect();
        let read = lines.concat().parse::<EntryFile>()?;
        assert_eq!(read.entries().len(), pairs.len());
        let latest: BTreeMap<EntryName, EntryValue> = pairs
            .iter()
            .map(|(name, value)| {
                (
                    EntryName::from(format!("k{name}")),
                    EntryValue::from(flat(value)),
                )
            })
            .collect();
        assert_eq!(read.latest(Keys::Exact), latest);
        Ok::<(), ProtocolError>(())
    });
}

#[test]
fn a_line_that_is_no_entry_is_refused_at_its_number() {
    check!()
        .with_type::<(Vec<u8>, String)>()
        .for_each(|(good, junk)| {
            let junk = junk.replace(['=', '<', '\n'], "");
            let good_lines: Vec<String> =
                good.iter().map(|n| format!("k{n}=v\n")).collect();
            let text = format!("{}{junk}\n", good_lines.concat());
            let line = Line(
                u32::try_from(good.len())
                    .unwrap_or(u32::MAX)
                    .saturating_add(1),
            );
            match text.parse::<EntryFile>() {
                Err(ProtocolError::BadEntry { line: found, .. }) => {
                    assert_eq!(found, line);
                }
                other => assert!(junk.is_empty() && other.is_ok(), "{other:?}"),
            }
        });
}

#[test]
fn a_heredoc_that_never_closes_is_refused_and_so_is_an_empty_name() {
    check!().with_type::<String>().for_each(|body| {
        let open = format!("name<<EOF\n{}", body.replace("EOF", ""));
        assert!(matches!(
            open.parse::<EntryFile>(),
            Err(ProtocolError::Unterminated { .. })
        ));
        assert!(
            format!("<<EOF\n{body}\nEOF\n")
                .parse::<EntryFile>()
                .is_err()
        );
    });
}

#[test]
fn an_empty_name_before_the_equals_is_accepted_as_the_runner_accepts_it() {
    check!().with_type::<Message>().for_each(|value| {
        let value = value.to_string().replace(['\n', '\r'], " ");
        let read = format!("={value}\n").parse::<EntryFile>()?;
        let entry = read.entries().first();
        assert_eq!(entry.map(|e| e.name.to_string()), Some(String::new()));
        assert_eq!(entry.map(|e| e.value.to_string()), Some(value));
        Ok::<(), ProtocolError>(())
    });
}
