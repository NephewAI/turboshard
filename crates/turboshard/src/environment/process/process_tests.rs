//! Properties of the whole environment read at startup.

use std::path::PathBuf;

mod log_level;

use bolero::check;

use crate::environment::{EnvironmentError, ProcessEnvironment};
use crate::lib_tests::helpers::CaseError;
use crate::lib_tests::helpers::GITHUB;
use turboshard_plan::{EnvVar, RunAttempt, RunId};

#[test]
fn only_github_actions_set_to_true_starts_turboshard() {
    check!().with_type::<(Option<String>, bool)>().for_each(
        |(given, literal)| {
            let value = if *literal {
                Some(String::from("true"))
            } else {
                given.clone()
            };
            let pairs = GITHUB
                .iter()
                .filter(|(name, _)| *name != "GITHUB_ACTIONS")
                .map(|(n, v)| (String::from(*n), String::from(*v)));
            let action = value
                .iter()
                .map(|text| (String::from("GITHUB_ACTIONS"), text.clone()));
            let started = value.as_deref() == Some("true");
            match ProcessEnvironment::from_pairs(pairs.chain(action)) {
                Ok(_) => assert!(started),
                Err(error) => {
                    assert!(!started);
                    assert!(matches!(error, EnvironmentError::NotAction));
                }
            }
            Ok::<(), CaseError>(())
        },
    );
}

#[test]
fn a_step_without_the_launchers_node_or_action_directory_does_not_start() {
    check!()
        .with_generator(0_usize..2)
        .exhaustive()
        .for_each(|which| {
            let gone = ["TURBOSHARD_NODE", "TURBOSHARD_ACTION_DIR"][*which];
            let pairs = GITHUB
                .iter()
                .filter(|(name, _)| *name != gone)
                .map(|(n, v)| (String::from(*n), String::from(*v)));
            let started = ProcessEnvironment::from_pairs(pairs);
            assert!(matches!(started, Err(EnvironmentError::NoLauncher)));
        });
}

#[test]
fn a_complete_github_step_reads_its_run_and_runner_values() {
    check!().with_type::<(u64, u32, String, String)>().for_each(
        |(run_id, attempt, head, runner)| {
            let kept = GITHUB.iter().filter(|(name, _)| !name.contains("RUN_"));
            let pairs = kept.map(|(n, v)| (String::from(*n), String::from(*v)));
            let set = |n: &str, v: String| (String::from(n), v);
            let environment = ProcessEnvironment::from_pairs(pairs.chain([
                set("GITHUB_RUN_ID", run_id.to_string()),
                set("GITHUB_RUN_ATTEMPT", attempt.to_string()),
                set("GITHUB_HEAD_REF", head.clone()),
                set("RUNNER_NAME", runner.clone()),
            ]))?;
            let inherited = environment.base_env().0;
            let name = inherited.get(&EnvVar::from("RUNNER_NAME"));
            assert_eq!(name, Some(runner));
            assert_eq!(environment.run.run_id, Some(RunId(*run_id)));
            assert_eq!(environment.run.run_attempt, Some(RunAttempt(*attempt)));
            let head_ref = environment.run.head_ref;
            assert_eq!(head_ref.as_ref(), Some(head));
            let name = environment.runner.name;
            assert_eq!(name.as_ref(), Some(runner));
            Ok::<(), EnvironmentError>(())
        },
    );
}

#[test]
fn a_complete_github_step_reads_its_files_paths_and_names() {
    let pairs = GITHUB
        .iter()
        .map(|(n, v)| (String::from(*n), String::from(*v)));
    let environment = ProcessEnvironment::from_pairs(pairs).unwrap();
    assert_eq!(environment.runner.os, Some("Linux".to_owned()));
    assert_eq!(environment.runner.arch, Some("X64".to_owned()));
    let files = environment.files;
    assert_eq!(files.output, Some(PathBuf::from("/runner/output")));
    assert_eq!(files.path, Some(PathBuf::from("/runner/path")));
    assert_eq!(environment.run.workspace, PathBuf::from("/work"));
    let repository = environment.run.repository;
    assert_eq!(repository.as_deref(), Some("nephewai/turboshard"));
    assert_eq!(environment.executable, None);
}

#[test]
fn the_launchers_trace_shim_is_read_as_a_path_and_may_be_missing() {
    let pairs = || {
        GITHUB
            .iter()
            .map(|(n, v)| (String::from(*n), String::from(*v)))
    };
    let without = ProcessEnvironment::from_pairs(pairs()).unwrap();
    assert_eq!(without.trace_shim(), None);
    let shim = String::from("/action/bin/linux-x64/trace-shim.so");
    let with = ProcessEnvironment::from_pairs(
        pairs().chain([(String::from("TURBOSHARD_TRACE_SHIM"), shim.clone())]),
    )
    .unwrap();
    assert_eq!(with.trace_shim(), Some(PathBuf::from(shim)));
}
