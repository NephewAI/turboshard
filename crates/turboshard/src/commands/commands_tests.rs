//! Choosing a command from the inputs and running it.

pub(crate) mod helpers;

use std::path::{Path, PathBuf};

use rstest::rstest;

use self::helpers::run_case_on_runtime;
use super::*;
use crate::lib_tests::helpers::hosted_step_variables;
use turboshard_setups::protocol::{EntryFile, NameComparison, PathFile};

/// Builds the step's environment with `command` as the input, and the runner's
/// files in `directory` when given.
fn build_environment(
    command: Option<&str>,
    directory: Option<&Path>,
) -> ProcessEnvironment {
    let file = |var: &str, name: &str| {
        let path = directory?.join(name);
        Some((var.to_owned(), path.to_string_lossy().into_owned()))
    };
    let command =
        command.map(|text| ("INPUT_COMMAND".to_owned(), text.to_owned()));
    let pairs = command
        .into_iter()
        .chain(file("GITHUB_OUTPUT", "output"))
        .chain(file("GITHUB_STEP_SUMMARY", "summary"))
        .chain(file("GITHUB_PATH", "path"));
    ProcessEnvironment::from_pairs(hosted_step_variables(pairs))
        .expect("the step variables are complete")
}

#[rstest]
#[case::plan(" plan ", CommandName::Plan)]
#[case::run("run", CommandName::Run)]
#[case::gate("gate", CommandName::Gate)]
#[case::install("\tinstall\n", CommandName::Install)]
#[case::checkout_set("checkout-set", CommandName::CheckoutSet)]
fn the_command_input_names_one_of_five_commands(
    #[case] text: &str,
    #[case] expected: CommandName,
) {
    let environment = build_environment(Some(text), None);
    let name = CommandName::try_from(&environment.inputs);
    assert_eq!(name.expect("a known command"), expected);
}

#[rstest]
#[case::unset(None, "no `command` input")]
#[case::empty(Some(""), "no `command` input")]
#[case::unknown(Some("deploy"), "unknown command `deploy`")]
#[case::uppercase(Some("PLAN"), "unknown command `PLAN`")]
#[case::padded_unknown(Some(" deploy "), "unknown command ` deploy `")]
fn any_other_command_text_is_an_input_error(
    #[case] text: Option<&str>,
    #[case] message: &str,
) {
    let environment = build_environment(text, None);
    let error = CommandName::try_from(&environment.inputs).unwrap_err();
    assert!(error.to_string().starts_with(message), "{error}");
}

#[test]
fn checkout_set_reads_its_shard_and_fails_without_a_cache() {
    let shard = r#"{"name":"n","group":"g","index":1,"pool":"p",
        "runs-on":"x","needs":{},"has":{},"plan":{"attempt":1,
        "step":{"job":"plan","action":"__run"},"store":"turbo"}}"#;
    let pairs = [("INPUT_COMMAND", "checkout-set"), ("INPUT_SHARD", shard)]
        .map(|(name, value)| (name.to_owned(), value.to_owned()));
    let environment =
        ProcessEnvironment::from_pairs(hosted_step_variables(pairs))
            .expect("the step variables are complete");
    let chosen = ChosenCommand::try_from(&environment).expect("a command");
    assert!(matches!(chosen, ChosenCommand::CheckoutSet(_)));
    let ran = run_case_on_runtime(chosen.run_command(&environment));
    assert!(ran.expect("the runtime runs").is_err());
}

#[rstest]
#[case::plan("plan", true)]
#[case::gate("gate", true)]
#[case::install("install", true)]
#[case::run_needs_a_shard("run", false)]
#[case::checkout_set_needs_a_shard("checkout-set", false)]
fn a_named_command_is_read_and_fails_without_its_files(
    #[case] text: &str,
    #[case] is_read: bool,
) {
    let environment = build_environment(Some(text), None);
    let chosen = ChosenCommand::try_from(&environment);
    assert_eq!(chosen.is_ok(), is_read, "{chosen:?}");
    if let Ok(command) = chosen {
        let ran = run_case_on_runtime(command.run_command(&environment));
        assert!(ran.expect("the runtime runs").is_err());
    }
}

#[test]
fn install_appends_the_running_binary_to_the_runners_files() {
    let directory = tempfile::tempdir().unwrap();
    let binary = PathBuf::from("/opt/tools/turboshard");
    let mut environment =
        build_environment(Some("install"), Some(directory.path()));
    environment.executable = Some(binary);
    let installing = ChosenCommand::Install.run_command(&environment);
    assert!(run_case_on_runtime(installing).unwrap().is_ok());
    let read =
        |name: &str| std::fs::read_to_string(directory.path().join(name));
    let outputs = read("output").unwrap().parse::<EntryFile>().unwrap();
    let latest = outputs.latest_values(NameComparison::IgnoreCase);
    let bin = latest.get("bin").map(ToString::to_string);
    assert_eq!(bin.as_deref(), Some("/opt/tools/turboshard"));
    let on_path = PathFile::from(read("path").unwrap().as_str());
    assert_eq!(on_path.directory_paths(), [PathBuf::from("/opt/tools")]);
}

#[test]
fn without_the_running_binary_install_fails_and_writes_nothing() {
    let directory = tempfile::tempdir().unwrap();
    let environment =
        build_environment(Some("install"), Some(directory.path()));
    let installing = ChosenCommand::Install.run_command(&environment);
    assert!(run_case_on_runtime(installing).unwrap().is_err());
    let outputs = std::fs::read_to_string(directory.path().join("output"));
    assert_eq!(outputs.unwrap(), "");
}
