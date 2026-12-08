//! This module writes the file commands of a protocol: outputs, the step
//! summary and the path.

use std::io::Write;
use std::path::Path;

use serde::Serialize;

use super::RunnerProtocol;
use super::action_output::ActionOutput;
use super::entries::FileEntry;
use crate::SetupError;
use uuid::Uuid;

impl<L: Write, F: Write> RunnerProtocol<L, F> {
    /// # Set Output
    ///
    /// Sets an output in heredoc form, so that no value can end its entry
    /// early.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_setups::protocol::{
    ///     ActionOutput, EntryFile, RunnerProtocol,
    /// };
    ///
    /// let mut protocol = RunnerProtocol::new(vec![], vec![], vec![], vec![]);
    /// let value = String::from("one\ntwo");
    /// protocol.set_output(ActionOutput::Tasks, &value).unwrap();
    /// let written = String::from_utf8(protocol.outputs).unwrap();
    /// let file: EntryFile = written.parse().unwrap();
    /// assert_eq!(file.file_entries().len(), 1);
    /// assert_eq!(file.file_entries()[0].value, value);
    /// ```
    pub fn set_output(
        &mut self,
        output: ActionOutput,
        value: &str,
    ) -> Result<(), SetupError> {
        self.set_named_output(output.output_name(), value)
    }

    /// # Set Named Output
    ///
    /// Sets an output by any name, in the heredoc form that `set_output` uses.
    pub fn set_named_output(
        &mut self,
        name: &str,
        value: &str,
    ) -> Result<(), SetupError> {
        let entry = FileEntry::render_heredoc(name, value, Uuid::new_v4());
        Ok(self.outputs.write_all(entry.as_bytes())?)
    }

    /// # Set JSON Output
    ///
    /// Sets an output to the single-line JSON of a value, which `fromJSON`
    /// reads.
    pub fn set_json<T: Serialize>(
        &mut self,
        output: ActionOutput,
        value: &T,
    ) -> Result<(), SetupError> {
        self.set_output(output, &serde_json::to_string(value)?)
    }

    /// # Append Summary
    ///
    /// Appends Markdown to the step summary and ends it with a line break.
    pub fn append_summary(&mut self, markdown: &str) -> Result<(), SetupError> {
        let text = markdown;
        let ending = if text.ends_with('\n') { "" } else { "\n" };
        Ok(self
            .summary
            .write_all(format!("{text}{ending}").as_bytes())?)
    }

    /// # Add Path Directory
    ///
    /// Puts a directory on the `PATH` of the steps that follow. The directory
    /// must be non-empty text without line breaks.
    pub fn add_path(&mut self, directory: &Path) -> Result<(), SetupError> {
        let text = directory
            .to_str()
            .filter(|text| !text.is_empty() && !text.contains(['\n', '\r']));
        let text = text.ok_or(SetupError::BadPath)?;
        Ok(writeln!(self.path, "{text}")?)
    }
}

#[cfg(test)]
mod file_commands_tests;
