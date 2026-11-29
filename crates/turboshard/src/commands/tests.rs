//! Properties of choosing and running a command.

mod named;
pub(crate) mod support;

use std::path::{Path, PathBuf};

use bolero::check;

use self::support::{CaseError, Run};
use super::*;
use crate::commands::tests::support::mock::Block;
use turboshard_setups::protocol::{EntryFile, EntryKeys, PathFile};

#[test]
fn the_command_input_names_one_of_four_commands() {
    check!()
        .with_type::<(Run, CommandName)>()
        .for_each(|(run, name)| {
            let mut run = run.clone();
            run.command =
                Some(format!(" {} ", format!("{name:?}").to_lowercase()));
            let environment = run.environment(None)?;
            assert_eq!(CommandName::of(&environment.inputs)?, *name);
            Ok::<(), CaseError>(())
        });
}

#[test]
fn any_other_command_text_is_an_input_error_naming_it() {
    check!().with_type::<Run>().for_each(|run| {
        let environment = run.environment(None)?;
        let known = ["plan", "run", "gate", "install"];
        let valid = run
            .command
            .as_deref()
            .map(str::trim)
            .is_some_and(|t| known.contains(&t));
        match (CommandName::of(&environment.inputs), run.command.as_deref()) {
            (Err(InputError::NoCommand), None) => {}
            (Err(InputError::NoCommand), Some(text)) => {
                assert!(text.is_empty());
            }
            (Err(InputError::UnknownCommand { given }), Some(text)) => {
                assert!(!valid && given.as_str() == text);
            }
            (Ok(_), _) => assert!(valid),
            (Err(other), _) => return Err(CaseError::Input(other)),
        }
        Ok::<(), CaseError>(())
    });
}

#[test]
fn a_gate_with_nothing_to_judge_fails() {
    check!().with_type::<Run>().for_each(|run| {
        let environment = run.environment(None)?;
        let nothing = GateInputs {
            results: None,
            plan_result: None,
            pass: None,
            fail: None,
        };
        let failure =
            Block::on(Command::Gate(nothing).dispatch(&environment))?.err();
        assert!(failure.is_some());
        Ok::<(), CaseError>(())
    });
}

#[test]
fn install_appends_the_running_binary_to_the_runners_files() {
    check!()
        .with_type::<Run>()
        .with_iterations(8)
        .for_each(|run| {
            let directory = tempfile::tempdir()?;
            let binary = PathBuf::from("/opt/tools/turboshard");
            let environment = run
                .environment(Some(directory.path()))?
                .with_executable(binary.clone());
            let installed = Block::on(Command::Install.dispatch(&environment))?;
            assert!(installed.is_ok());
            let read = |name: &str| {
                std::fs::read_to_string(directory.path().join(name))
            };
            let outputs = read("output")?.parse::<EntryFile>()?;
            let latest = outputs.latest_values(EntryKeys::IgnoreCase);
            let bin = latest.get("bin").map(ToString::to_string);
            assert_eq!(bin, binary.to_str().map(str::to_owned));
            let on_path = PathFile::from(read("path")?.as_str());
            let parent = binary.parent().map(Path::to_path_buf);
            assert_eq!(on_path.directory_paths(), parent.as_slice());
            Ok::<(), CaseError>(())
        });
}

#[test]
fn the_gate_command_reads_its_inputs_and_install_needs_the_runners_files() {
    check!()
        .with_type::<Run>()
        .with_iterations(8)
        .for_each(|run| {
            let mut run = run.clone();
            run.command = Some("gate".to_owned());
            let environment = run.environment(None)?;
            let Command::Gate(inputs) = Command::from_inputs(&environment)?
            else {
                return Err(CaseError::Unexpected);
            };
            let blank = |text: &str| text.trim().is_empty();
            let fail = inputs.fail;
            assert_eq!(
                fail,
                Some(run.fail.clone()).filter(|text| !blank(text))
            );
            run.command = Some("install".to_owned());
            let environment = run.environment(None)?;
            assert!(
                Block::on(Command::Install.dispatch(&environment))?.is_err()
            );
            Ok::<(), CaseError>(())
        });
}
