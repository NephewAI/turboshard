//! This module holds the step outputs that a run passes on to the job, named
//! `<step-id>-<name>`.

use crate::runner::record::StepMap;

/// # Setup Step Output
///
/// One output of a setup's step, named so that the job can read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepOutput {
    /// The name as the job reads it, written `<step-id>-<name>`.
    pub name: String,
    /// The value that the step wrote.
    pub value: String,
}

impl StepOutput {
    /// Returns the outputs of every step, ordered by step id and then by output
    /// name.
    pub(crate) fn from_steps(steps: &StepMap) -> Vec<Self> {
        steps
            .iter()
            .flat_map(|(id, record)| {
                record.outputs.iter().map(move |(name, value)| Self {
                    name: format!("{id}-{name}"),
                    value: value.clone(),
                })
            })
            .collect()
    }
}
