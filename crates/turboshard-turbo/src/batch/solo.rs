//! Why the members of a batch run their own commands.

use super::report::ReportError;

/// Why a batch's members run alone.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub(crate) enum SoloReason {
    /// The command could not start or be waited on.
    #[error("the tool could not start: {0}")]
    NotStarted(String),
    /// A signal ended the command.
    #[error("the tool exited by a signal")]
    Signaled,
    /// The output is not a report of the format.
    #[error("the output is not a {format} report: {error}")]
    Unreadable {
        /// The format's name.
        format: &'static str,
        /// The first error the reader hit.
        error: ReportError,
    },
    /// A reported file is in no member's directory.
    #[error("a reported file belongs to no member: {0}")]
    Stray(String),
    /// The exit passes where the report fails, or the other way round.
    #[error(
        "the exit contradicts the report: exit code {exit}, {failing} failing \
         of {total} entries"
    )]
    Contradiction {
        /// The exit code.
        exit: i32,
        /// How many entries fail a member.
        failing: usize,
        /// How many entries the report holds.
        total: usize,
    },
}
