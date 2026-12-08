//! Properties of choosing a command from the inputs and running it.

pub(crate) mod command_cases;

use std::path::{Path, PathBuf};

use bolero::check;

use self::command_cases::{CaseError, CommandRunCase};
use super::*;
use crate::commands::commands_tests::command_cases::mock::run_case_on_runtime;
use turboshard_setups::protocol::{EntryFile, NameComparison, PathFile};

#[test]
fn the_command_input_names_one_of_four_commands() {
    check!()
        .with_type::<(CommandRunCase, CommandName)>()
        .for_each(|(run, name)| {
            let mut run = run.clone();
            run.command =
                Some(format!(" {} ", format!("{name:?}").to_lowercase()));
            let environment = run.build_environment(None)?;
            assert_eq!(CommandName::try_from(&environment.inputs)?, *name);
            Ok::<(), CaseError>(())
        });
}

#[test]
fn any_other_command_text_is_an_input_error_naming_it() {
    check!().with_type::<CommandRunCase>().for_each(|run| {
        let environment = run.build_environment(None)?;
        let known = ["plan", "run", "gate", "install"];
        let valid = run
            .command
            .as_deref()
            .map(str::trim)
            .is_some_and(|t| known.contains(&t));
        let parsed = CommandName::try_from(&environment.inputs);
        match (parsed, run.command.as_deref()) {
            (Err(EnvironmentError::NoCommand), None) => {}
            (Err(EnvironmentError::NoCommand), Some(t)) => {
                assert!(t.is_empty());
            }
            (Err(EnvironmentError::UnknownCommand { given }), Some(text)) => {
                assert!(!valid && given.as_str() == text);
            }
            (Ok(_), _) => assert!(valid),
            (Err(other), _) => return Err(other.into()),
        }
        Ok::<(), CaseError>(())
    });
}

#[test]
fn install_appends_the_running_binary_to_the_runners_files() {
    check!()
        .with_type::<CommandRunCase>()
        .with_iterations(8)
        .for_each(|run| {
            let directory = tempfile::tempdir()?;
            let binary = PathBuf::from("/opt/tools/turboshard");
            let environment = run
                .build_environment(Some(directory.path()))?
                .with_executable(binary.clone());
            let installed = run_case_on_runtime(
                ChosenCommand::Install.run_command(&environment),
            )?;
            assert!(installed.is_ok());
            let read = |name: &str| {
                std::fs::read_to_string(directory.path().join(name))
            };
            let outputs = read("output")?.parse::<EntryFile>()?;
            let latest = outputs.latest_values(NameComparison::IgnoreCase);
            let bin = latest.get("bin").map(ToString::to_string);
            assert_eq!(bin, binary.to_str().map(str::to_owned));
            let on_path = PathFile::from(read("path")?.as_str());
            let parent = binary.parent().map(Path::to_path_buf);
            assert_eq!(on_path.directory_paths(), parent.as_slice());
            Ok::<(), CaseError>(())
        });
}

#[test]
fn a_named_command_is_read_and_fails_without_its_files() {
    check!()
        .with_type::<(CommandRunCase, CommandName)>()
        .with_iterations(8)
        .for_each(|(run, name)| {
            let mut run = run.clone();
            run.command = Some(format!("{name:?}").to_lowercase());
            let environment = run.build_environment(None)?;
            let chosen = ChosenCommand::try_from(&environment).ok();
            assert_eq!(chosen.is_some(), *name != CommandName::Run);
            let Some(command) = chosen else {
                return Ok(());
            };
            let read = matches!(
                (&command, name),
                (ChosenCommand::Plan(_), CommandName::Plan)
                    | (ChosenCommand::Gate(_), CommandName::Gate)
                    | (ChosenCommand::Install, CommandName::Install)
            );
            assert!(read);
            let failed =
                run_case_on_runtime(command.run_command(&environment))?;
            assert!(failed.is_err());
            Ok::<(), CaseError>(())
        });
}

#[test]
fn without_the_running_binary_install_fails_and_writes_nothing() {
    check!()
        .with_type::<CommandRunCase>()
        .with_iterations(8)
        .for_each(|run| {
            let directory = tempfile::tempdir()?;
            let environment = run.build_environment(Some(directory.path()))?;
            let installing = ChosenCommand::Install.run_command(&environment);
            assert!(run_case_on_runtime(installing)?.is_err());
            let outputs =
                std::fs::read_to_string(directory.path().join("output"));
            assert_eq!(outputs?, "");
            Ok::<(), CaseError>(())
        });
}
