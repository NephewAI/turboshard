//! Properties of the runner's protocols.

mod support;

use bolero::check;

use self::support::{Ending, Entries, Piece, Runner};
use super::*;

/// Why a property's setup went wrong.
#[derive(Debug, thiserror::Error)]
enum CaseError {
    /// The protocol failed.
    #[error(transparent)]
    Protocol(#[from] ProtocolError),
    /// A file couldn't be made.
    #[error(transparent)]
    Io(#[from] io::Error),
}

#[test]
fn escaped_command_text_holds_no_syntax_and_reads_back_whole() {
    check!().with_type::<WorkflowCommand>().for_each(|command| {
        let line = command.to_string();
        assert!(!line.contains(['\n', '\r']));
        assert_eq!(
            line.parse::<WorkflowCommand>().ok().as_ref(),
            Some(command)
        );
    });
}

#[test]
fn property_values_hold_no_colon_and_no_comma() {
    check!().with_type::<(Level, Annotation)>().for_each(
        |(level, annotation)| {
            let line = WorkflowCommand::Annotation(*level, annotation.clone())
                .to_string();
            let head = line.split("::").nth(1).unwrap_or_default();
            let present = [
                annotation.title.is_some(),
                annotation.file.is_some(),
                annotation.line.is_some(),
                annotation.col.is_some(),
                annotation.end_line.is_some(),
            ];
            let count = present.iter().filter(|set| **set).count();
            assert_eq!(head.matches(',').count(), count.saturating_sub(1));
        },
    );
}

#[test]
fn escaped_text_reads_back_whole_in_both_places() {
    check!().with_type::<String>().for_each(|text| {
        for escaped in [Escaped::data(text), Escaped::property(text)] {
            assert_eq!(Escaped::unescape(&escaped.to_string()), *text);
        }
        assert!(
            !Escaped::property(text)
                .to_string()
                .contains([':', ',', '\n', '\r'])
        );
    });
}

#[test]
fn outputs_read_back_unchanged_and_in_order() {
    check!()
        .with_type::<Vec<(ActionOutput, String)>>()
        .for_each(|writes| {
            let mut protocol = Protocol::new(vec![], vec![], vec![], vec![]);
            for (output, value) in writes {
                protocol
                    .set_output(*output, &OutputValue::from(value.as_str()))?;
            }
            let written =
                String::from_utf8_lossy(&protocol.into_parts().outputs)
                    .into_owned();
            let read = written.parse::<EntryFile>()?;
            let expected: Vec<(String, String)> = writes
                .iter()
                .map(|(output, value)| {
                    (output.name().to_string(), value.clone())
                })
                .collect();
            let actual: Vec<(String, String)> = read
                .entries()
                .iter()
                .map(|e| (e.name.to_string(), e.value.to_string()))
                .collect();
            assert_eq!(actual, expected);
            Ok::<(), ProtocolError>(())
        });
}

#[test]
fn no_output_value_can_end_its_entry_early() {
    check!().with_type::<(String, String, Seed)>().for_each(
        |(before, after, seed)| {
            let candidate = Delimiter::avoiding("", *seed).to_string();
            for separator in ["", "\n", "\r\n"] {
                let value =
                    format!("{before}{separator}{candidate}{separator}{after}");
                let entry = Entry {
                    name: EntryName::from("name"),
                    value: EntryValue::from(value),
                };
                let read = entry.render(*seed).parse::<EntryFile>()?;
                assert_eq!(read.entries(), [entry]);
            }
            Ok::<(), ProtocolError>(())
        },
    );
}

#[test]
fn a_delimiter_is_never_found_in_the_value_it_guards() {
    check!()
        .with_type::<(String, Seed)>()
        .for_each(|(value, seed)| {
            let delimiter = Delimiter::avoiding(value, *seed).to_string();
            assert!(!value.contains(&delimiter));
        });
}

#[test]
fn json_outputs_are_one_line_and_read_back_whole() {
    check!().with_type::<Vec<String>>().for_each(|strings| {
        let mut protocol = Protocol::new(vec![], vec![], vec![], vec![]);
        protocol.set_json(ActionOutput::Matrices, strings)?;
        let written = String::from_utf8_lossy(&protocol.into_parts().outputs)
            .into_owned();
        let read = written.parse::<EntryFile>()?;
        let value = read.entries().first().map(|entry| entry.value.to_string());
        let value = value.unwrap_or_default();
        assert!(!value.contains('\n'));
        let back: Vec<String> = serde_json::from_str(&value)?;
        assert_eq!(&back, strings);
        Ok::<(), ProtocolError>(())
    });
}

#[test]
fn summaries_append_each_ending_in_a_line_break() {
    check!().with_type::<Vec<String>>().for_each(|chunks| {
        let mut protocol = Protocol::new(vec![], vec![], vec![], vec![]);
        for chunk in chunks {
            protocol.append_summary(&Markdown::from(chunk.as_str()))?;
        }
        let written = String::from_utf8_lossy(&protocol.into_parts().summary)
            .into_owned();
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
        Ok::<(), ProtocolError>(())
    });
}

#[test]
fn a_directory_reads_back_from_the_path_file_unless_a_line_can_not_hold_it() {
    check!().with_type::<String>().for_each(|directory| {
        let mut protocol = Protocol::new(vec![], vec![], vec![], vec![]);
        let added = protocol.add_path(Path::new(directory));
        let written =
            String::from_utf8_lossy(&protocol.into_parts().path).into_owned();
        let read = PathFile::from(written.as_str());
        if directory.starts_with('\u{feff}') {
            return Ok(());
        }
        if directory.is_empty() || directory.contains(['\n', '\r']) {
            assert!(matches!(added, Err(ProtocolError::BadPath)));
            assert!(read.directories().is_empty());
        } else {
            assert!(added.is_ok());
            assert_eq!(read.directories(), [PathBuf::from(directory)]);
        }
        Ok::<(), ProtocolError>(())
    });
}

#[test]
fn a_group_wraps_what_is_logged_inside_it_and_ends_on_drop() {
    check!()
        .with_type::<(Title, Vec<(Level, Annotation)>)>()
        .for_each(|(title, inside)| {
            let mut protocol = Protocol::new(vec![], vec![], vec![], vec![]);
            {
                let mut group = protocol.group(title)?;
                for (level, annotation) in inside {
                    group.annotate(*level, annotation)?;
                }
            }
            let log = String::from_utf8_lossy(&protocol.into_parts().log)
                .into_owned();
            let read: Vec<WorkflowCommand> =
                log.lines().map(str::parse).collect::<Result<_, _>>()?;
            let mut expected = vec![WorkflowCommand::Group(title.clone())];
            expected.extend(inside.iter().map(|(level, annotation)| {
                WorkflowCommand::Annotation(*level, annotation.clone())
            }));
            expected.push(WorkflowCommand::EndGroup);
            assert_eq!(read, expected);
            Ok::<(), ProtocolError>(())
        });
}

#[test]
fn every_nonblank_line_of_a_secret_is_masked() {
    check!().with_type::<Secret>().for_each(|secret| {
        let mut protocol = Protocol::new(vec![], vec![], vec![], vec![]);
        protocol.mask(secret)?;
        let log =
            String::from_utf8_lossy(&protocol.into_parts().log).into_owned();
        let read: Vec<WorkflowCommand> =
            log.lines().map(str::parse).collect::<Result<_, _>>()?;
        let expected: Vec<WorkflowCommand> = secret
            .as_ref()
            .lines()
            .filter(|line| !line.is_empty())
            .map(|line| WorkflowCommand::AddMask(Message::from(line)))
            .collect();
        assert_eq!(read, expected);
        Ok::<(), ProtocolError>(())
    });
}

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
fn text_that_is_no_command_is_refused() {
    check!().with_type::<String>().for_each(|text| {
        let line = format!("{}{text}", text.chars().next().map_or("", |_| "x"));
        assert!(matches!(
            line.parse::<WorkflowCommand>(),
            Err(ProtocolError::NotACommand { .. })
        ));
        for property in ["colour=red", "line=nine", "novalue"] {
            let command = format!("::error {property}::{text}");
            assert!(matches!(
                command.parse::<WorkflowCommand>(),
                Err(ProtocolError::BadProperty { .. })
            ));
        }
    });
}

#[test]
fn every_output_has_a_unique_name_and_a_description_led_by_its_command() {
    check!()
        .with_type::<ActionOutput>()
        .exhaustive()
        .for_each(|output| {
            let name = output.name().to_string();
            assert!(ActionOutput::ALL.contains(output));
            assert!(name.chars().all(|c| c.is_ascii_lowercase()));
            let same = ActionOutput::ALL
                .iter()
                .filter(|other| other.name().to_string() == name);
            assert_eq!(same.count(), 1);
            assert!(output.description().to_string().contains(": "));
        });
}

#[test]
fn the_live_protocol_appends_to_the_runners_files_and_needs_all_three() {
    check!()
        .with_type::<(bool, bool, bool)>()
        .with_iterations(16)
        .for_each(|(a, b, c)| {
            let directory = tempfile::tempdir()?;
            let file = |present: &bool, name: &str| {
                present.then(|| directory.path().join(name))
            };
            let files = RunnerFiles {
                output: file(a, "output"),
                summary: file(b, "summary"),
                path: file(c, "path"),
                ..RunnerFiles::default()
            };
            let live = Protocol::live(&files);
            if *a && *b && *c {
                let mut live = live?;
                live.set_output(
                    ActionOutput::Bin,
                    &OutputValue::from("/bin/x"),
                )?;
                live.set_output(ActionOutput::Tasks, &OutputValue::from("3"))?;
                let written =
                    std::fs::read_to_string(directory.path().join("output"))?;
                assert_eq!(written.parse::<EntryFile>()?.entries().len(), 2);
            } else {
                assert!(matches!(live, Err(ProtocolError::NoFile { .. })));
            }
            Ok::<(), CaseError>(())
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

#[test]
fn outputs_and_state_keys_ignore_case_and_the_last_write_wins() {
    check!()
        .with_type::<(Message, Message, Message)>()
        .for_each(|(name, first, second)| {
            let name: String = name
                .to_string()
                .chars()
                .filter(char::is_ascii_alphanumeric)
                .collect();
            let (upper, lower) = (name.to_uppercase(), name.to_lowercase());
            let text = format!(
                "{name}=1\n{upper}={}\n{lower}={}\n",
                first.to_string().replace(['\n', '\r'], " "),
                second.to_string().replace(['\n', '\r'], " ")
            );
            let read = text.parse::<EntryFile>()?;
            let folded = read.latest(Keys::IgnoreCase);
            assert_eq!(folded.len(), 1);
            let kept = folded.keys().next().map(ToString::to_string);
            assert_eq!(kept, Some(name));
            let wins = second.to_string().replace(['\n', '\r'], " ");
            assert_eq!(
                folded.values().next().map(ToString::to_string),
                Some(wins)
            );
            Ok::<(), ProtocolError>(())
        });
}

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
                let expected =
                    Runner::dictionary(&read, keys == Keys::IgnoreCase);
                let latest: Entries = file
                    .latest(keys)
                    .into_iter()
                    .map(|(name, value)| (name.to_string(), value.to_string()))
                    .collect();
                assert_eq!(latest, expected);
            }
        });
}

#[test]
fn the_path_reader_agrees_with_a_port_of_read_all_lines_and_prepend() {
    check!().with_type::<Message>().for_each(|text| {
        let ours = PathFile::from(text.as_ref());
        let directories: Vec<String> = ours
            .directories()
            .iter()
            .map(|d| d.to_string_lossy().into_owned())
            .collect();
        assert_eq!(directories, Runner::directories(text.as_ref()));
    });
}
