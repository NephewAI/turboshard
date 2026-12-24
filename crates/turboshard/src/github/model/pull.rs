//! The number of a pull request.

/// # Pull Request Number
///
/// The number that GitHub gives a pull request in its repository.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PullNumber(pub u64);

impl PullNumber {
    /// Reads the number out of a merge queue entry's branch, such as
    /// `refs/heads/gh-readonly-queue/main/pr-12-d84d1c4d`, or gives `None` for
    /// any other branch.
    pub(crate) fn from_queue_branch(branch: &str) -> Option<Self> {
        let (_, entry) = branch.rsplit_once('/')?;
        let (number, _) = entry.strip_prefix("pr-")?.split_once('-')?;
        number.parse().ok().map(Self)
    }
}

#[cfg(test)]
mod pull_tests;
