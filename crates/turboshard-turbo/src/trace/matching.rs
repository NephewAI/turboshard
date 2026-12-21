//! Decides whether a recorded trace still holds at the current commit.

use std::collections::BTreeSet;

use super::format::Trace;
use super::head::HeadView;
use super::listing_match::ListingMatch;
use super::miss::{MissKind, TraceMiss};
use super::reads::ReadCheck;
use super::resolution::PackageResolution;
use super::tool_state::is_in_tool_state;

/// The path prefixes of the system and the toolchain. A read of one, of a path
/// below it or of an ancestor of it does not stop a trace from matching.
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

/// Splits `path` into its non-empty components.
fn split_components(path: &str) -> Vec<&str> {
    path.split('/').filter(|part| !part.is_empty()).collect()
}

/// Whether `path` lies in a system prefix, is an ancestor of one, or lies in a
/// tool's state under a home directory, comparing whole components.
fn is_system_path(path: &str) -> bool {
    let parts = split_components(path);
    is_in_tool_state(&parts)
        || SYSTEM_PREFIXES.iter().any(|prefix| {
            parts
                .iter()
                .zip(split_components(prefix))
                .all(|(part, wanted)| *part == wanted)
        })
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
            .and_then(|()| {
                ReadCheck { head: self.head }.check_reads(trace, context)
            })
            .and_then(|()| {
                ListingMatch { head: self.head }.check_listings(trace, context)
            })
            .and_then(|()| self.check_absent(trace))
            .and_then(|()| Self::check_installed(trace, context))
    }

    /// Fails on a read of a path that is not the system or the toolchain.
    fn check_outside(trace: &Trace) -> Result<(), TraceMiss> {
        trace
            .outside_paths()
            .find(|path| !is_system_path(path))
            .map_or(Ok(()), |path| {
                Err(TraceMiss::about(MissKind::OutsideRead, path))
            })
    }

    /// Fails on a path the task found missing that the commit has.
    fn check_absent(&self, trace: &Trace) -> Result<(), TraceMiss> {
        trace.absent_paths().try_for_each(|path| {
            let present = self.head.find_blob(path).is_some()
                || self.head.list_names(path).is_some();
            (!present)
                .then_some(())
                .ok_or_else(|| TraceMiss::about(MissKind::PathAppeared, path))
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
