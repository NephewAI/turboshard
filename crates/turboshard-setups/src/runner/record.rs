//! This module holds the result of a step as `steps.<id>` shows it.

use std::collections::BTreeMap;

use crate::protocol::EntryName;
use turboshard_config::StepId;

/// How a step ended.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    serde::Serialize,
    ::bolero_generator::TypeGenerator,
)]
#[serde(rename_all = "lowercase")]
pub(crate) enum StepOutcome {
    /// The step passed.
    Success,
    /// The step failed.
    Failure,
    /// The `if` of the step was false, so it did not run.
    Skipped,
    /// The step was cancelled before it finished.
    Cancelled,
}

/// The result of a step, as `steps.<id>` shows it.
#[derive(Debug, Clone, serde::Serialize, ::bolero_generator::TypeGenerator)]
pub(crate) struct StepRecord {
    /// What the step wrote to `GITHUB_OUTPUT`, or the outputs of a composite
    /// action.
    pub(crate) outputs: BTreeMap<EntryName, String>,
    /// How the step ended before `continue-on-error` applied.
    pub(crate) outcome: StepOutcome,
    /// How the step ended after `continue-on-error` applied.
    pub(crate) conclusion: StepOutcome,
}

/// The results of steps, by step id.
pub(crate) type StepMap = BTreeMap<StepId, StepRecord>;
