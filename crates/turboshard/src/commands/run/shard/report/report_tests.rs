//! Properties of what a shard reports to the runner.

pub(crate) mod helpers;

use bolero::check;
use turboshard_plan::{ShardName, TaskKey};
use turboshard_setups::SetupError;
use turboshard_setups::StepOutput;
use turboshard_setups::protocol::EntryName;
use turboshard_turbo::{SummaryTask, TaskExecution, TaskExitCode};

use self::helpers::report_failures::{GeneratedFindings, read_back_outputs};
use super::ShardReport;

#[test]
fn each_failed_task_and_setup_is_one_annotation_one_row_and_one_failed_output()
{
    check!()
        .with_type::<GeneratedFindings>()
        .for_each(GeneratedFindings::publish_report);
}

#[test]
fn each_step_output_follows_the_failed_output_under_its_own_name() {
    check!()
        .with_type::<(ShardName, Vec<(EntryName, String)>)>()
        .for_each(|(shard, pairs)| {
            let outputs: Vec<StepOutput> = pairs
                .iter()
                .map(|(name, value)| StepOutput {
                    name: name.to_string(),
                    value: value.clone(),
                })
                .collect();
            let read = read_back_outputs(shard, &outputs)?;
            let expected =
                std::iter::once((String::from("failed"), String::new()))
                    .chain(outputs.into_iter().map(|o| (o.name, o.value)));
            assert_eq!(read, expected.collect::<Vec<_>>());
            Ok::<(), SetupError>(())
        });
}

#[test]
fn a_failure_is_described_by_its_error_else_its_exit_code_else_failed() {
    check!()
        .with_type::<(TaskKey, Option<(Option<TaskExitCode>, Option<String>)>)>(
        )
        .for_each(|(id, execution)| {
            let task = SummaryTask {
                task_id: id.clone(),
                hash: None,
                execution: execution.as_ref().map(|(exit_code, error)| {
                    TaskExecution {
                        exit_code: *exit_code,
                        error: error.clone(),
                    }
                }),
            };
            let error = execution
                .as_ref()
                .and_then(|(_, error)| error.clone())
                .filter(|error| !error.is_empty());
            let exit = execution.as_ref().and_then(|(code, _)| *code);
            let wanted = error.unwrap_or_else(|| {
                exit.map_or_else(
                    || String::from("failed"),
                    |code| format!("exit {}", code.0),
                )
            });
            assert_eq!(ShardReport::describe_failure(&task), wanted);
        });
}
