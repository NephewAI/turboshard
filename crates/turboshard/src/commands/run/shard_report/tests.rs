//! Properties of what a shard tells the runner.

mod support;

use bolero::check;
use turboshard_plan::ShardName;
use turboshard_setups::StepOutput;
use turboshard_setups::protocol::{EntryName, ProtocolError};

use self::support::{GeneratedFindings, read_back_outputs};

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
            Ok::<(), ProtocolError>(())
        });
}
