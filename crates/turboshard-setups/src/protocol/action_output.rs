//! This module holds the outputs that `action.yml` declares.

use bolero_generator::TypeGenerator;

/// # Action Output
///
/// One of the outputs that `action.yml` declares for the action.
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
    /// With `defer-to`, the matrices to run if the other run fails.
    Left,
    /// The ids of the tasks that failed, separated by spaces.
    Failed,
    /// The path of the turboshard binary.
    Bin,
}

impl ActionOutput {
    /// Lists every output in the order of `action.yml`.
    pub const ALL: [Self; 8] = [
        Self::Matrices,
        Self::Counts,
        Self::Empty,
        Self::Tasks,
        Self::Seconds,
        Self::Left,
        Self::Failed,
        Self::Bin,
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
        }
    }

    /// # Action Output Description
    ///
    /// Returns the description that `action.yml` gives, led by the commands
    /// that set the output.
    #[must_use]
    pub const fn output_description(self) -> &'static str {
        match self {
            Self::Matrices => {
                "plan: one matrix per job group, as a JSON object"
            }
            Self::Counts => "plan: shards per job group, as a JSON object",
            Self::Empty => "plan: true when nothing needs to run",
            Self::Tasks => "plan: planned task count",
            Self::Seconds => "plan: planned seconds",
            Self::Left => {
                "plan: with defer-to, the matrices to run if the other \
                 run fails"
            }
            Self::Failed => {
                "run and gate: ids of the tasks that failed, space-separated"
            }
            Self::Bin => "install: path of the turboshard binary",
        }
    }
}

#[cfg(test)]
mod action_output_tests;
