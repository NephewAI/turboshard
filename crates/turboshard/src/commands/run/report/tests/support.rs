//! Shared by the report's properties.

use bolero_generator::TypeGenerator;
use turboshard_plan::{CapName, ShardName, TaskKey};

use super::super::ShardReport;
use crate::actions::protocol::{EntryFile, Keys, Protocol};
use crate::readiness::{SetupFailed, SetupReason};
use crate::turbo::cache::{ErrorLine, ExitStatus};
use crate::turbo::summary::FailedTask;

/// A failed task before it is built.
#[derive(Debug, Clone, TypeGenerator)]
pub(super) struct Failing {
    /// The task.
    task: TaskKey,
    /// Its exit code.
    exit: Option<ExitStatus>,
    /// Its first error line.
    error: ErrorLine,
}

/// A shard's findings, before they are built.
#[derive(Debug, Clone, TypeGenerator)]
pub(super) struct Findings {
    /// The failed tasks.
    tasks: Vec<Failing>,
    /// The setup that failed.
    setup: Option<(CapName, SetupReason)>,
    /// The shard.
    shard: ShardName,
}

impl Findings {
    /// The failed tasks, built.
    fn failed(&self) -> Vec<FailedTask> {
        let build = |each: &Failing| FailedTask {
            task: each.task.clone(),
            hash: None,
            exit: each.exit,
            error: each.error.clone(),
        };
        self.tasks.iter().map(build).collect()
    }

    /// The failed setup, built.
    fn setup(&self) -> Option<SetupFailed> {
        let (capability, reason) = self.setup.clone()?;
        Some(SetupFailed { capability, reason })
    }

    /// Publishes the report; each failure is an annotation and an id.
    pub(super) fn published(&self) {
        let (failed, setup) = (self.failed(), self.setup());
        let report = ShardReport {
            shard: &self.shard,
            failed: &failed,
            setup: setup.as_ref(),
            timings: &[],
        };
        let mut protocol = Protocol::new(vec![], vec![], vec![], vec![]);
        report.publish(&mut protocol).ok();
        let parts = protocol.into_parts();
        let log = String::from_utf8_lossy(&parts.log);
        let wanted = failed.len().saturating_add(usize::from(setup.is_some()));
        assert_eq!(log.matches("::error ").count(), wanted);
        let text = String::from_utf8_lossy(&parts.outputs);
        let outputs: EntryFile = text.parse().unwrap_or_default();
        let latest = outputs.latest(Keys::IgnoreCase);
        let ids: Vec<String> =
            failed.iter().map(|each| each.task.to_string()).collect();
        let got = latest.get("failed").map(ToString::to_string);
        assert_eq!(got, Some(ids.join(" ")));
        let summary = String::from_utf8_lossy(&parts.summary);
        assert_eq!(summary.is_empty(), failed.is_empty() && setup.is_none());
    }
}
