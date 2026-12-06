//! The runner's file and log protocols, written and read.

mod action_output;
mod annotation_level;
mod entry_name;
mod file_commands;
mod file_entry;
mod live_protocol;
mod path_file;
mod protocol_error;
mod run_annotation;
mod source_position;
mod write_annotation;

pub use self::action_output::ActionOutput;
pub use self::annotation_level::AnnotationLevel;
pub use self::entry_name::EntryName;
pub use self::file_entry::{EntryFile, FileEntry, NameComparison};
pub use self::live_protocol::LiveProtocol;
pub use self::path_file::PathFile;
pub use self::protocol_error::{ProtocolError, RunnerFile};
pub use self::run_annotation::RunAnnotation;
pub use self::source_position::{SourceColumn, SourceLine};

/// The runner's protocol over a log and its file commands.
#[derive(Debug)]
pub struct RunnerProtocol<L, F> {
    /// Stdout, where workflow commands go.
    pub log: L,
    /// `GITHUB_OUTPUT`.
    pub outputs: F,
    /// `GITHUB_STEP_SUMMARY`.
    pub summary: F,
    /// `GITHUB_PATH`.
    pub path: F,
}

impl<L, F> RunnerProtocol<L, F> {
    /// A protocol over a log and the three files, whatever they are.
    pub const fn new(log: L, outputs: F, summary: F, path: F) -> Self {
        Self {
            log,
            outputs,
            summary,
            path,
        }
    }
}

#[cfg(test)]
mod tests;
