//! A path inside the repository.

/// A path inside the repository, relative to its root and `/`-separated.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    bolero_generator::TypeGenerator,
)]
pub(crate) struct RepoPath(pub(crate) String);

impl RepoPath {
    /// Whether the path is `directory` or lies below it; every path lies in
    /// the repository root.
    pub(super) fn is_within(&self, directory: &Self) -> bool {
        directory.0.is_empty()
            || self
                .0
                .strip_prefix(&directory.0)
                .is_some_and(|below| below.is_empty() || below.starts_with('/'))
    }
}

impl AsRef<std::path::Path> for RepoPath {
    fn as_ref(&self) -> &std::path::Path {
        std::path::Path::new(&self.0)
    }
}
