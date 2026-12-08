//! This module runs the repository's contract fixture actions through setups.

use bolero::check;

use super::helpers::scratch_repository::{ContractCase, block_on_future};

#[tokio::test(flavor = "multi_thread")]
async fn contract_actions_leave_what_the_runner_documents() {
    check!()
        .with_generator(0_u8..6)
        .exhaustive()
        .for_each(|n| block_on_future(ContractCase::new(*n).run_case()));
}
