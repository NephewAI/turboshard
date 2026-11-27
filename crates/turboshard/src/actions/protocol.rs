//! The runner's file and log protocols, written and read.

mod annotation;
mod command;
mod delimiter;
mod entry;
mod error;
mod escape;
mod files;
mod group;
mod level;
mod live;
mod log;
mod output;
mod path_file;
mod position;
mod property;
mod text;

pub use self::annotation::Annotation;
pub use self::command::WorkflowCommand;
pub use self::entry::{Entry, EntryFile, Keys};
pub use self::error::{ProtocolError, RunnerFile};
pub use self::group::{Group, Opened};
pub use self::level::Level;
pub use self::live::Live;
pub use self::output::{ActionOutput, OutputDescription, OutputName};
pub use self::path_file::PathFile;
pub use self::position::{Column, Line};
pub use self::text::{
    EntryName, EntryValue, Markdown, Message, OutputValue, SourcePath, Title,
};

/// The runner's protocol over a log and its file commands.
#[derive(Debug)]
pub struct Protocol<L, F> {
    /// Stdout, where workflow commands go.
    log: L,
    /// `GITHUB_OUTPUT`.
    outputs: F,
    /// `GITHUB_STEP_SUMMARY`.
    summary: F,
    /// `GITHUB_PATH`.
    path: F,
}

/// The writers a protocol held, taken back.
#[derive(Debug)]
pub struct Parts<L, F> {
    /// The log.
    pub log: L,
    /// The outputs file.
    pub outputs: F,
    /// The step summary file.
    pub summary: F,
    /// The path file.
    pub path: F,
}

impl<L, F> Protocol<L, F> {
    /// A protocol over a log and the three files, whatever they are.
    pub const fn new(log: L, outputs: F, summary: F, path: F) -> Self {
        Self {
            log,
            outputs,
            summary,
            path,
        }
    }

    /// The writers, to read back what was written.
    pub fn into_parts(self) -> Parts<L, F> {
        Parts {
            log: self.log,
            outputs: self.outputs,
            summary: self.summary,
            path: self.path,
        }
    }
}

#[cfg(test)]
mod tests;
