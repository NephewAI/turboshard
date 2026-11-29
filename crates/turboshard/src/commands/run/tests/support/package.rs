//! One package of a workspace.

use std::fs;
use std::path::Path;

use bolero_generator::TypeGenerator;

use super::{CaseError, CheckOutcome, TaskNeed};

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
