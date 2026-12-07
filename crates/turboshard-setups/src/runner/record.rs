//! A step's result, as `steps.<id>` shows it.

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
    /// It passed.
    Success,
    /// It failed.
    Failure,
    /// Its `if` was false.
    Skipped,
}

/// A step's result, as `steps.<id>` shows it.
#[derive(Debug, Clone, serde::Serialize, ::bolero_generator::TypeGenerator)]
pub(crate) struct StepRecord {
    /// What it wrote to `GITHUB_OUTPUT`, or the composite's outputs.
    pub(crate) outputs: BTreeMap<EntryName, String>,
    /// How it ended before `continue-on-error`.
    pub(crate) outcome: StepOutcome,
    /// How it ended after.
    pub(crate) conclusion: StepOutcome,
}

/// Step results by id.
pub(crate) type StepMap = BTreeMap<StepId, StepRecord>;
