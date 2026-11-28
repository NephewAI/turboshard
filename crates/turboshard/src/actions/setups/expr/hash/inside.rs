//! What a hashed file and the pattern naming it must stay inside of.

use std::path::{Component, Path, PathBuf};

/// A glob that names only what lies below the workspace.
pub(super) struct Pattern<'a>(&'a str);

impl<'a> TryFrom<&'a str> for Pattern<'a> {
    type Error = String;

    fn try_from(text: &'a str) -> Result<Self, String> {
        let climbs = Path::new(text).components().any(|part| {
            matches!(part, Component::ParentDir | Component::RootDir)
        });
        if climbs {
            return Err(format!(
                "hashFiles pattern `{text}` leaves the workspace"
            ));
        }
        Ok(Self(text.strip_prefix("./").unwrap_or(text)))
    }
}

impl Pattern<'_> {
    /// The glob, relative to the workspace.
    pub(super) fn glob(&self) -> &str {
        self.0
    }
}

/// The workspace's real path, which every hashed file must lie within.
pub(super) struct Root(PathBuf);

impl Root {
    /// The real path of the workspace.
    pub(super) fn of(workspace: &Path) -> Result<Self, String> {
        let real = workspace.canonicalize();
        real.map(Self).map_err(|error| error.to_string())
    }

    /// Whether the file, once its links are followed, lies in the workspace.
    pub(super) fn holds(&self, file: &Path) -> bool {
        file.canonicalize()
            .is_ok_and(|real| real.starts_with(&self.0))
    }
}
