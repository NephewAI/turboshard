//! Properties of the run's log.

mod header;
mod setups;

use bolero::check;
use turboshard_plan::TaskKey;

use super::*;
use crate::turbo::cache::{ErrorLine, ExitStatus};

#[test]
fn a_log_names_each_failed_task_once_and_never_starts_a_command() {
    let cases = (
        bolero::produce::<Vec<(TaskKey, Option<ExitStatus>)>>(),
        bolero::produce::<usize>(),
    );
    check!()
        .with_generator(cases)
        .for_each(|(tasks, failures)| {
            let failed: Vec<FailedTask> = tasks
                .iter()
                .map(|(task, exit)| FailedTask {
                    task: task.clone(),
                    hash: None,
                    exit: *exit,
                    error: ErrorLine::from("e"),
                })
                .collect();
            let mut out = Vec::new();
            {
                let mut log = RunLog::new(&mut out);
                log.failed(&failed);
                log.finished(Failures(*failures), None);
                SetupLines(&mut log).ready(&[]);
                SetupLines(&mut log).posts(&[]);
            }
            let text = String::from_utf8_lossy(&out);
            assert_eq!(text.lines().count(), tasks.len().saturating_add(1));
            assert!(text.lines().all(|line| !line.starts_with("::")));
        });
}
