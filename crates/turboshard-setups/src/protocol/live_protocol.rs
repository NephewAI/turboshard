//! The protocol on the runner's real files.

use std::fs::{File, OpenOptions};
use std::io;
use std::path::Path;

use super::RunnerProtocol;
use super::protocol_error::{ProtocolError, RunnerFile};

/// The protocol on stdout and the runner's real files.
pub type LiveProtocol = RunnerProtocol<io::Stdout, File>;

impl RunnerProtocol<io::Stdout, File> {
    /// The protocol on stdout and the files the runner named.
    pub fn open_live(
        output: Option<&Path>,
        summary: Option<&Path>,
        path: Option<&Path>,
    ) -> Result<Self, ProtocolError> {
        let open = |file: RunnerFile,
                    path: Option<&Path>|
         -> Result<File, ProtocolError> {
            let path = path.ok_or(ProtocolError::NoFile { file })?;
            Ok(OpenOptions::new().append(true).create(true).open(path)?)
        };
        let outputs = open(RunnerFile::Output, output)?;
        let summary = open(RunnerFile::Summary, summary)?;
        let path = open(RunnerFile::Path, path)?;
        Ok(Self::new(io::stdout(), outputs, summary, path))
    }
}
