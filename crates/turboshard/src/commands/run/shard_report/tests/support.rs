//! Shared by the report's properties.

use turboshard_setups::SetupError;
use bolero_generator::TypeGenerator;
use turboshard_plan::{CapName, ShardName, TaskKey};
use turboshard_setups::StepOutput;

use super::super::ShardReport;
use turboshard_setups::FailedSetupError;
use turboshard_setups::protocol::{
    EntryFile, NameComparison, RunnerProtocol,
};
use turboshard_turbo::summary::TaskExitCode;
use turboshard_turbo::summary::{SummaryTask, TaskExecution};

/// A failed task before it is built.
#[derive(Debug, Clone, TypeGenerator)]
pub(super) struct GeneratedFailure {
    /// The task.
    task: TaskKey,
    /// Its exit code.
    exit: Option<TaskExitCode>,
    /// Its first error line.
    error: String,
}

/// A shard's findings, before they are built.
#[derive(Debug, Clone, TypeGenerator)]
pub(super) struct GeneratedFindings {
    /// The failed tasks.
    tasks: Vec<GeneratedFailure>,
    /// The setup that failed.
    setup: Option<(CapName, String)>,
    /// The shard.
    shard: ShardName,
}

impl GeneratedFindings {
    /// The failed tasks, built.
    fn build_failed_tasks(&self) -> Vec<SummaryTask> {
        let build = |each: &GeneratedFailure| SummaryTask {
            task_id: each.task.clone(),
            hash: None,
            execution: Some(TaskExecution {
                exit_code: each.exit,
                error: Some(each.error.clone()),
            }),
        };
        self.tasks.iter().map(build).collect()
    }

    /// The failed setup, built.
    fn build_setup_failure(&self) -> Option<FailedSetupError> {
        let (capability, reason) = self.setup.clone()?;
        Some(FailedSetupError { capability, reason })
    }

    /// Publishes the report; each failure is an annotation and an id.
    pub(super) fn publish_report(&self) {
        let (failed, setup) =
            (self.build_failed_tasks(), self.build_setup_failure());
        let report = ShardReport {
            shard: &self.shard,
            failed: &failed,
            setup: setup.as_ref(),
            timings: &[],
            outputs: &[],
        };
        let mut protocol = RunnerProtocol::new(vec![], vec![], vec![], vec![]);
        report.write_failure_report(&mut protocol).ok();
        let parts = protocol;
        let log = String::from_utf8_lossy(&parts.log);
        assert_eq!(log.matches("title=Failed task").count(), failed.len());
        let setups = usize::from(setup.is_some());
        assert_eq!(log.matches("title=Failed setup").count(), setups);
        let text = String::from_utf8_lossy(&parts.outputs);
        let outputs: EntryFile = text.parse().unwrap_or_default();
        let latest = outputs.latest_values(NameComparison::IgnoreCase);
        let ids: Vec<String> =
            failed.iter().map(|each| each.task_id.to_string()).collect();
        let got = latest.get("failed").map(ToString::to_string);
        assert_eq!(got, Some(ids.join(" ")));
        let summary = String::from_utf8_lossy(&parts.summary);
        assert_eq!(summary.is_empty(), failed.is_empty() && setup.is_none());
    }
}

/// A name and value per entry.
pub(super) type EntryPairs = Vec<(String, String)>;

/// The name and value of each entry a report writes to the outputs file.
pub(super) fn read_back_outputs(
    shard: &ShardName,
    outputs: &[StepOutput],
) -> Result<EntryPairs, SetupError> {
    let report = ShardReport {
        shard,
        failed: &[],
        setup: None,
        timings: &[],
        outputs,
    };
    let mut protocol = RunnerProtocol::new(vec![], vec![], vec![], vec![]);
    report.write_failure_report(&mut protocol)?;
    let bytes = protocol.outputs;
    let written = String::from_utf8_lossy(&bytes);
    let read = written.parse::<EntryFile>()?;
    Ok(read
        .file_entries()
        .iter()
        .map(|entry| (entry.name.to_string(), entry.value.clone()))
        .collect())
}
