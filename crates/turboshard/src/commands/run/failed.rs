//! The failed tasks of a shard as the runner shows them: error annotations and
//! the `failed` output.

use std::io::Write;
use turboshard_setups::SetupError;

use itertools::Itertools as _;
use turboshard_setups::protocol::{
    ActionOutput, AnnotationLevel, RunAnnotation, RunnerProtocol,
};

/// # Failed Task List
///
/// The failed tasks of a shard, each as a task id and the message to show for
/// it, which may be empty.
#[derive(Debug, Clone, Default)]
pub struct FailedTasks(pub Vec<(String, String)>);

impl FailedTasks {
    /// Writes one error annotation per task; a task with an empty message shows
    /// only its id.
    pub(crate) fn annotate_failed_tasks<L: Write, F: Write>(
        &self,
        protocol: &mut RunnerProtocol<L, F>,
    ) -> Result<(), SetupError> {
        self.0.iter().try_for_each(|(task, said)| {
            let text = if said.is_empty() {
                task.clone()
            } else {
                format!("{task}: {said}")
            };
            let title = String::from("Failed task");
            let annotation = RunAnnotation::new(text).with_title(title);
            protocol.write_annotation(AnnotationLevel::Error, &annotation)
        })
    }

    /// Sets the `failed` output to the task ids, separated by spaces.
    pub(crate) fn set_output<L: Write, F: Write>(
        &self,
        protocol: &mut RunnerProtocol<L, F>,
    ) -> Result<(), SetupError> {
        let ids = self.0.iter().map(|(id, _)| id).join(" ");
        protocol.set_output(ActionOutput::Failed, &ids)
    }
}

#[cfg(test)]
mod failed_tests;
