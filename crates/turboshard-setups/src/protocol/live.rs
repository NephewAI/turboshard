//! This module opens the protocol on the runner's real files.

use std::fs::{File, OpenOptions};
use std::io;
use std::path::Path;

use super::RunnerFile;
use super::RunnerProtocol;
use crate::SetupError;

/// # Live Runner Protocol
///
/// The protocol on stdout and the runner's real files.
pub type LiveProtocol = RunnerProtocol<io::Stdout, File>;

impl RunnerProtocol<io::Stdout, File> {
    /// # Open Live Protocol
    ///
    /// Opens the protocol on stdout and on the files that the runner named.
    /// Each file path is `None` when the runner did not set its variable.
    pub fn open_live(
        output: Option<&Path>,
        summary: Option<&Path>,
        path: Option<&Path>,
    ) -> Result<Self, SetupError> {
        let open = |file: RunnerFile,
                    path: Option<&Path>|
         -> Result<File, SetupError> {
            let path = path.ok_or(SetupError::NoFile { file })?;
            Ok(OpenOptions::new().append(true).create(true).open(path)?)
        };
        let outputs = open(RunnerFile::Output, output)?;
        let summary = open(RunnerFile::Summary, summary)?;
        let path = open(RunnerFile::Path, path)?;
        Ok(Self::new(io::stdout(), outputs, summary, path))
    }
}
