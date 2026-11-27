//! Properties of the whole environment read at startup.

use std::path::PathBuf;

use bolero::check;

use crate::environment::tests::support::{CaseError, GITHUB};
use crate::environment::var::Var;
use crate::environment::{
    Environment, EnvironmentError, Host, RunAttempt, RunId, RunnerArch,
    RunnerOs, VarName, VarValue,
};

#[test]
fn off_github_nothing_is_required() {
    check!().with_type::<[bool; 21]>().for_each(|removed| {
        let required: Vec<&str> =
            Var::REQUIRED_ON_GITHUB.iter().map(|var| var.0).collect();
        let gone: Vec<&str> = required
            .iter()
            .zip(removed)
            .filter(|(_, r)| **r)
            .map(|(n, _)| *n)
            .collect();
        let kept = GITHUB.iter().filter(|(name, _)| {
            !gone.contains(name) && *name != "GITHUB_ACTIONS"
        });
        let pairs = kept.map(|(n, v)| (VarName::from(*n), VarValue::from(*v)));
        let environment = Environment::from_pairs(pairs)?;
        assert!(!environment.run.on_github());
        assert_eq!(environment.run.host, Host::Local);
        Ok::<(), EnvironmentError>(())
    });
}

#[test]
fn a_complete_github_step_reads_its_run_and_runner_values() {
    check!().with_type::<(u64, u32, String, String)>().for_each(
        |(run_id, attempt, head, runner)| {
            let kept = GITHUB.iter().filter(|(name, _)| !name.contains("RUN_"));
            let pairs =
                kept.map(|(n, v)| (VarName::from(*n), VarValue::from(*v)));
            let set =
                |n: &str, v: String| (VarName::from(n), VarValue::from(v));
            let environment = Environment::from_pairs(pairs.chain([
                set("GITHUB_RUN_ID", run_id.to_string()),
                set("GITHUB_RUN_ATTEMPT", attempt.to_string()),
                set("GITHUB_HEAD_REF", head.clone()),
                set("RUNNER_NAME", runner.clone()),
            ]))?;
            assert_eq!(environment.run.run_id, Some(RunId(*run_id)));
            assert_eq!(environment.run.run_attempt, Some(RunAttempt(*attempt)));
            let head_ref = environment.run.head_ref.map(|r| r.to_string());
            assert_eq!(head_ref.as_ref(), Some(head));
            let name = environment.runner.name.map(|n| n.to_string());
            assert_eq!(name.as_ref(), Some(runner));
            Ok::<(), EnvironmentError>(())
        },
    );
}

#[test]
fn a_complete_github_step_reads_its_files_paths_and_names() {
    check!().with_type::<String>().for_each(|build| {
        let pairs = GITHUB
            .iter()
            .map(|(n, v)| (VarName::from(*n), VarValue::from(*v)));
        let build_var = (
            VarName::from("TURBOSHARD_NO_MATCHING_BUILD"),
            VarValue::from(build.as_str()),
        );
        let environment = Environment::from_pairs(pairs.chain([build_var]))?;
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
        let seen = environment.no_matching_build.map(|b| b.to_string());
        assert_eq!(seen.as_ref(), Some(build));
        let repository = environment.run.repository.map(|r| r.to_string());
        assert_eq!(repository.as_deref(), Some("nephewai/turboshard"));
        Ok::<(), EnvironmentError>(())
    });
}

#[test]
fn the_executable_is_unknown_until_given_and_is_never_a_variable() {
    check!().with_type::<String>().for_each(|path| {
        let environment = Environment::from_pairs([])?;
        assert_eq!(environment.executable, None);
        let given = environment.with_executable(PathBuf::from(path));
        assert_eq!(given.executable, Some(PathBuf::from(path)));
        Ok::<(), CaseError>(())
    });
}
