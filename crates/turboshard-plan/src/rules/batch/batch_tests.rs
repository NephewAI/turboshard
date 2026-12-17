//! Property tests for the batch definition and its checked values.

use bolero::check;

use super::*;

/// Splits shell text into words the way a POSIX shell does for single
/// quotes and backslashes.
fn split_shell_words(text: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word: Option<String> = None;
    let mut quoted = false;
    let mut escaped = false;
    for each in text.chars() {
        match (quoted, escaped, each) {
            (true, _, '\'') => quoted = false,
            (false, true, other) => {
                escaped = false;
                word.get_or_insert_default().push(other);
            }
            (false, false, '\\') => escaped = true,
            (false, false, '\'') => {
                quoted = true;
                word.get_or_insert_default();
            }
            (false, false, ' ') => words.extend(word.take()),
            (_, _, other) => word.get_or_insert_default().push(other),
        }
    }
    words.extend(word);
    words
}

#[test]
fn quoted_directories_split_back_into_the_same_directories() {
    check!().with_type::<Vec<String>>().for_each(|dirs| {
        let command = BatchCommand::try_from("{dirs}".to_owned()).unwrap();
        assert_eq!(&split_shell_words(&command.fill_dirs(dirs)), dirs);
    });
}

#[test]
fn a_command_keeps_its_text_around_every_placeholder() {
    check!()
        .with_type::<(BatchCommand, Vec<String>)>()
        .for_each(|(command, dirs)| {
            let text = String::from(command.clone());
            let filled = command.fill_dirs(dirs);
            let quoted = BatchCommand::try_from("{dirs}".to_owned())
                .unwrap()
                .fill_dirs(dirs);
            assert_eq!(filled, text.replace("{dirs}", &quoted));
        });
}

#[test]
fn a_command_is_accepted_exactly_when_it_holds_the_placeholder() {
    check!().with_type::<String>().for_each(|text| {
        let made = BatchCommand::try_from(text.clone());
        assert_eq!(made.is_ok(), text.contains("{dirs}"));
        if let Err(error) = made {
            assert_eq!(error, BatchTextError::MissingDirs(text.clone().into()));
            assert!(error.to_string().contains(text));
        }
    });
}

#[test]
fn a_prefix_and_a_tail_are_accepted_exactly_when_not_empty() {
    check!().with_type::<String>().for_each(|text| {
        let prefix = BatchScript::try_from(text.clone());
        let tail = BatchTail::try_from(text.clone());
        assert_eq!(prefix.is_ok(), !text.is_empty());
        assert_eq!(tail.is_ok(), !text.is_empty());
        match (prefix, tail) {
            (Ok(prefix), Ok(tail)) => {
                assert_eq!(prefix.as_ref(), text);
                assert_eq!(String::from(tail), *text);
            }
            (prefix, tail) => {
                assert_eq!(prefix.err(), Some(BatchTextError::Empty));
                assert_eq!(tail.err(), Some(BatchTextError::Empty));
                assert!(BatchTextError::Empty.to_string().contains("empty"));
            }
        }
    });
}

#[test]
fn a_script_matches_exactly_the_text_it_holds() {
    check!().with_type::<(BatchScript, String)>().for_each(
        |(script, other)| {
            let text = String::from(script.clone());
            assert!(script.is_script(&text));
            assert_eq!(script.is_script(other), *other == text);
            assert!(!script.is_script(&format!("{text}{other}x")));
        },
    );
}

#[test]
fn a_batch_size_is_a_whole_number_from_1_to_256() {
    check!().with_type::<i32>().for_each(|number| {
        let wanted = (1..=256).contains(number);
        let from_json =
            serde_json::from_value::<MaxBatchMembers>((*number).into());
        assert_eq!(from_json.is_ok(), wanted);
        let from_text = serde_json::from_value::<MaxBatchMembers>(
            number.to_string().into(),
        );
        assert!(from_text.is_err());
        let made = u16::try_from(*number)
            .map_err(|_| ())
            .and_then(|n| MaxBatchMembers::try_from(n).map_err(|_| ()));
        assert_eq!(made.is_ok(), wanted);
    });
}

#[test]
fn a_bad_batch_size_names_the_number_it_got() {
    check!().with_type::<u16>().for_each(|number| {
        if let Err(error) = MaxBatchMembers::try_from(*number) {
            assert!(error.to_string().ends_with(&format!("got {number}")));
        }
    });
}

#[test]
fn a_definition_reads_back_as_itself_and_refuses_unknown_keys() {
    check!()
        .with_type::<BatchDefinition>()
        .for_each(|definition| {
            let json = serde_json::to_value(definition).unwrap();
            let again = serde_json::from_value::<BatchDefinition>(json.clone());
            assert_eq!(again.as_ref().ok(), Some(definition));
            let mut extra = json.clone();
            extra["bogus"] = true.into();
            assert!(serde_json::from_value::<BatchDefinition>(extra).is_err());
            let mut bare = json.clone();
            bare.as_object_mut().unwrap().remove("run");
            assert!(serde_json::from_value::<BatchDefinition>(bare).is_err());
            let mut quiet = json;
            quiet.as_object_mut().unwrap().remove("fail-on");
            let loaded = serde_json::from_value::<BatchDefinition>(quiet);
            assert_eq!(loaded.unwrap().fail_on, BatchFailOn::Error);
        });
}

#[test]
fn rules_find_the_definition_of_exactly_the_names_they_hold() {
    check!()
        .with_type::<(BatchRules, TaskName)>()
        .for_each(|(rules, task)| {
            let json = serde_json::to_value(rules).unwrap();
            let held = json.get(task.to_string()).is_some();
            assert_eq!(rules.find_definition(task).is_some(), held);
            let again = serde_json::from_value::<BatchRules>(json).unwrap();
            assert_eq!(&again, rules);
        });
}
