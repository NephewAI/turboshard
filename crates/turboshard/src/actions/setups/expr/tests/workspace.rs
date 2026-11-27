//! A scratch workspace for the `hashFiles` property.

use std::collections::BTreeSet;
use std::path::PathBuf;

use super::fixture::DocsFile;

/// A numbered file's contents.
type Numbered = (u8, Vec<u8>);

/// A temporary workspace holding files.
pub(in crate::actions::setups::expr) struct Workspace {
    /// The directory, removed on drop.
    dir: tempfile::TempDir,
}

impl Workspace {
    /// A workspace with `f<n>.txt` for each distinct `n`, holding the bytes.
    pub(in crate::actions::setups::expr) fn with(
        files: &[Numbered],
    ) -> std::io::Result<Self> {
        let dir = tempfile::tempdir()?;
        let mut seen = BTreeSet::new();
        for (n, bytes) in files {
            if seen.insert(*n) {
                std::fs::write(dir.path().join(format!("f{n}.txt")), bytes)
                    .ok();
            }
        }
        Ok(Self { dir })
    }

    /// `hashFiles` over the patterns.
    pub(in crate::actions::setups::expr) fn hash(
        &self,
        patterns: &[&str],
    ) -> String {
        let args: Vec<String> =
            patterns.iter().map(|p| format!("'{p}'")).collect();
        let context = DocsFile::empty().context(PathBuf::from(self.dir.path()));
        let text = context.evaluate(&format!("hashFiles({})", args.join(", ")));
        text.map(|v| v.render()).unwrap_or_default()
    }
}
