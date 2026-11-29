//! Properties of the run's log.

mod header;
mod setups;

use bolero::check;
use turboshard_plan::TaskKey;

use super::*;
use crate::tests::support::Stopped;
use crate::turbo::cache::{ErrorLine, ExitStatus};
use crate::turbo::summary::Execution;

#[test]
fn a_log_names_each_failed_task_once_and_writes_every_line_stopped() {
    let cases = (
        bolero::produce::<Vec<(TaskKey, Option<ExitStatus>)>>(),
        bolero::produce::<usize>(),
    );
    check!()
        .with_generator(cases)
        .for_each(|(tasks, failures)| {
            let failed: Vec<SummaryTask> = tasks
                .iter()
                .map(|(task, exit)| SummaryTask {
                    task_id: task.clone(),
                    hash: None,
                    execution: Some(Execution {
                        exit_code: *exit,
                        error: Some(ErrorLine::from("e")),
                    }),
                })
                .collect();
            let mut out = Vec::new();
            let mut log = RunLog::new(&mut out);
            log.failed(&failed);
            log.finished(Failures(*failures), None);
            SetupLines(&mut log).ready(&[]);
            SetupLines(&mut log).posts(&[]);
            let text = String::from_utf8_lossy(&out);
            let stopped = Stopped::of(&text);
            assert!(stopped.outside.is_empty() && stopped.open.is_none());
            assert_eq!(stopped.inside.len(), tasks.len().saturating_add(1));
        });
}
