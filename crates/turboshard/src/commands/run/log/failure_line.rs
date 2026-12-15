//! The log line for a task that failed.

use std::io::Write;

use turboshard_plan::TaskKey;

use super::RunLog;

impl<W: Write> RunLog<W> {
    /// Writes the line for a task that failed, with a note about cancelling the
    /// run when there is one.
    pub(in crate::commands::run) fn write_task_failed_line(
        &mut self,
        task: &TaskKey,
        cancelling: Option<&str>,
    ) {
        let at = self.began.elapsed().as_secs_f64();
        let cancel = cancelling.unwrap_or_default();
        self.write_stopped_lines([format!(
            "turboshard run · {task} failed at {at:.1} s{cancel}"
        )]);
    }
}
