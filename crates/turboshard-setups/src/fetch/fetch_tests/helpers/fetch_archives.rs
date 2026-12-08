//! This module holds the archives and names that the fetch properties use.

use std::path::{Path, PathBuf};

use bolero::generator::{ValueGenerator, one_value_of, produce};

use crate::fetch::RemoteAction;
use crate::{RepoName, RepoOwner};

/// Generates a name made of letters and of the characters that trouble a path.
pub(crate) fn generate_slug() -> impl ValueGenerator<Output = String> {
    let chars = one_value_of(['a', '.', '/', '\\', '-', '_', '%', '\0']);
    produce::<Vec<char>>()
        .with()
        .values(chars)
        .map_gen(|chars| chars.into_iter().collect())
}

/// Builds the directory for the owner, repository and ref text, when the names
/// are valid.
pub(crate) fn cache_dir(
    cache: &Path,
    key: &(String, String, String),
) -> Option<PathBuf> {
    let owner: RepoOwner = key.0.parse().ok()?;
    let repo: RepoName = key.1.parse().ok()?;
    Some(RemoteAction::cache_dir(cache, &owner, &repo, &key.2))
}
