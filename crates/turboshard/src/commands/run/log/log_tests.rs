//! Properties of the shard run log.

mod header;
mod setups;
mod stopping;

use bolero::check;
use turboshard_plan::TaskKey;

use super::*;
use crate::lib_tests::helpers::StoppedBlocks;
use turboshard_turbo::TaskExecution;
use turboshard_turbo::TaskExitCode;
use turboshard_turbo::TaskHashing;

#[test]
fn a_log_names_each_failed_task_once() {
    let cases = (
        bolero::produce::<Vec<(TaskKey, Option<TaskExitCode>)>>(),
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
                    execution: Some(TaskExecution {
                        exit_code: *exit,
                        error: Some(String::from("e")),
                    }),
                    hashing: TaskHashing::default(),
                })
                .collect();
            let mut out = Vec::new();
            let mut log = RunLog::new(&mut out, Instant::now());
            log.write_failed_lines(&failed);
            log.write_finished_line(*failures, None);
            log.add_ready_lines(&[]);
            log.add_post_lines(&[]);
            let text = String::from_utf8_lossy(&out);
            let stopped = StoppedBlocks::split_stop_blocks(&text);
            assert!(stopped.open.is_none());
            assert_eq!(stopped.lines.len(), tasks.len().saturating_add(1));
        });
}

#[test]
fn a_task_failed_line_names_the_task_and_the_cancelled_run() {
    check!()
        .with_type::<(TaskKey, Option<u64>)>()
        .for_each(|(task, run)| {
            let cancelling = run.map(|run| format!(" · cancelling run {run}"));
            let mut out = Vec::new();
            RunLog::new(&mut out, Instant::now())
                .write_task_failed_line(task, cancelling.as_deref());
            let text = String::from_utf8_lossy(&out);
            let inside = StoppedBlocks::split_stop_blocks(&text).lines;
            let [line] = inside.as_slice() else {
                panic!("one stopped line, got {inside:?}");
            };
            let named = format!("turboshard run · {task} failed at ");
            assert!(line.starts_with(&named), "{line}");
            assert_eq!(line.contains("cancelling run"), run.is_some());
        });
}
