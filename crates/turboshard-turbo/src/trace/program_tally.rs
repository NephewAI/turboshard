//! The count of programs that a task started against the processes that
//! announced themselves, which tells when one ran without the shim.

use super::shim_log::{ShimKind, ShimLine};

/// The programs a task started and the processes that announced themselves.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) struct ProgramTally {
    /// The programs that processes asked to start.
    started: usize,
    /// The starts that failed.
    failed: usize,
    /// The processes that announced themselves.
    announced: usize,
    /// The static programs that started, which announce nothing.
    static_started: usize,
    /// The starts of static programs that failed.
    static_failed: usize,
}

impl ProgramTally {
    /// Counts the line, if it is about programs.
    pub(super) fn count_line(self, line: &ShimLine) -> Self {
        match line.kind {
            ShimKind::Exec => Self {
                started: self.started.saturating_add(1),
                ..self
            },
            ShimKind::ExecFailed => Self {
                failed: self.failed.saturating_add(1),
                ..self
            },
            ShimKind::Announce => Self {
                announced: self.announced.saturating_add(1),
                ..self
            },
            ShimKind::StaticStart => Self {
                static_started: self.static_started.saturating_add(1),
                ..self
            },
            ShimKind::StaticFailed => Self {
                static_failed: self.static_failed.saturating_add(1),
                ..self
            },
            ShimKind::Observe
            | ShimKind::Write
            | ShimKind::List
            | ShimKind::ListTracked
            | ShimKind::Unseen => self,
        }
    }

    /// How many processes ran without announcing themselves. The task's own
    /// process and each program that started successfully, apart from the
    /// static ones, should have.
    pub(super) const fn count_silent(self) -> usize {
        let dynamic = self.started.saturating_sub(self.failed).saturating_sub(
            self.static_started.saturating_sub(self.static_failed),
        );
        dynamic.saturating_add(1).saturating_sub(self.announced)
    }
}

#[cfg(test)]
mod program_tally_tests;
