//! A gate step: its environment and the files it writes.

use std::fs;
use std::sync::atomic::{AtomicU64, Ordering};

use tempfile::TempDir;

use super::CaseError;
use crate::commands::tests::support::mock::Case;
use crate::environment::Environment;
use turboshard_plan::{RunAttempt, RunId};
use turboshard_turbo::cache::RunKey;

/// How many runs this process stored.
static RUNS: AtomicU64 = AtomicU64::new(1);

/// A gate step: the environment and the files it writes.
pub(crate) struct Step {
    /// A directory for the runner's files.
    pub(crate) dir: TempDir,
    /// The run it belongs to.
    pub(crate) key: RunKey,
    /// The case.
    pub(crate) case: Case,
}

impl Step {
    /// A step of a new run of this case's repository.
    pub(crate) fn open(case: Case) -> Result<Self, CaseError> {
        let id = RUNS.fetch_add(1, Ordering::Relaxed);
        let key = RunKey {
            repository: case.repository().as_str().into(),
            run: RunId(id),
            attempt: RunAttempt(1),
        };
        Ok(Self {
            dir: tempfile::tempdir()?,
            key,
            case,
        })
    }

    /// The environment of the step, with `more` variables.
    pub(crate) fn environment(
        &self,
        more: &[(&str, String)],
    ) -> Result<Environment, CaseError> {
        let file =
            |name: &str| self.dir.path().join(name).display().to_string();
        let own = [
            ("GITHUB_REPOSITORY", self.case.repository()),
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
        let pairs = self.case.turbo().into_iter().chain(pairs);
        Ok(Environment::from_pairs(pairs)?)
    }

    /// The environment of the step, without the runner's files.
    pub(crate) fn environment_without_files(
        &self,
    ) -> Result<Environment, CaseError> {
        self.bare(true)
    }

    /// The environment of the step, without a workspace either.
    pub(crate) fn environment_without_workspace(
        &self,
    ) -> Result<Environment, CaseError> {
        self.bare(false)
    }

    /// The run and the cache, with the checkout if `workspace`.
    fn bare(&self, workspace: bool) -> Result<Environment, CaseError> {
        let own = [
            ("GITHUB_REPOSITORY", self.case.repository()),
            ("GITHUB_RUN_ID", self.key.run.0.to_string()),
            ("GITHUB_RUN_ATTEMPT", "1".to_owned()),
            ("GITHUB_WORKSPACE", self.dir.path().display().to_string()),
            ("RUNNER_TEMP", self.dir.path().display().to_string()),
        ];
        let kept = own
            .iter()
            .filter(|(name, _)| workspace || *name != "GITHUB_WORKSPACE");
        let pairs = kept.map(|(name, value)| {
            (String::from(*name), String::from(value.as_str()))
        });
        let pairs = self.case.turbo().into_iter().chain(pairs);
        Ok(Environment::from_pairs(pairs)?)
    }

    /// What the step wrote to one of the runner's files.
    pub(crate) fn written(&self, name: &str) -> String {
        fs::read_to_string(self.dir.path().join(name)).unwrap_or_default()
    }
}
