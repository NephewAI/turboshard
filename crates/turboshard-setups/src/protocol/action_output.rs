//! This module holds the outputs that `action.yml` declares.

use bolero_generator::TypeGenerator;

/// # Action Output
///
/// One of the outputs that `action.yml` declares for the action, other than
/// the [`StopOutput`]s.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TypeGenerator)]
pub enum ActionOutput {
    /// One matrix per job group, as a JSON object.
    Matrices,
    /// The number of shards per job group, as a JSON object.
    Counts,
    /// The value `true` when nothing needs to run.
    Empty,
    /// The number of planned tasks.
    Tasks,
    /// The planned duration in seconds.
    Seconds,
    /// With `defer-to`, the matrices to run if the other run fails. Each entry
    /// lists every task its shard runs, dependencies included.
    Left,
    /// The ids of the tasks that failed, separated by spaces.
    Failed,
    /// The path of the turboshard binary.
    Bin,
    /// The shard's sparse-checkout patterns, one per line, or empty for a
    /// full checkout.
    Sparse,
}

/// # Stop Output
///
/// An output that `action.yml` declares and that holds why a plan hook stopped
/// the plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TypeGenerator)]
pub enum StopOutput {
    /// With a plan hook's `skip`, the reason that the plan holds nothing.
    Skipped,
    /// With a plan hook's `defer`, the reason that the run is deferred.
    Deferred,
}

impl ActionOutput {
    /// # Every Action Output
    ///
    /// Lists every output of this enum.
    pub const ALL: [Self; 9] = [
        Self::Matrices,
        Self::Counts,
        Self::Empty,
        Self::Tasks,
        Self::Seconds,
        Self::Left,
        Self::Failed,
        Self::Bin,
        Self::Sparse,
    ];

    /// # Action Output Name
    ///
    /// Returns the name that `action.yml` declares and that
    /// `steps.<id>.outputs` reads.
    #[must_use]
    pub const fn output_name(self) -> &'static str {
        match self {
            Self::Matrices => "matrices",
            Self::Counts => "counts",
            Self::Empty => "empty",
            Self::Tasks => "tasks",
            Self::Seconds => "seconds",
            Self::Left => "left",
            Self::Failed => "failed",
            Self::Bin => "bin",
            Self::Sparse => "sparse",
        }
    }
}

impl StopOutput {
    /// # Every Stop Output
    ///
    /// Lists every output of this enum.
    pub const ALL: [Self; 2] = [Self::Skipped, Self::Deferred];

    /// # Stop Output Name
    ///
    /// Returns the name that `action.yml` declares and that
    /// `steps.<id>.outputs` reads.
    #[must_use]
    pub const fn output_name(self) -> &'static str {
        match self {
            Self::Skipped => "skipped",
            Self::Deferred => "deferred",
        }
    }
}
