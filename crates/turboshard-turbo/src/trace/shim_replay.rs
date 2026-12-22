//! Turns the logs that a task's preload shim wrote into the task's access log.

use std::collections::BTreeSet;
use std::path::Path;
use std::time::SystemTime;

use super::access::AccessLog;
use super::links::LinkedPath;
use super::paths::{PathClass, PathClassifier};
use super::probe::{AccessKind, Probe};
use super::program_tally::ProgramTally;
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
    /// Builds the access log of the logs in `directory`. A log with a line
    /// that cannot be read, a call the shim could not see, or a process that
    /// ran without the shim marks the log as having unseen parts.
    pub(super) fn replay_logs(&self, directory: &Path) -> AccessLog {
        let lines = Self::read_lines(directory);
        let unreadable = lines.iter().filter(|line| line.is_err()).count();
        let lines: Vec<ShimLine> = lines.into_iter().flatten().collect();
        let tally =
            lines.iter().fold(ProgramTally::default(), |tally, line| {
                tally.count_line(line)
            });
        let unseen = lines
            .iter()
            .filter(|line| line.kind == ShimKind::Unseen)
            .count();
        let mut log = AccessLog {
            started: Some(self.started),
            ..AccessLog::default()
        };
        lines
            .iter()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .filter_map(|line| line.kind.to_access().zip(Some(&line.path)))
            .for_each(|(kind, path)| self.record_line(&mut log, kind, path));
        log.note_unseen(
            unreadable
                .saturating_add(unseen)
                .saturating_add(tally.count_silent()),
        );
        log
    }

    /// Reads every line of every log file in the directory; a directory or
    /// file that cannot be read has no lines.
    fn read_lines(directory: &Path) -> Vec<Result<ShimLine, UnreadableLine>> {
        std::fs::read_dir(directory)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| std::fs::read(entry.path()).ok())
            .flat_map(|bytes| {
                String::from_utf8_lossy(&bytes)
                    .lines()
                    .map(|line| {
                        line.parse::<ShimLine>()
                            .ok()
                            .filter(|read| !read.path.contains('\u{fffd}'))
                            .ok_or(UnreadableLine)
                    })
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    /// Records one touch of the path, and one of the repository's file or
    /// package that its links lead to.
    fn record_line(&self, log: &mut AccessLog, kind: AccessKind, path: &str) {
        self.record_touch(log, self.classifier.classify_path(path), kind, path);
        if let Some(target) = LinkedPath(Path::new(path)).find_target() {
            let target = target.to_string_lossy();
            let class = self.classifier.classify_path(&target);
            if matches!(
                class,
                PathClass::Repository(_)
                    | PathClass::Resolution(_)
                    | PathClass::SharedStore
            ) {
                self.record_touch(log, class, kind, &target);
            }
        }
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
