//! Cases of when the shard run log stops workflow commands.

use std::collections::BTreeMap;
use std::time::Instant;

use rstest::rstest;
use turboshard_plan::TaskKey;
use turboshard_turbo::{SummaryTask, TaskExecution, TaskHashing};

use super::super::RunLog;
use crate::commands::commands_tests::helpers::build_matrix_entry;
use crate::lib_tests::helpers::StoppedBlocks;

/// Runs `write` on a log and returns what reached the stream.
fn write_log_block(write: impl FnOnce(&mut RunLog<&mut Vec<u8>>)) -> String {
    let mut out = Vec::new();
    write(&mut RunLog::new(&mut out, Instant::now()));
    String::from_utf8_lossy(&out).into_owned()
}

/// Builds a failed task whose id is `id`.
fn fail_task(id: &str) -> SummaryTask {
    SummaryTask {
        task_id: id.parse::<TaskKey>().unwrap(),
        hash: None,
        execution: Some(TaskExecution {
            exit_code: None,
            error: None,
        }),
        hashing: TaskHashing::default(),
    }
}

#[rstest]
#[case::plain_header(
    |log: &mut RunLog<&mut Vec<u8>>| {
        log.write_header(&build_matrix_entry(Vec::new(), BTreeMap::default()));
    },
    false
)]
#[case::plain_failure_line(
    |log: &mut RunLog<&mut Vec<u8>>| {
        log.write_failed_lines(&[fail_task("web#build")]);
    },
    false
)]
#[case::plain_closing_line(
    |log: &mut RunLog<&mut Vec<u8>>| {
        log.write_finished_line(1, Some(" · cancelling"));
    },
    false
)]
#[case::forged_cancel_note(
    |log: &mut RunLog<&mut Vec<u8>>| {
        let task = "web#build".parse::<TaskKey>().unwrap();
        log.write_task_failed_line(&task, Some("\n::error::forged"));
    },
    true
)]
#[case::forged_task_id(
    |log: &mut RunLog<&mut Vec<u8>>| {
        log.write_failed_lines(&[fail_task("web#a\n::error::forged")]);
    },
    true
)]
fn only_a_log_block_with_a_command_line_is_stopped(
    #[case] write: impl FnOnce(&mut RunLog<&mut Vec<u8>>),
    #[case] stopped: bool,
) {
    let text = write_log_block(write);
    assert_eq!(text.contains("::stop-commands::"), stopped);
    let split = StoppedBlocks::split_stop_blocks(&text);
    assert!(split.open.is_none());
    assert_eq!(split.inside.is_empty(), !stopped);
    assert!(split.outside.iter().all(|line| !line.starts_with("::")));
}
