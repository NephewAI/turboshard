//! Shared by the report's properties.

use bolero_generator::TypeGenerator;
use turboshard_plan::{CapName, ShardName, TaskKey};
use turboshard_setups::StepOutput;

use super::super::ShardReport;
use turboshard_setups::FailedSetupError;
use turboshard_setups::protocol::{
    AnnotationLevel, EntryFile, NameComparison, ProtocolError, RunAnnotation,
    RunnerProtocol,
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
    /// The annotations the report should raise, written independently.
    fn expected_annotations(
        failed: &[SummaryTask],
        setup: Option<&FailedSetupError>,
    ) -> String {
        let mut protocol = RunnerProtocol::new(vec![], vec![], vec![], vec![]);
        let mut raise = |text: String, title: &str| {
            let annotation =
                RunAnnotation::new(text).with_title(String::from(title));
            protocol
                .write_annotation(AnnotationLevel::Error, &annotation)
                .ok();
        };
        for task in failed {
            let reason = match (task.error_line().clone(), task.exit_status()) {
                (error, _) if !error.is_empty() => error,
                (_, Some(code)) => format!("exit {}", code.0),
                (_, None) => "failed".to_owned(),
            };
            raise(format!("{}: {reason}", task.task_id), "Failed task");
        }
        if let Some(setup) = setup {
            raise(setup.to_string(), "Failed setup");
        }
        String::from_utf8_lossy(&protocol.into_parts().log).into_owned()
    }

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
        let parts = protocol.into_parts();
        let log = String::from_utf8_lossy(&parts.log);
        assert_eq!(log, Self::expected_annotations(&failed, setup.as_ref()));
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
) -> Result<EntryPairs, ProtocolError> {
    let report = ShardReport {
        shard,
        failed: &[],
        setup: None,
        timings: &[],
        outputs,
    };
    let mut protocol = RunnerProtocol::new(vec![], vec![], vec![], vec![]);
    report.write_failure_report(&mut protocol)?;
    let bytes = protocol.into_parts().outputs;
    let written = String::from_utf8_lossy(&bytes);
    let read = written.parse::<EntryFile>()?;
    Ok(read
        .file_entries()
        .iter()
        .map(|entry| (entry.name.to_string(), entry.value.clone()))
        .collect())
}
