//! What a step writes to its file commands reads back unchanged.

use crate::tests::support::{Budget, Cases};
use bolero::check;

use super::support::{Block, FileCommands, Passthrough};

/// How many cases the property below runs.
static ROUND_TRIPS: Budget = Budget::of(Cases::PLENTY);

#[tokio::test(flavor = "multi_thread")]
async fn values_written_to_file_commands_read_back_unchanged() {
    check!().with_type::<[String; 3]>().for_each(|values| {
        if !ROUND_TRIPS.spend() {
            return Ok(());
        }
        Block::on(FileCommands::new(values).run())
    });
}

#[tokio::test(flavor = "multi_thread")]
async fn a_node_action_and_a_run_step_see_the_whole_environment_unchanged() {
    check!()
        .with_type::<(String, String, Vec<(String, String)>)>()
        .for_each(|(token, repository, more)| {
            if !ROUND_TRIPS.spend() {
                return Ok(());
            }
            let given = Passthrough::new((token, repository), more);
            Block::on(given.run())
        });
}
