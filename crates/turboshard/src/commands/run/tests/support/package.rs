//! Test code for one package of a workspace: how its script ends and what its
//! tasks need.

use std::fs;
use std::path::Path;

use bolero_generator::TypeGenerator;

use super::CaseError;

/// How the `check` script of a package ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(crate) enum CheckOutcome {
    /// The script succeeds.
    Pass,
    /// The script prints a failure line and exits with code 1.
    Fail,
}

impl CheckOutcome {
    /// Gives the script text for `package.json`.
    const fn script_text(self) -> &'static str {
        match self {
            Self::Pass => "mkdir -p out && echo ok > out/ok.txt",
            Self::Fail => "echo FAIL boom; exit 1",
        }
    }
}

/// What the tasks of a package need.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(crate) enum TaskNeed {
    /// The tasks need no setup.
    Nothing,
    /// The tasks need a setup that fails.
    Boom,
    /// The tasks need a setup that works.
    Fine,
}

impl TaskNeed {
    /// Gives the `needs:` tag for the package's `turbo.json`, when it has one.
    const fn needs_tag(self) -> Option<&'static str> {
        match self {
            Self::Nothing => None,
            Self::Boom => Some("needs:boom"),
            Self::Fine => Some("needs:fine"),
        }
    }
}
/// One package of a generated workspace.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) struct PackageSpec {
    /// How the `check` script of the package ends.
    pub(crate) check: CheckOutcome,
    /// What the tasks of the package need.
    pub(crate) need: TaskNeed,
}

impl PackageSpec {
    /// Writes the package's manifest, `turbo.json` and sources.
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
/// Where an edit lands in a package.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(crate) enum EditPlace {
    /// A file under `src`, which every task hashes.
    Input,
    /// A file that no task lists as an input.
    Outside,
}

/// An edit to the files of one package.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) struct FileEdit {
    /// The index of the package, taken modulo the package count.
    package: u8,
    /// Where in the package the edit lands.
    pub(crate) place: EditPlace,
}

impl FileEdit {
    /// Gives the index of the package that the edit lands in, among `count`
    /// packages.
    pub(crate) fn pick_package(self, count: usize) -> usize {
        usize::from(self.package).checked_rem(count).unwrap_or(0)
    }
}
