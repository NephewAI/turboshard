//! What a step writes to its file commands reads back unchanged.

use crate::tests::support::{CaseBudget, CaseCount};
use bolero::check;

use super::support::{BlockingRuntime, FileCommands, PassthroughCase};

/// How many cases the property below runs.
static ROUND_TRIPS: CaseBudget = CaseBudget::from_cases(CaseCount::PLENTY);

#[tokio::test(flavor = "multi_thread")]
async fn values_written_to_file_commands_read_back_unchanged() {
    check!().with_type::<[String; 3]>().for_each(|values| {
        if !ROUND_TRIPS.try_spend_case() {
            return Ok(());
        }
        BlockingRuntime::block_on_future(FileCommands::new(values).run_case())
    });
}

#[tokio::test(flavor = "multi_thread")]
async fn a_node_action_and_a_run_step_see_the_whole_environment_unchanged() {
    check!()
        .with_type::<(String, String, Vec<(String, String)>)>()
        .for_each(|(token, repository, more)| {
            if !ROUND_TRIPS.try_spend_case() {
                return Ok(());
            }
            let given = PassthroughCase::new((token, repository), more);
            BlockingRuntime::block_on_future(given.run_case())
        });
}
