//! Which task of the two-package workspace sleeps until it is stopped.

use bolero_generator::TypeGenerator;

/// Which task of the two-package workspace sleeps until it is stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum Slow {
    /// `p0#build`.
    FirstBuild,
    /// `p0#test`.
    FirstTest,
    /// `p1#build`.
    SecondBuild,
    /// `p1#test`.
    SecondTest,
}

impl Slow {
    /// The package number and script name.
    pub const fn at(self) -> (u8, &'static str) {
        match self {
            Self::FirstBuild => (0, "build"),
            Self::FirstTest => (0, "test"),
            Self::SecondBuild => (1, "build"),
            Self::SecondTest => (1, "test"),
        }
    }
}
