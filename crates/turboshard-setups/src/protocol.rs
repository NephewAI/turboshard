//! The runner's file and log protocols, written and read.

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
