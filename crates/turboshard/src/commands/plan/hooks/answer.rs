//! The answer that the plan hooks give: what their outputs say about the plan.

use std::collections::BTreeMap;
use std::io::Write;

use turboshard_plan::RunId;
use turboshard_setups::protocol::{
    ActionOutput, EntryName, RunnerProtocol, StopOutput,
};

use super::decisions::Decisions;
use super::error::HookError;
use super::plan_stop::PlanStop;

/// What the hooks decided about the plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::commands::plan) enum HookVerdict {
    /// Plan as usual.
    Proceed,
    /// Plan nothing.
    Stop(PlanStop),
}

/// # Plan Hook Answer
///
/// What the outputs of every plan hook say: the verdict on the plan, the run
/// to defer to, and the outputs that pass through to the plan job.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::commands::plan) struct HookAnswer {
    /// Whether to plan, skip or defer.
    pub(in crate::commands::plan) verdict: HookVerdict,
    /// The run to defer to, from the hooks and the `defer-to` input.
    pub(in crate::commands::plan) defer_to: Option<RunId>,
    /// The outputs that no decision key uses, which become outputs of the plan.
    pub(in crate::commands::plan) passed: BTreeMap<EntryName, String>,
}

impl HookAnswer {
    /// Reads the merged outputs of the hooks. `fail`, `skip`, `defer` and
    /// `defer-to` are decisions, where an empty value counts as unset; `fail`
    /// beats `skip`, which beats `defer`. Every other output passes through,
    /// unless it has the name of an output of the plan. Names compare without
    /// regard to case, as GitHub's do.
    pub(in crate::commands::plan) fn read_outputs(
        mut outputs: BTreeMap<EntryName, String>,
        input: Option<RunId>,
    ) -> Result<Self, HookError> {
        let decisions = Decisions::take_from(&mut outputs);
        decisions.refuse_fail()?;
        let hook = decisions.read_defer_to()?;
        Self::refuse_reserved_names(&outputs)?;
        Ok(Self {
            verdict: decisions.read_verdict(),
            defer_to: Self::merge_hook_and_input(hook, input)?,
            passed: outputs,
        })
    }

    /// Merges the run that a hook named with the run of the input; they must
    /// agree when both are set.
    fn merge_hook_and_input(
        hook: Option<RunId>,
        input: Option<RunId>,
    ) -> Result<Option<RunId>, HookError> {
        match (hook, input) {
            (Some(hook), Some(input)) if hook != input => {
                Err(HookError::Conflict { hook, input })
            }
            (hook, input) => Ok(hook.or(input)),
        }
    }

    /// Refuses an output that has the name of one of the plan's outputs.
    fn refuse_reserved_names(
        outputs: &BTreeMap<EntryName, String>,
    ) -> Result<(), HookError> {
        let named = outputs.keys().find(|name| {
            let name: &str = name.as_ref();
            let planned = ActionOutput::ALL.map(ActionOutput::output_name);
            let stopped = StopOutput::ALL.map(StopOutput::output_name);
            let all = planned.iter().chain(&stopped);
            all.into_iter().any(|own| own.eq_ignore_ascii_case(name))
        });
        named
            .map(|name| HookError::Reserved(name.to_string()))
            .map_or(Ok(()), Err)
    }

    /// Sets the hooks' pass-through outputs as outputs of the plan.
    pub(in crate::commands::plan) fn write_passed<L: Write, F: Write>(
        &self,
        protocol: &mut RunnerProtocol<L, F>,
    ) -> eyre::Result<()> {
        Ok(self.passed.iter().try_for_each(|(name, value)| {
            protocol.set_named_output(name.as_ref(), value)
        })?)
    }
}

#[cfg(test)]
mod answer_tests;
