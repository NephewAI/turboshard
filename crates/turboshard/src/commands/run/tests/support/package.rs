//! One package of a workspace.

use std::fs;
use std::path::Path;

use bolero_generator::TypeGenerator;

use super::{CaseError, Check, Need};

/// One package of a workspace.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) struct Package {
    /// Its `check` script.
    pub(crate) check: Check,
    /// What its tasks need.
    pub(crate) need: Need,
}

impl Package {
    /// Writes the package's manifest, turbo.json and sources.
    pub(super) fn write(
        self,
        root: &Path,
        at: usize,
        name: &str,
    ) -> Result<(), CaseError> {
        let directory = root.join("packages").join(format!("p{at}"));
        fs::create_dir_all(directory.join("src"))?;
        fs::write(directory.join("src/index.txt"), format!("package {at}\n"))?;
        fs::write(directory.join("NOTES.md"), "notes\n")?;
        let script = self.check.script();
        let manifest = serde_json::json!({
            "name": name,
            "version": "1.0.0",
            "scripts": { "check": script },
        });
        fs::write(directory.join("package.json"), manifest.to_string())?;
        if let Some(tag) = self.need.tag() {
            let turbo =
                format!("{{\"extends\":[\"//\"],\"tags\":[\"{tag}\"]}}\n");
            fs::write(directory.join("turbo.json"), turbo)?;
        }
        Ok(())
    }
}
