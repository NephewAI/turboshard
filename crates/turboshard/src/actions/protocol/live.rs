//! The protocol on the runner's real files.

use std::fs::{File, OpenOptions};
use std::io;
use std::path::PathBuf;

use super::Protocol;
use super::error::{ProtocolError, RunnerFile};
use crate::environment::RunnerFiles;

/// The protocol on stdout and the runner's real files.
pub type Live = Protocol<io::Stdout, File>;

impl Protocol<io::Stdout, File> {
    /// The protocol on stdout and the files the runner named.
    pub fn live(files: &RunnerFiles) -> Result<Self, ProtocolError> {
        let open = |file: RunnerFile,
                    path: Option<&PathBuf>|
         -> Result<File, ProtocolError> {
            let path = path.ok_or(ProtocolError::NoFile { file })?;
            Ok(OpenOptions::new().append(true).create(true).open(path)?)
        };
        let outputs = open(RunnerFile::Output, files.output.as_ref())?;
        let summary = open(RunnerFile::Summary, files.summary.as_ref())?;
        let path = open(RunnerFile::Path, files.path.as_ref())?;
        Ok(Self::new(io::stdout(), outputs, summary, path))
    }
}
