//! Why a trace does not hold at the current commit.

/// How many leading components of a path a report keeps.
const REPORTED_DEPTH: usize = 4;

/// Cuts a path to its first four components, so that paths under one directory
/// group.
pub(super) fn cut_path(path: &str) -> String {
    let cut = path
        .split('/')
        .filter(|part| !part.is_empty())
        .take(REPORTED_DEPTH)
        .collect::<Vec<_>>()
        .join("/");
    if path.starts_with('/') {
        format!("/{cut}")
    } else {
        cut
    }
}

/// # Miss Kind
///
/// Why a task's traces do not let the plan skip it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MissKind {
    /// No stored trace has the task's weak key.
    NoCandidate,
    /// The stored trace has another format, such as an older version's, or is
    /// broken.
    Undecodable,
    /// A file the task read has another blob id now.
    FileChanged,
    /// A directory the task listed holds other names now.
    ListingChanged,
    /// A path the task found missing exists now.
    PathAppeared,
    /// The lockfile does not install a package the task loaded, answers a link
    /// it followed otherwise, or cannot be read.
    Lockfile,
    /// The task read a file that git does not track.
    UntrackedRead,
    /// The task looked for, or saw, a path that another task declares as an
    /// output, which the commit cannot vouch for.
    UncheckedOutput,
}

impl std::fmt::Display for MissKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::NoCandidate => "no candidate",
            Self::Undecodable => "undecodable trace",
            Self::FileChanged => "file changed",
            Self::ListingChanged => "listing changed",
            Self::PathAppeared => "path appeared",
            Self::Lockfile => "lockfile",
            Self::UntrackedRead => "untracked read",
            Self::UncheckedOutput => "another task's output",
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
    /// The path or package that differs, or why the trace does not decode.
    pub detail: String,
}

impl TraceMiss {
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
