//! The file commands a protocol writes.

use std::io::Write;
use std::path::Path;

use serde::Serialize;

use super::RunnerProtocol;
use super::action_output::ActionOutput;
use super::file_entry::FileEntry;
use super::heredoc_delimiter::DelimiterSeed;
use super::protocol_error::ProtocolError;

impl<L: Write, F: Write> RunnerProtocol<L, F> {
    /// Sets an output, in heredoc form so no value can end its entry early.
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
    /// let written = String::from_utf8(protocol.into_parts().outputs).unwrap();
    /// let file: EntryFile = written.parse().unwrap();
    /// assert_eq!(file.file_entries().len(), 1);
    /// assert_eq!(file.file_entries()[0].value, value);
    /// ```
    pub fn set_output(
        &mut self,
        output: ActionOutput,
        value: &str,
    ) -> Result<(), ProtocolError> {
        self.set_named_output(output.output_name(), value)
    }

    /// Sets an output by any name, in heredoc form like `set_output`.
    pub fn set_named_output(
        &mut self,
        name: &str,
        value: &str,
    ) -> Result<(), ProtocolError> {
        let entry = FileEntry::render_heredoc(
            name,
            value,
            DelimiterSeed::random_delimiter(),
        );
        Ok(self.outputs.write_all(entry.as_bytes())?)
    }

    /// Sets an output to a value's single-line JSON, which `fromJSON` reads.
    pub fn set_json<T: Serialize>(
        &mut self,
        output: ActionOutput,
        value: &T,
    ) -> Result<(), ProtocolError> {
        self.set_output(output, &serde_json::to_string(value)?)
    }

    /// Appends Markdown to the step summary, ending it with a line break.
    pub fn append_summary(
        &mut self,
        markdown: &str,
    ) -> Result<(), ProtocolError> {
        let text = markdown;
        let ending = if text.ends_with('\n') { "" } else { "\n" };
        Ok(self
            .summary
            .write_all(format!("{text}{ending}").as_bytes())?)
    }

    /// Puts a directory on the `PATH` of the steps that follow.
    pub fn add_path(&mut self, directory: &Path) -> Result<(), ProtocolError> {
        let text = directory
            .to_str()
            .filter(|text| !text.is_empty() && !text.contains(['\n', '\r']));
        let text = text.ok_or(ProtocolError::BadPath)?;
        Ok(writeln!(self.path, "{text}")?)
    }
}

#[cfg(test)]
mod tests;
