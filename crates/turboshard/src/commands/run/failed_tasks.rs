//! The failed tasks as the runner shows them: annotations and the output.

use turboshard_setups::SetupError;
use std::io::Write;

use itertools::Itertools as _;
use turboshard_setups::protocol::{
    ActionOutput, AnnotationLevel, RunAnnotation, RunnerProtocol,
};

/// The failed tasks, each with its id and what to say about it.
#[derive(Debug, Clone, Default)]
pub struct FailedTasks(pub Vec<(String, String)>);

impl FailedTasks {
    /// An error annotation per task; a task with nothing to say shows its id.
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

    /// Sets `failed` to the ids, separated by spaces.
    pub(crate) fn set_output<L: Write, F: Write>(
        &self,
        protocol: &mut RunnerProtocol<L, F>,
    ) -> Result<(), SetupError> {
        let ids = self.0.iter().map(|(id, _)| id).join(" ");
        protocol.set_output(ActionOutput::Failed, &ids)
    }
}
