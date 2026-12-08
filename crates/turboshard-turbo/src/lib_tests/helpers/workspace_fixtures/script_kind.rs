//! How a fixture package's script ends.

use bolero_generator::TypeGenerator;

/// How a package's script ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(crate) enum ScriptKind {
    /// The script succeeds.
    Pass,
    /// The script prints a failure line and exits with code 1.
    Fail,
    /// The package defines no such script.
    Missing,
}

impl ScriptKind {
    /// Returns the `package.json` script text, when the package has the script.
    pub(crate) fn script_text(self, name: &str) -> Option<String> {
        match self {
            Self::Pass => Some(format!(
                "mkdir -p out && echo {name} $$ $(date +%s%N) > out/{name}.txt"
            )),
            Self::Fail => Some("echo FAIL boom; exit 1".to_owned()),
            Self::Missing => None,
        }
    }
}
