//! This module holds the properties of the file commands that a protocol
//! writes.

use std::path::{Path, PathBuf};

use bolero::check;

use crate::SetupError;
use crate::protocol::protocol_tests::helpers::HeredocName;
use crate::protocol::{ActionOutput, EntryFile, PathFile, RunnerProtocol};

#[test]
fn outputs_read_back_unchanged_and_in_order() {
    check!()
        .with_type::<Vec<(ActionOutput, String)>>()
        .for_each(|writes| {
            let mut protocol =
                RunnerProtocol::new(vec![], vec![], vec![], vec![]);
            for (output, value) in writes {
                protocol.set_output(*output, &String::from(value.as_str()))?;
            }
            let written =
                String::from_utf8_lossy(&protocol.outputs).into_owned();
            let read = written.parse::<EntryFile>()?;
            let expected: Vec<(String, String)> = writes
                .iter()
                .map(|(output, value)| {
                    (output.output_name().to_string(), value.clone())
                })
                .collect();
            let actual: Vec<(String, String)> = read
                .file_entries()
                .iter()
                .map(|e| (e.name.to_string(), e.value.clone()))
                .collect();
            assert_eq!(actual, expected);
            Ok::<(), SetupError>(())
        });
}

#[test]
fn json_outputs_are_one_line_and_read_back_whole() {
    check!().with_type::<Vec<String>>().for_each(|strings| {
        let mut protocol = RunnerProtocol::new(vec![], vec![], vec![], vec![]);
        protocol.set_json(ActionOutput::Matrices, strings)?;
        let written = String::from_utf8_lossy(&protocol.outputs).into_owned();
        let read = written.parse::<EntryFile>()?;
        let value =
            read.file_entries().first().map(|entry| entry.value.clone());
        let value = value.unwrap_or_default();
        assert!(!value.contains('\n'));
        let back: Vec<String> = serde_json::from_str(&value)?;
        assert_eq!(&back, strings);
        Ok::<(), SetupError>(())
    });
}

#[test]
fn summaries_append_each_ending_in_a_line_break() {
    check!().with_type::<Vec<String>>().for_each(|chunks| {
        let mut protocol = RunnerProtocol::new(vec![], vec![], vec![], vec![]);
        for chunk in chunks {
            protocol.append_summary(&String::from(chunk.as_str()))?;
        }
        let written = String::from_utf8_lossy(&protocol.summary).into_owned();
        let expected: String = chunks
            .iter()
            .map(|chunk| {
                if chunk.ends_with('\n') {
                    chunk.clone()
                } else {
                    format!("{chunk}\n")
                }
            })
            .collect();
        assert_eq!(written, expected);
        Ok::<(), SetupError>(())
    });
}

#[test]
fn a_directory_reads_back_from_the_path_file_unless_a_line_can_not_hold_it() {
    check!().with_type::<String>().for_each(|directory| {
        let mut protocol = RunnerProtocol::new(vec![], vec![], vec![], vec![]);
        let added = protocol.add_path(Path::new(directory));
        let written = String::from_utf8_lossy(&protocol.path).into_owned();
        let read = PathFile::from(written.as_str());
        if directory.starts_with('\u{feff}') {
            return Ok(());
        }
        if directory.is_empty() || directory.contains(['\n', '\r']) {
            assert!(matches!(added, Err(SetupError::BadPath)));
            assert!(read.directory_paths().is_empty());
        } else {
            assert!(added.is_ok());
            assert_eq!(read.directory_paths(), [PathBuf::from(directory)]);
        }
        Ok::<(), SetupError>(())
    });
}

#[test]
fn named_outputs_read_back_under_their_names_in_order() {
    check!()
        .with_type::<Vec<(HeredocName, String)>>()
        .for_each(|writes| {
            let mut protocol =
                RunnerProtocol::new(vec![], vec![], vec![], vec![]);
            for (name, value) in writes {
                protocol.set_named_output(&name.0, value)?;
            }
            let written =
                String::from_utf8_lossy(&protocol.outputs).into_owned();
            let read = written.parse::<EntryFile>()?;
            let actual: Vec<(String, String)> = read
                .file_entries()
                .iter()
                .map(|e| (e.name.to_string(), e.value.clone()))
                .collect();
            let expected: Vec<(String, String)> = writes
                .iter()
                .map(|(name, value)| (name.0.clone(), value.clone()))
                .collect();
            assert_eq!(actual, expected);
            Ok::<(), SetupError>(())
        });
}
