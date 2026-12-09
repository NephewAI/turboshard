//! This module holds the properties of the entry reader, checked against a port
//! of the runner's reader.

mod helpers;

use bolero::check;

use self::helpers::file_command_parsing::{
    EntryPairs, FilePiece, LineEnding, build_dictionary, collect_pairs,
    parse_entries,
};
use crate::SetupError;
use crate::protocol::entries::{EntryFile, NameComparison};
use crate::protocol::protocol_tests::helpers::{HeredocName, PlainName};

#[test]
fn a_plain_line_splits_at_its_first_equals_whatever_the_name() {
    check!()
        .with_type::<(PlainName, String, String)>()
        .for_each(|(name, head, tail)| {
            let flat = |text: &str| text.replace('\n', " ");
            let value =
                format!("{}={}<<{}", flat(head), flat(tail), flat(head));
            let file = format!("{}={value}\n", name.0).parse::<EntryFile>()?;
            assert_eq!(collect_pairs(&file), [(name.0.clone(), value)]);
            Ok::<(), SetupError>(())
        });
}

#[test]
fn a_heredoc_line_splits_at_its_first_double_angle_whatever_the_delimiter() {
    check!()
        .with_type::<(HeredocName, String, Vec<String>)>()
        .for_each(|(name, tail, body)| {
            let delimiter = format!("{}=<<", tail.replace('\n', " "));
            let lines: Vec<&str> = body
                .iter()
                .flat_map(|line| line.split('\n'))
                .filter(|line| *line != delimiter)
                .collect();
            let closed: String =
                lines.iter().flat_map(|line| [*line, "\n"]).collect();
            let text =
                format!("{}<<{delimiter}\n{closed}{delimiter}\n", name.0);
            let file = text.parse::<EntryFile>()?;
            let value = lines.join("\n");
            assert_eq!(collect_pairs(&file), [(name.0.clone(), value)]);
            Ok::<(), SetupError>(())
        });
}

#[test]
fn a_heredoc_with_no_name_or_no_delimiter_is_refused() {
    check!().with_type::<HeredocName>().for_each(|name| {
        let nameless = format!("<<{}\nx\n{}\n", name.0, name.0);
        let delimiterless = format!("{}<<\n", name.0);
        for text in [nameless, delimiterless] {
            assert!(matches!(
                text.parse::<EntryFile>(),
                Err(SetupError::BadEntry { .. })
            ));
        }
    });
}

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
