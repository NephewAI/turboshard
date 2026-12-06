//! Archives and names for the fetch properties.

use std::path::{Path, PathBuf};

use bolero::generator::{ValueGenerator, one_value_of, produce};

use super::super::RemoteAction;
use crate::{RepoName, RepoOwner};

/// A name of letters and the characters that trouble a path.
pub(super) fn generate_slug() -> impl ValueGenerator<Output = String> {
    let chars = one_value_of(['a', '.', '/', '\\', '-', '_', '%', '\0']);
    produce::<Vec<char>>()
        .with()
        .values(chars)
        .map_gen(|chars| chars.into_iter().collect())
}

/// The directory of owner, repo and ref text, when the names are valid.
pub(super) fn cache_dir(
    cache: &Path,
    key: &(String, String, String),
) -> Option<PathBuf> {
    let owner: RepoOwner = key.0.parse().ok()?;
    let repo: RepoName = key.1.parse().ok()?;
    Some(RemoteAction::cache_dir(
        cache,
        &owner,
        &repo,
        &key.2,
    ))
}
