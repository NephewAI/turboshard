//! The environment method that looks up newer runs on GitHub for the gate.

mod same_workflow;

use self::same_workflow::SameWorkflow;
use super::NewerRun;
use crate::environment::ProcessEnvironment;
use crate::github::GitHubClient;

impl ProcessEnvironment {
    /// # Find Newer Run
    ///
    /// Asks GitHub whether a run of the same workflow, event and branch has a
    /// higher run id than this one.
    pub async fn find_newer_run(&self) -> eyre::Result<NewerRun> {
        let github = GitHubClient::try_from(self)?;
        let same = SameWorkflow::try_from(&self.run)?;
        let runs = github.workflow_runs(&same.query).await?;
        let newer = runs.iter().any(|found| found.id.0 > same.this.0);
        Ok(if newer {
            NewerRun::Exists
        } else {
            NewerRun::Absent
        })
    }
}

#[cfg(test)]
mod io_tests;
