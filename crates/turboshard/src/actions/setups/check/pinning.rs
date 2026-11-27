//! Whether a remote action must be pinned to a commit.

use crate::actions::api::GitRef;
use crate::actions::setups::spec::{ActionRefError, CommitSha};

/// Whether a remote action must be pinned to a commit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Pinning {
    /// In the config, where nothing else reads the pin.
    Required,
    /// Inside an action's own files, where tools read the ref.
    Optional,
}

impl Pinning {
    /// Why `git_ref` is not a commit, when it has to be.
    pub(super) fn check(self, git_ref: &GitRef) -> Option<ActionRefError> {
        match self {
            Self::Required => git_ref.0.parse::<CommitSha>().err(),
            Self::Optional => None,
        }
    }
}
