//! The reason a plan hook stops the plan, and the outputs that it then sets.

use std::io::Write;

use turboshard_setups::protocol::{ActionOutput, RunnerProtocol, StopOutput};

/// Why a hook stops the plan from planning anything.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::commands::plan) enum PlanStop {
    /// The plan holds nothing, for this reason.
    Skip(String),
    /// The run is deferred and the plan holds nothing, for this reason.
    Defer(String),
}

impl PlanStop {
    /// Sets the outputs of a plan that holds nothing, with the reason in
    /// `skipped` or `deferred`, and adds the reason to the step summary.
    pub(in crate::commands::plan) fn write_outputs<L: Write, F: Write>(
        &self,
        protocol: &mut RunnerProtocol<L, F>,
    ) -> eyre::Result<()> {
        let (output, said, reason) = match self {
            Self::Skip(reason) => (StopOutput::Skipped, "skipped", reason),
            Self::Defer(reason) => (StopOutput::Deferred, "deferred", reason),
        };
        let empty = serde_json::Map::new();
        protocol.set_json(ActionOutput::Matrices, &empty)?;
        protocol.set_json(ActionOutput::Counts, &empty)?;
        protocol.set_output(ActionOutput::Empty, "true")?;
        protocol.set_output(ActionOutput::Tasks, "0")?;
        protocol.set_output(ActionOutput::Seconds, "0")?;
        protocol.set_named_output(output.output_name(), reason)?;
        tracing::info!("the plan is {said} by a plan hook: {reason}");
        let note = format!("Plan {said} by a plan hook: {reason}");
        Ok(protocol.append_summary(&note)?)
    }
}
