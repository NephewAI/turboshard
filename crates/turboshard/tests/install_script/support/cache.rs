//! A case's tool cache.

use std::path::PathBuf;

use super::case::Case;

/// A case's tool cache, where builds are installed.
pub struct Cache<'a>(pub &'a Case);

impl Cache<'_> {
    /// The tool cache directory of a build.
    pub fn installed(&self, key: &str) -> PathBuf {
        self.0
            .path(&format!("tool-cache/turboshard/{key}/turboshard"))
    }

    /// How many files in a build's cache directory aren't the binary itself.
    pub fn strays(&self, key: &str) -> usize {
        let directory = self.0.path(&format!("tool-cache/turboshard/{key}"));
        let entries = std::fs::read_dir(directory);
        entries.map_or(0, |entries| {
            let names = entries.flatten().map(|entry| entry.file_name());
            names.filter(|name| name != "turboshard").count()
        })
    }

    /// Puts an executable that records `planted` at a build's cache path.
    pub fn plant(&self, key: &str) -> std::io::Result<()> {
        let path = self.installed(key);
        std::fs::create_dir_all(path.parent().unwrap_or(&path))?;
        let script = "#!/bin/sh\nprintf planted > \"$FAKE_OUT\"\n";
        std::fs::write(&path, script)?;
        let mode = std::os::unix::fs::PermissionsExt::from_mode(0o755);
        std::fs::set_permissions(&path, mode)
    }
}
