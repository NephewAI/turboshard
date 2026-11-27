//! The repository's contract fixture actions, run through setups.

use bolero::check;

use super::support::{Block, Contract};

#[tokio::test(flavor = "multi_thread")]
async fn contract_actions_leave_what_the_runner_documents() {
    check!()
        .with_generator(0_u8..6)
        .exhaustive()
        .for_each(|n| Block::on(Contract::new(*n).run()));
}
