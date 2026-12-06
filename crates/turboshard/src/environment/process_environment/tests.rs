//! Properties of the whole environment read at startup.

use std::path::PathBuf;

use bolero::check;

use crate::environment::{EnvironmentError, ProcessEnvironment};
use crate::tests::support::CaseError;
use crate::tests::support::{
    GITHUB, generate_log_levels, hosted_step_variables,
};
use tracing_subscriber::filter::LevelFilter;
use turboshard_plan::{EnvVar, RunAttempt, RunId};
use turboshard_setups::{RunnerArch, RunnerOs};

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
    check!().with_type::<bool>().exhaustive().for_each(|_| {
        let pairs = GITHUB
            .iter()
            .map(|(n, v)| (String::from(*n), String::from(*v)));
        let environment = ProcessEnvironment::from_pairs(pairs)?;
        assert_eq!(environment.runner.os, Some(RunnerOs::Linux));
        assert_eq!(environment.runner.arch, Some(RunnerArch::X64));
        assert_eq!(
            environment.files.output,
            Some(PathBuf::from("/runner/output"))
        );
        assert_eq!(
            environment.files.state,
            Some(PathBuf::from("/runner/state"))
        );
        assert_eq!(environment.run.workspace, Some(PathBuf::from("/work")));
        let repository = environment.run.repository;
        assert_eq!(repository.as_deref(), Some("nephewai/turboshard"));
        Ok::<(), EnvironmentError>(())
    });
}

#[test]
fn the_executable_is_unknown_until_given_and_is_never_a_variable() {
    check!().with_type::<String>().for_each(|path| {
        let environment =
            ProcessEnvironment::from_pairs(hosted_step_variables(Vec::new()))?;
        assert_eq!(environment.executable, None);
        let given = environment.with_executable(PathBuf::from(path));
        assert_eq!(given.executable, Some(PathBuf::from(path)));
        Ok::<(), CaseError>(())
    });
}

#[test]
fn the_log_level_is_turboshard_log_else_debug_under_runner_debug_else_warn() {
    check!()
        .with_generator((
            generate_log_levels(),
            bolero::produce::<(bool, bool, bool)>(),
        ))
        .for_each(|(level, (named, debug, shout))| {
            let text = level.to_string().to_lowercase();
            let text = if *shout { text.to_uppercase() } else { text };
            let debug = debug
                .then(|| (String::from("RUNNER_DEBUG"), String::from("1")));
            let log = named.then(|| (String::from("TURBOSHARD_LOG"), text));
            let environment = ProcessEnvironment::from_pairs(
                hosted_step_variables(debug.iter().cloned().chain(log)),
            )?;
            let fallback = if debug.is_some() {
                LevelFilter::DEBUG
            } else {
                LevelFilter::WARN
            };
            let expected = if *named { *level } else { fallback };
            assert_eq!(environment.log, expected);
            Ok::<(), EnvironmentError>(())
        });
}
