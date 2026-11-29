//! Plans into outputs that refuse every write.

use std::io::{self, Write};

use super::{Case, Setup};
use crate::actions::protocol::Protocol;
use crate::commands::{PlanCommand, PlanFailure, PlanInputs};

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
    ) -> Result<(), PlanFailure> {
        let harness = |failure: &dyn ToString| {
            PlanFailure::Runtime(io::Error::other(failure.to_string()))
        };
        let environment = self
            .environment(setup)
            .map_err(|failure| harness(&failure))?;
        let inputs: PlanInputs = environment
            .inputs
            .parse_into()
            .map_err(|failure| harness(&failure))?;
        let mut protocol =
            Protocol::new(Unwritable, Unwritable, Unwritable, Unwritable);
        let mut log = Unwritable;
        PlanCommand::run_with(&inputs, &environment, &mut protocol, &mut log)
    }
}
