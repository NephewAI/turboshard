//! Test code that plans into outputs that refuse every write.

use std::io::{self, Write};

use super::{Attempt, PlanCase, PlanFailure, PlanSetup, capture_annotations};
use crate::commands::PlanInputs;
use crate::commands::commands_tests::command_cases::mock::run_case_on_runtime;
use turboshard_setups::protocol::RunnerProtocol;

/// A writer that refuses every write.
struct UnwritableWriter;

impl Write for UnwritableWriter {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::Error::other("refused"))
    }

    fn flush(&mut self) -> io::Result<()> {
        Err(io::Error::other("refused"))
    }
}

impl PlanCase {
    /// Plans with the runner's files refusing every write.
    pub(crate) fn plan_unwritable(&self, setup: &PlanSetup) -> Attempt<()> {
        let environment = self.build_environment(setup)?;
        let inputs: PlanInputs = environment.inputs.parse_into()?;
        let mut protocol = RunnerProtocol::new(
            UnwritableWriter,
            UnwritableWriter,
            UnwritableWriter,
            UnwritableWriter,
        );
        let mut log = UnwritableWriter;
        let (planned, annotations) = capture_annotations(|| {
            let planned =
                inputs.run_plan(&environment, &mut protocol, &mut log);
            run_case_on_runtime(planned)
        });
        Ok(planned?.map_err(|report| PlanFailure::new(report, annotations)))
    }
}
