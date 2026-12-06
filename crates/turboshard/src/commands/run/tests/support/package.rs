//! One package of a workspace, how its script ends and what it needs.

use std::fs;
use std::path::Path;

use bolero_generator::TypeGenerator;

use super::CaseError;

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
    const fn script_text(self) -> &'static str {
        match self {
            Self::Pass => "mkdir -p out && echo ok > out/ok.txt",
            Self::Fail => "echo FAIL boom; exit 1",
        }
    }
}

/// What a package's tasks need.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(crate) enum TaskNeed {
    /// No setup.
    Nothing,
    /// A setup that fails.
    Boom,
    /// A setup that works.
    Fine,
}

impl TaskNeed {
    /// The `needs:` tag of a package's turbo.json, when it has one.
    const fn needs_tag(self) -> Option<&'static str> {
        match self {
            Self::Nothing => None,
            Self::Boom => Some("needs:boom"),
            Self::Fine => Some("needs:fine"),
        }
    }
}
/// One package of a workspace.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) struct PackageSpec {
    /// Its `check` script.
    pub(crate) check: CheckOutcome,
    /// What its tasks need.
    pub(crate) need: TaskNeed,
}

impl PackageSpec {
    /// Writes the package's manifest, turbo.json and sources.
    pub(super) fn write_package(
        self,
        root: &Path,
        at: usize,
        name: &str,
    ) -> Result<(), CaseError> {
        let directory = root.join("packages").join(format!("p{at}"));
        fs::create_dir_all(directory.join("src"))?;
        fs::write(directory.join("src/index.txt"), format!("package {at}\n"))?;
        fs::write(directory.join("NOTES.md"), "notes\n")?;
        let script = self.check.script_text();
        let manifest = serde_json::json!({
            "name": name,
            "version": "1.0.0",
            "scripts": { "check": script },
        });
        fs::write(directory.join("package.json"), manifest.to_string())?;
        if let Some(tag) = self.need.needs_tag() {
            let turbo =
                format!("{{\"extends\":[\"//\"],\"tags\":[\"{tag}\"]}}\n");
            fs::write(directory.join("turbo.json"), turbo)?;
        }
        Ok(())
    }
}
/// Where an edit lands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(crate) enum EditPlace {
    /// A file under `src`, which every task hashes.
    Input,
    /// A file no task lists as an input.
    Outside,
}

/// An edit to one package's files.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) struct FileEdit {
    /// Which package, modulo the package count.
    package: u8,
    /// Where in it.
    pub(crate) place: EditPlace,
}

impl FileEdit {
    /// The package the edit lands in, among `count`.
    pub(crate) fn pick_package(self, count: usize) -> usize {
        usize::from(self.package).checked_rem(count).unwrap_or(0)
    }
}
