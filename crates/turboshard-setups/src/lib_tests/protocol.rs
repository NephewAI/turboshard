//! This module checks that what a step writes to its file commands reads back
//! unchanged.

use bolero::check;

use super::helpers::scratch_repository::{
    FileCommands, PassthroughCase, block_on_future,
};

#[tokio::test(flavor = "multi_thread")]
async fn values_written_to_file_commands_read_back_unchanged() {
    check!()
        .with_type::<[String; 3]>()
        .with_iterations(16)
        .for_each(|values| {
            block_on_future(FileCommands::new(values).run_case())
        });
}

#[tokio::test(flavor = "multi_thread")]
async fn a_node_action_and_a_run_step_see_the_whole_environment_unchanged() {
    check!()
        .with_type::<(String, String, Vec<(String, String)>)>()
        .with_iterations(16)
        .for_each(|(token, repository, more)| {
            let given = PassthroughCase::new((token, repository), more);
            block_on_future(given.run_case())
        });
}
