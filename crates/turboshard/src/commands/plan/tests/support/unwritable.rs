//! Plans into outputs that refuse every write.

use std::io::{self, Write};

use super::{Attempt, Case, Setup};
use crate::commands::tests::support::mock::RuntimeBlock;
use crate::commands::{PlanCommand, PlanInputs};
use turboshard_setups::protocol::RunnerProtocol;

/// A writer that refuses everything.
struct UnwritableWriter;

impl Write for UnwritableWriter {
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
        let environment = self.build_environment(setup)?;
        let inputs: PlanInputs = environment.inputs.parse_into()?;
        let mut protocol = RunnerProtocol::new(
            UnwritableWriter,
            UnwritableWriter,
            UnwritableWriter,
            UnwritableWriter,
        );
        let mut log = UnwritableWriter;
        let planned = PlanCommand::run_plan(
            &inputs,
            &environment,
            &mut protocol,
            &mut log,
        );
        Ok(RuntimeBlock::run_case(planned)?)
    }
}
