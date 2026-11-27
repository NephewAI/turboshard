//! The file commands a protocol writes.

use std::io::Write;
use std::path::Path;

use serde::Serialize;

use super::Protocol;
use super::delimiter::Seed;
use super::entry::Entry;
use super::error::ProtocolError;
use super::output::ActionOutput;
use super::text::{Markdown, OutputValue};

impl<L: Write, F: Write> Protocol<L, F> {
    /// Sets an output, in heredoc form so no value can end its entry early.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard::actions::protocol::{
    ///     ActionOutput, EntryFile, OutputValue, Protocol,
    /// };
    ///
    /// let mut protocol = Protocol::new(vec![], vec![], vec![], vec![]);
    /// let value = OutputValue::from("one\ntwo");
    /// protocol.set_output(ActionOutput::Tasks, &value).unwrap();
    /// let written = String::from_utf8(protocol.into_parts().outputs).unwrap();
    /// let file: EntryFile = written.parse().unwrap();
    /// assert_eq!(file.entries().len(), 1);
    /// assert_eq!(file.entries()[0].value, value.as_ref().into());
    /// ```
    pub fn set_output(
        &mut self,
        output: ActionOutput,
        value: &OutputValue,
    ) -> Result<(), ProtocolError> {
        let name = output.name();
        let entry =
            Entry::heredoc(name.as_ref(), value.as_ref(), Seed::random());
        Ok(self.outputs.write_all(entry.as_bytes())?)
    }

    /// Sets an output to a value's single-line JSON, which `fromJSON` reads.
    pub fn set_json<T: Serialize>(
        &mut self,
        output: ActionOutput,
        value: &T,
    ) -> Result<(), ProtocolError> {
        self.set_output(
            output,
            &OutputValue::from(serde_json::to_string(value)?),
        )
    }

    /// Appends Markdown to the step summary, ending it with a line break.
    pub fn append_summary(
        &mut self,
        markdown: &Markdown,
    ) -> Result<(), ProtocolError> {
        let text = markdown.as_ref();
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
