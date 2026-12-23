//! Turns the logs that a task's preload shim wrote into the task's access log.

use std::collections::BTreeSet;
use std::path::Path;
use std::time::SystemTime;

use super::access::AccessLog;
use super::bundler_listing::BundlerListings;
use super::links::LinkedPath;
use super::paths::{PathClass, PathClassifier, RepoPath};
use super::probe::{AccessKind, Probe};
use super::runner_manifest::{ROOT_MANIFEST, RunnerRead};
use super::shim_log::{ShimKind, ShimLine, UnreadableLine};

/// # Shim Replay
///
/// Reads the log files of one task, one for each process that loaded the shim,
/// and records what they say against the file system as it is now.
pub(super) struct ShimReplay<'a> {
    /// Sorts the paths the task touched.
    pub(super) classifier: &'a PathClassifier,
    /// When the task started, which tells the files that it changed or made.
    pub(super) started: SystemTime,
}

impl ShimReplay<'_> {
    /// Builds the access log of the logs in `directory`. A line that cannot be
    /// read, or logs that do not say the shim saw all of the task, mark the
    /// log as having unseen parts.
    pub(super) fn replay_logs(&self, directory: &Path) -> AccessLog {
        let lines = Self::read_lines(directory);
        let unreadable = lines.iter().filter(|line| line.is_err()).count();
        let lines: BTreeSet<ShimLine> = lines.into_iter().flatten().collect();
        let complete = lines.iter().any(|line| line.kind == ShimKind::Complete);
        let started = AccessLog {
            started: Some(self.started),
            ..AccessLog::default()
        };
        let bundler = BundlerListings {
            classifier: self.classifier,
            lines: &lines,
            started: self.started,
        };
        let mut log = lines
            .iter()
            .fold(started, |log, line| self.replay_line(log, &bundler, line));
        log.note_unseen(unreadable.saturating_add(usize::from(!complete)));
        log
    }

    /// Returns the log with what one line says.
    fn replay_line(
        &self,
        mut log: AccessLog,
        bundler: &BundlerListings<'_>,
        line: &ShimLine,
    ) -> AccessLog {
        if let Some(read) = self.read_for_runner(line) {
            log.runner = Some(read);
        } else if let Some(kind) = bundler.find_access(line) {
            self.record_line(&mut log, kind, &line.path);
        }
        log
    }

    /// Reads every line of every log file in the directory. A directory that
    /// cannot be read has no lines, and a file has one that cannot be.
    fn read_lines(directory: &Path) -> Vec<Result<ShimLine, UnreadableLine>> {
        std::fs::read_dir(directory)
            .into_iter()
            .flatten()
            .flatten()
            .flat_map(|entry| {
                std::fs::read(entry.path()).map_or_else(
                    |_| vec![Err(UnreadableLine)],
                    |bytes| Self::parse_lines(&bytes),
                )
            })
            .collect()
    }

    /// Reads the lines of one log file.
    fn parse_lines(bytes: &[u8]) -> Vec<Result<ShimLine, UnreadableLine>> {
        String::from_utf8_lossy(bytes)
            .lines()
            .map(|line| {
                line.parse::<ShimLine>()
                    .ok()
                    .filter(|read| !read.path.contains('\u{fffd}'))
                    .ok_or(UnreadableLine)
            })
            .collect()
    }

    /// Reads the root manifest when the line says that the program which runs
    /// the task's script read it, or gives `None` for any other line.
    fn read_for_runner(&self, line: &ShimLine) -> Option<RunnerRead> {
        let root = PathClass::Repository(RepoPath(ROOT_MANIFEST.to_owned()));
        (line.kind == ShimKind::RunnerRead
            && self.classifier.classify_path(&line.path) == root)
            .then(|| {
                RunnerRead::read_manifest(Path::new(&line.path), self.started)
            })
            .flatten()
    }

    /// Records one touch of the path, and one of each path that its links lead
    /// to.
    fn record_line(&self, log: &mut AccessLog, kind: AccessKind, path: &str) {
        let class = self.classifier.classify_path(path);
        self.record_touch(log, class, kind, path);
        LinkedPath(Path::new(path))
            .list_hops()
            .iter()
            .for_each(|hop| {
                let hop = hop.to_string_lossy();
                let class = self.classifier.classify_path(&hop);
                self.record_touch(log, class, kind, &hop);
            });
    }

    /// Records a touch, looking at the file system only when the log has not
    /// seen the path yet.
    fn record_touch(
        &self,
        log: &mut AccessLog,
        class: PathClass,
        kind: AccessKind,
        path: &str,
    ) {
        let wanted = log.wants_probe(&class, kind);
        let listing = log.wants_listing(&class, kind);
        let probe = if wanted && kind != AccessKind::Write {
            Probe::probe_path(Path::new(path), listing)
        } else {
            Probe::Unknown
        };
        log.record_access(class, kind, probe.mark_changed_since(self.started));
    }
}

#[cfg(test)]
mod shim_replay_tests;
