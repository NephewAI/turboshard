//! Why a trace does not hold at the current commit.

/// How many leading components of a path tell misses apart.
const MISS_PATH_DEPTH: usize = 4;

/// # Miss Kind
///
/// Why a task's traces do not let the plan skip it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MissKind {
    /// No stored trace has the task's weak key.
    NoCandidate,
    /// A file the task read has another blob id now.
    FileChanged,
    /// A directory the task listed holds other names now.
    ListingChanged,
    /// A path the task found missing exists now.
    PathAppeared,
    /// A package the task loaded is not what the lockfile installs.
    Lockfile,
    /// The task read a file outside the repository.
    OutsideRead,
    /// The task read a file that git does not track.
    UntrackedRead,
}

impl std::fmt::Display for MissKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::NoCandidate => "no candidate",
            Self::FileChanged => "file changed",
            Self::ListingChanged => "listing changed",
            Self::PathAppeared => "path appeared",
            Self::Lockfile => "lockfile",
            Self::OutsideRead => "outside read",
            Self::UntrackedRead => "untracked read",
        })
    }
}

/// # Trace Miss
///
/// A trace that does not hold at the current commit, with what differs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceMiss {
    /// The kind of difference.
    pub kind: MissKind,
    /// The path or package that differs.
    pub detail: String,
}

impl TraceMiss {
    /// Cuts the detail to its first four components, so that paths under one
    /// directory group.
    pub(super) fn cut_detail(&self) -> String {
        let cut = self
            .detail
            .split('/')
            .filter(|part| !part.is_empty())
            .take(MISS_PATH_DEPTH)
            .collect::<Vec<_>>()
            .join("/");
        if self.detail.starts_with('/') {
            format!("/{cut}")
        } else {
            cut
        }
    }

    /// # Miss Without Detail
    ///
    /// Builds a miss of `kind` that names no path or package.
    #[must_use]
    pub fn without_detail(kind: MissKind) -> Self {
        Self {
            kind,
            detail: String::new(),
        }
    }

    /// Builds a miss of `kind` about `detail`.
    pub(super) fn about(kind: MissKind, detail: &str) -> Self {
        Self {
            kind,
            detail: detail.to_owned(),
        }
    }
}

#[cfg(test)]
mod miss_tests;
