//! What a step writes to its file commands reads back unchanged.

use bolero::check;

use super::support::{Block, FileCommands};

#[tokio::test(flavor = "multi_thread")]
async fn values_written_to_file_commands_read_back_unchanged() {
    check!()
        .with_type::<[String; 3]>()
        .for_each(|values| Block::on(FileCommands::new(values).run()));
}
