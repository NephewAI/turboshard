use bolero_generator::TypeGenerator;

/// How a package's script ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(crate) enum ScriptKind {
    /// Succeeds.
    Pass,
    /// Prints a failure line and exits 1.
    Fail,
    /// The package defines no such script.
    Missing,
}

impl ScriptKind {
    /// The package.json script text, when the package has one.
    pub(super) fn script_text(self, name: &str) -> Option<String> {
        match self {
            Self::Pass => Some(format!(
                "mkdir -p out && echo {name} $$ $(date +%s%N) > out/{name}.txt"
            )),
            Self::Fail => Some("echo FAIL boom; exit 1".to_owned()),
            Self::Missing => None,
        }
    }
}
