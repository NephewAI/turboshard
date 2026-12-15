//! The [`RoutedOutputs`] type: the matrices the plan job outputs, and the check
//! that all of the job's outputs stay under GitHub's limit.

use std::iter::Sum;

use super::OutputsError;
use crate::shards::matrix::GroupMatrices;

/// # Output Bytes
///
/// A size in bytes of what a job outputs, counted as GitHub counts it: the
/// output names and their values.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct OutputBytes(pub usize);

impl OutputBytes {
    /// The most that all of the plan job's outputs may take. GitHub allows
    /// 1 MiB for all of a job's outputs, and this leaves a margin.
    pub const BUDGET: Self = Self(960 * 1024);

    /// # Size Of One Output
    ///
    /// Returns the size of an output with this name and value.
    #[must_use]
    pub const fn from_output(name: &str, value: &str) -> Self {
        Self(name.len().saturating_add(value.len()))
    }
}

impl Sum for OutputBytes {
    fn sum<Sizes: Iterator<Item = Self>>(sizes: Sizes) -> Self {
        Self(sizes.fold(0, |total, size| total.saturating_add(size.0)))
    }
}

/// The name of the `matrices` output in `action.yml`.
const MATRICES_NAME: &str = "matrices";

/// The name of the `left` output in `action.yml`.
const LEFT_NAME: &str = "left";

/// # Routed Outputs
///
/// The `matrices` output, and the `left` output when the plan writes one. Each
/// shard in them has the fields that GitHub needs to start its job, so their
/// size grows with the number of shards and never with the number of tasks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoutedOutputs {
    /// One matrix per job group.
    pub matrices: GroupMatrices,
    /// The matrices to run if the other run fails, or `None` when the plan
    /// writes no `left` output.
    pub left: Option<GroupMatrices>,
}

impl RoutedOutputs {
    /// Returns the outputs when they and `others` fit the budget, and the
    /// error that names both sizes when they do not.
    pub(super) fn check_size(
        self,
        others: OutputBytes,
        budget: OutputBytes,
    ) -> Result<Self, OutputsError> {
        let sizes = [others, self.measure()?];
        let size = sizes.into_iter().sum::<OutputBytes>();
        let limit = budget;
        (size <= budget)
            .then_some(self)
            .ok_or(OutputsError::TooLarge { size, limit })
    }

    /// Returns the size of the two outputs, names included.
    fn measure(&self) -> Result<OutputBytes, OutputsError> {
        let left = self.left.iter().map(|left| (LEFT_NAME, left));
        let outputs = [(MATRICES_NAME, &self.matrices)].into_iter().chain(left);
        outputs
            .map(|(name, matrices)| {
                serde_json::to_string(matrices)
                    .map(|json| OutputBytes::from_output(name, &json))
                    .map_err(|error| OutputsError::Json(error.to_string()))
            })
            .sum()
    }
}
