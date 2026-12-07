//! Which task of the two-package workspace sleeps until it is stopped.

use bolero_generator::TypeGenerator;

/// Which task of the two-package workspace sleeps until something stops it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum SlowTask {
    /// The `p0#build` task.
    FirstBuild,
    /// The `p0#test` task.
    FirstTest,
    /// The `p1#build` task.
    SecondBuild,
    /// The `p1#test` task.
    SecondTest,
}

impl SlowTask {
    /// Returns the package number and the script name of the task.
    pub const fn place_of_slow(self) -> (u8, &'static str) {
        match self {
            Self::FirstBuild => (0, "build"),
            Self::FirstTest => (0, "test"),
            Self::SecondBuild => (1, "build"),
            Self::SecondTest => (1, "test"),
        }
    }
}
