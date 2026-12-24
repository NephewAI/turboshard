//! The list of the tasks a plan starts, as a group of log lines.

use std::cmp::Reverse;
use std::io::Write;

use itertools::Itertools as _;

use super::PlanReport;
use crate::logging::BufferedEvent;

impl PlanReport<'_> {
    /// Writes every planned task with its planned seconds, the longest first,
    /// in a group that the log shows folded; nothing for an empty plan.
    pub(super) fn log_planned_tasks(&self, log: &mut impl Write) {
        let tasks = &self.plan.tasks;
        let lines = tasks
            .iter()
            .sorted_by_key(|task| (Reverse(task.weight.duration), &task.id))
            .map(|task| {
                format!("{:>5} s  {}", task.weight.duration.as_secs(), task.id)
            });
        let title = format!("::group::{} planned tasks", tasks.len());
        let group = std::iter::once(title)
            .chain(lines)
            .chain(std::iter::once(String::from("::endgroup::")));
        if !tasks.is_empty() {
            BufferedEvent::write_lines_to(log, group).ok();
        }
    }
}
