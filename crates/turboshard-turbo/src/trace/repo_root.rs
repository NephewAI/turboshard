//! The repository root that touched paths are sorted against.

/// # Repository Root
///
/// The components of the absolute path of the repository root.
#[derive(Debug, Clone)]
pub(super) struct RepoRoot(Vec<String>);

impl RepoRoot {
    /// The root whose components are `parts`.
    pub(super) fn from_components(parts: &[&str]) -> Self {
        Self(parts.iter().map(|part| (*part).to_owned()).collect())
    }

    /// Whether `parts` names a directory that holds the root, which says where
    /// the checkout lives rather than what the task reads.
    pub(super) fn is_held_by(&self, parts: &[&str]) -> bool {
        parts.len() < self.0.len() && self.starts(parts)
    }

    /// Returns the components below the root, or `None` when `parts` lies
    /// outside it.
    pub(super) fn strip_root<'a>(
        &self,
        parts: &'a [&'a str],
    ) -> Option<&'a [&'a str]> {
        parts.get(self.0.len()..).filter(|_| self.starts(parts))
    }

    /// Whether the components the root and `parts` share are equal.
    fn starts(&self, parts: &[&str]) -> bool {
        parts.iter().zip(&self.0).all(|(part, root)| *part == root)
    }
}
