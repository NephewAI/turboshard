//! The step outputs a run passes on to the job, named `<step-id>-<name>`.

use crate::capability_scope::StepMap;

/// One output of a setup's step, named for the job.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepOutput {
    /// `<step-id>-<name>`, as the job reads it.
    pub name: String,
    /// The value the step wrote.
    pub value: String,
}

impl StepOutput {
    /// Every step's outputs, in step-id then output-name order.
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

#[cfg(test)]
mod tests;
