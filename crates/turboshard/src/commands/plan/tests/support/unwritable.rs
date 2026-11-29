//! Plans into outputs that refuse every write.

use std::io::{self, Write};

use super::{Attempt, Case, Setup};
use crate::commands::tests::support::mock::Block;
use crate::commands::{PlanCommand, PlanInputs};
use turboshard_setups::protocol::RunnerProtocol;

/// A writer that refuses everything.
struct Unwritable;

impl Write for Unwritable {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::Error::other("refused"))
    }

    fn flush(&mut self) -> io::Result<()> {
        Err(io::Error::other("refused"))
    }
}

impl Case {
    /// Plans with the runner's files refusing every write.
    pub(in crate::commands::plan::tests) fn plan_unwritable(
        &self,
        setup: &Setup,
    ) -> Attempt<()> {
        let environment = self.environment(setup)?;
        let inputs: PlanInputs = environment.inputs.parse_into()?;
        let mut protocol =
            RunnerProtocol::new(Unwritable, Unwritable, Unwritable, Unwritable);
        let mut log = Unwritable;
        let planned = PlanCommand::run_plan(
            &inputs,
            &environment,
            &mut protocol,
            &mut log,
        );
        Ok(Block::on(planned)?)
    }
}
