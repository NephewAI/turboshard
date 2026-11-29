//! How a package's `check` script ends.

use bolero_generator::TypeGenerator;

/// How a package's `check` script ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(crate) enum CheckOutcome {
    /// Succeeds.
    Pass,
    /// Prints a failure line and exits 1.
    Fail,
}

impl CheckOutcome {
    /// The package.json script text.
    pub(super) const fn script_text(self) -> &'static str {
        match self {
            Self::Pass => "mkdir -p out && echo ok > out/ok.txt",
            Self::Fail => "echo FAIL boom; exit 1",
        }
    }
}
