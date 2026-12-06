//! Properties of the whole environment read at startup.

use std::path::PathBuf;

use bolero::check;

use crate::environment::known_var::KnownVar;
use crate::environment::{
    DeclaredAction, EnvironmentError, ProcessEnvironment,
};
use crate::tests::support::CaseError;
use crate::tests::support::{GITHUB, hosted_step_variables};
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
fn every_variable_read_is_named_once() {
    check!()
        .with_generator(0..KnownVar::ALL.len())
        .exhaustive()
        .for_each(|index| {
            let names = ProcessEnvironment::variable_names();
            let inputs = DeclaredAction::variable_names().count();
            let known = KnownVar::ALL.len();
            assert_eq!(names.len(), known.saturating_add(inputs));
            let var = KnownVar::ALL.get(*index);
            assert!(var.is_some_and(|var| names.contains(&var.0.to_owned())));
        });
}
