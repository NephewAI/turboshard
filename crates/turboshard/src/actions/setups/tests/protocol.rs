//! What a step writes to its file commands reads back unchanged.

use crate::tests::support::{Budget, Cases};
use bolero::check;

use super::support::{Block, FileCommands};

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
