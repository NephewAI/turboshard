//! The outputs `action.yml` declares.

mod label;

use bolero_generator::TypeGenerator;

pub use self::label::{OutputDescription, OutputName};

/// One of the outputs `action.yml` declares.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TypeGenerator)]
pub enum ActionOutput {
    /// One matrix per job group, as a JSON object.
    Matrices,
    /// Shards per job group, as a JSON object.
    Counts,
    /// `true` when nothing needs to run.
    Empty,
    /// The planned task count.
    Tasks,
    /// The planned seconds.
    Seconds,
    /// With `defer-to`, the matrices to run if the other run fails.
    Left,
    /// The ids of the tasks that failed, space-separated.
    Failed,
    /// The path of the turboshard binary.
    Bin,
}

impl ActionOutput {
    /// Every output, in `action.yml` order.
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

    /// The name `action.yml` declares and `steps.<id>.outputs` reads.
    #[must_use]
    pub const fn output_name(self) -> OutputName {
        OutputName::new(match self {
            Self::Matrices => "matrices",
            Self::Counts => "counts",
            Self::Empty => "empty",
            Self::Tasks => "tasks",
            Self::Seconds => "seconds",
            Self::Left => "left",
            Self::Failed => "failed",
            Self::Bin => "bin",
        })
    }

    /// The description `action.yml` gives, led by the commands that set it.
    #[must_use]
    pub const fn output_description(self) -> OutputDescription {
        OutputDescription::new(match self {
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
        })
    }
}

#[cfg(test)]
mod tests;
