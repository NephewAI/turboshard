//! This module holds the protocols of the runner's files and log, in both the
//! written and the read direction.

mod action_output;
mod annotation;
mod annotation_level;
mod entries;
mod entry_name;
mod file_commands;
mod live;
mod path_file;
mod runner_file;
mod source_position;
mod write_annotation;

pub use self::action_output::ActionOutput;
pub use self::annotation::RunAnnotation;
pub use self::annotation_level::AnnotationLevel;
pub use self::entries::{EntryFile, FileEntry, NameComparison};
pub use self::entry_name::{EntryName, EntryNameError};
pub use self::live::LiveProtocol;
pub use self::path_file::PathFile;
pub use self::runner_file::RunnerFile;
pub use self::source_position::{SourceColumn, SourceLine};

/// # Runner Protocol
///
/// The runner's protocol over a log and its file commands. The type parameters
/// are the log and the file types.
#[derive(Debug)]
pub struct RunnerProtocol<L, F> {
    /// The stdout log, where workflow commands go.
    pub log: L,
    /// The `GITHUB_OUTPUT` file.
    pub outputs: F,
    /// The `GITHUB_STEP_SUMMARY` file.
    pub summary: F,
    /// The `GITHUB_PATH` file.
    pub path: F,
}

impl<L, F> RunnerProtocol<L, F> {
    /// # Runner Protocol Constructor
    ///
    /// Creates a protocol over a log and the three files, whatever they are.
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
mod protocol_tests;
