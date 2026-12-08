//! Test code that builds a gate step's environment and the files it writes.

use std::fs;
use std::sync::atomic::{AtomicU64, Ordering};

use tempfile::TempDir;

use super::CaseError;
use crate::commands::commands_tests::command_cases::mock::{
    MockCase, run_case_on_runtime,
};
use crate::commands::gate::job_results::{JobResult, JobResults};
use crate::commands::gate::verdict::GateVerdict;
use crate::environment::ProcessEnvironment;
use crate::lib_tests::shared_mocks::hosted_step_variables;
use turboshard_plan::{RunAttempt, RunId};
use turboshard_turbo::RunKey;

/// The number of runs that this process stored.
static RUNS: AtomicU64 = AtomicU64::new(1);

/// A gate step: the environment it runs in and the files it writes.
pub(crate) struct StepFixture {
    /// A directory for the runner's files.
    pub(crate) dir: TempDir,
    /// The run that the step belongs to.
    pub(crate) key: RunKey,
    /// The test case that the step belongs to.
    pub(crate) case: MockCase,
}

impl StepFixture {
    /// Creates a step of a new run of this case's repository.
    pub(crate) fn open_step(case: MockCase) -> Result<Self, CaseError> {
        let id = RUNS.fetch_add(1, Ordering::Relaxed);
        let key = RunKey {
            repository: case.repository_name().as_str().into(),
            run: RunId(id),
            attempt: RunAttempt(1),
        };
        Ok(Self {
            dir: tempfile::tempdir()?,
            key,
            case,
        })
    }

    /// Builds the environment of the step, with `more` variables.
    pub(crate) fn build_step_environment(
        &self,
        more: &[(&str, String)],
    ) -> Result<ProcessEnvironment, CaseError> {
        let file =
            |name: &str| self.dir.path().join(name).display().to_string();
        let own = [
            ("GITHUB_REPOSITORY", self.case.repository_name()),
            ("GITHUB_RUN_ID", self.key.run.0.to_string()),
            ("GITHUB_RUN_ATTEMPT", "1".to_owned()),
            ("GITHUB_WORKSPACE", self.dir.path().display().to_string()),
            ("RUNNER_TEMP", self.dir.path().display().to_string()),
            ("GITHUB_OUTPUT", file("output")),
            ("GITHUB_STEP_SUMMARY", file("summary")),
            ("GITHUB_PATH", file("path")),
        ];
        let pairs = own.iter().chain(more).map(|(name, value)| {
            (String::from(*name), String::from(value.as_str()))
        });
        let pairs = self.case.turbo_team_values().into_iter().chain(pairs);
        Ok(ProcessEnvironment::from_pairs(hosted_step_variables(
            pairs,
        ))?)
    }

    /// Reads what the step wrote to one of the runner's files.
    pub(crate) fn read_written_file(&self, name: &str) -> String {
        fs::read_to_string(self.dir.path().join(name)).unwrap_or_default()
    }
}

/// Gives the verdict for two cancelled jobs, asking `environment` for a newer
/// run.
pub(crate) fn judge_cancelled_jobs(
    environment: &ProcessEnvironment,
) -> Result<GateVerdict, CaseError> {
    let results = JobResults(vec![JobResult::Cancelled; 2]);
    let lookup = async || environment.find_newer_run().await;
    let judged = GateVerdict::judge_jobs(&results, JobResult::Success, lookup);
    run_case_on_runtime(judged)?
        .map_err(|error| CaseError::msg(format!("{error:?}")))
}
