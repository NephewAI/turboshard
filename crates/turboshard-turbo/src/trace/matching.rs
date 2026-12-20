//! Decides whether a recorded trace still holds at the current commit.

use std::collections::BTreeSet;

use super::format::Trace;
use super::head::HeadView;
use super::manifest::{MANIFEST_FILE, ManifestFingerprint};
use super::resolution::PackageResolution;

/// The path prefixes of the system and the toolchain, whose reads do not stop a
/// trace from matching.
const SYSTEM_PREFIXES: [&str; 13] = [
    "/opt/hostedtoolcache/",
    "/run/current-system/",
    "/run/wrappers/",
    "/usr/",
    "/lib/",
    "/lib64/",
    "/bin/",
    "/sbin/",
    "/etc/",
    "/proc/",
    "/sys/",
    "/dev/",
    "/nix/store/",
];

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
    /// Builds a miss of `kind` about `detail`.
    fn about(kind: MissKind, detail: &str) -> Self {
        Self {
            kind,
            detail: detail.to_owned(),
        }
    }
}

/// # Match Context
///
/// What the commit says about the task that a trace is checked for.
#[derive(Debug, Clone, Copy)]
pub struct MatchContext<'a> {
    /// The path of the task's own `package.json`, which counts in full.
    pub own_manifest: &'a str,
    /// What the lockfile installs for the task's package and the packages of
    /// the repository it depends on, or `None` when it could not be worked
    /// out.
    pub installed: Option<&'a BTreeSet<PackageResolution>>,
}

/// # Trace Matcher
///
/// Checks recorded traces against the files the current commit holds.
#[derive(Debug, Clone, Copy)]
pub struct TraceMatcher<'a, Head: HeadView> {
    /// The commit's files.
    head: &'a Head,
}

impl<'a, Head: HeadView> TraceMatcher<'a, Head> {
    /// Matches traces against `head`.
    pub const fn new(head: &'a Head) -> Self {
        Self { head }
    }

    /// # Check Trace
    ///
    /// Passes when everything the task read is as the commit has it: every
    /// tracked file has the same blob id, every listed directory the same
    /// names, every missing path is still missing and every package the task
    /// loaded is still installed. A trace that read outside the repository or
    /// an untracked file never passes.
    pub fn check_trace(
        &self,
        trace: &Trace,
        context: &MatchContext<'_>,
    ) -> Result<(), TraceMiss> {
        Self::check_outside(trace)
            .and_then(|()| self.check_reads(trace, context))
            .and_then(|()| self.check_listings(trace))
            .and_then(|()| self.check_absent(trace))
            .and_then(|()| Self::check_installed(trace, context))
    }

    /// Fails on a read of a path that is not the system or the toolchain.
    fn check_outside(trace: &Trace) -> Result<(), TraceMiss> {
        trace
            .outside_paths()
            .find(|path| {
                !SYSTEM_PREFIXES.iter().any(|prefix| path.starts_with(prefix))
            })
            .map_or(Ok(()), |path| {
                Err(TraceMiss::about(MissKind::OutsideRead, path))
            })
    }

    /// Fails on a read file that is untracked or has another blob id.
    fn check_reads(
        &self,
        trace: &Trace,
        context: &MatchContext<'_>,
    ) -> Result<(), TraceMiss> {
        trace.read_files().try_for_each(|(path, blob)| {
            let now = self.head.find_blob(path).ok_or_else(|| {
                TraceMiss::about(MissKind::UntrackedRead, path)
            })?;
            (now == *blob || self.is_unaffecting(trace, context, path))
                .then_some(())
                .ok_or_else(|| TraceMiss::about(MissKind::FileChanged, path))
        })
    }

    /// Whether a manifest, other than the task's own, changed only in ways
    /// that do not matter to a reader outside its package.
    fn is_unaffecting(
        &self,
        trace: &Trace,
        context: &MatchContext<'_>,
        path: &str,
    ) -> bool {
        let is_manifest = path.rsplit('/').next() == Some(MANIFEST_FILE);
        let recorded = trace.find_manifest(path);
        let current = self
            .head
            .read_text(path)
            .and_then(|text| ManifestFingerprint::read_manifest(&text));
        is_manifest
            && path != context.own_manifest
            && recorded.is_some()
            && recorded == current.as_ref()
    }

    /// Fails on a listed directory whose names differ.
    fn check_listings(&self, trace: &Trace) -> Result<(), TraceMiss> {
        trace.listed_directories().try_for_each(|(directory, names)| {
            let recorded: BTreeSet<String> =
                names.into_iter().map(str::to_owned).collect();
            (self.head.list_names(directory).as_ref() == Some(&recorded))
                .then_some(())
                .ok_or_else(|| {
                    TraceMiss::about(MissKind::ListingChanged, directory)
                })
        })
    }

    /// Fails on a path the task found missing that the commit has.
    fn check_absent(&self, trace: &Trace) -> Result<(), TraceMiss> {
        trace.absent_paths().try_for_each(|path| {
            let present = self.head.find_blob(path).is_some()
                || self.head.list_names(path).is_some();
            (!present).then_some(()).ok_or_else(|| {
                TraceMiss::about(MissKind::PathAppeared, path)
            })
        })
    }

    /// Fails on a loaded package version that the lockfile does not install.
    fn check_installed(
        trace: &Trace,
        context: &MatchContext<'_>,
    ) -> Result<(), TraceMiss> {
        trace.resolutions.iter().try_for_each(|loaded| {
            context
                .installed
                .is_some_and(|installed| installed.contains(loaded))
                .then_some(())
                .ok_or_else(|| {
                    TraceMiss::about(
                        MissKind::Lockfile,
                        &format!("{}@{}", loaded.name, loaded.version.0),
                    )
                })
        })
    }
}


#[cfg(test)]
mod matching_tests;
