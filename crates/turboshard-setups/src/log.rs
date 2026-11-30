//! A setup's held-back output, printed as one group when it finishes.

use std::time::Duration;

/// The line that closes a group.
const END_GROUP: &str = "::endgroup::";

/// The text a setup printed so far.
#[derive(Debug, Default)]
pub(crate) struct RunLog {
    /// Everything, in order.
    text: String,
}

impl RunLog {
    /// Adds a line of our own.
    pub(crate) fn push_note(&mut self, line: &str) {
        self.text.push_str(line);
        self.text.push('\n');
    }

    /// Adds output as a step printed it.
    pub(crate) fn push_raw_output(&mut self, output: &str) {
        self.text.push_str(output);
        if !output.is_empty() && !output.ends_with('\n') {
            self.text.push('\n');
        }
    }

    /// The group: a timed header, the lines, the end; inner groups print plain.
    pub(crate) fn format_group(&self, title: &str, took: Duration) -> String {
        let body: String = (self.text.lines())
            .filter(|line| *line != END_GROUP)
            .map(|line| line.strip_prefix("::group::").unwrap_or(line))
            .flat_map(|line| [line, "\n"])
            .collect();
        format!(
            "::group::{title} ({:.1}s)\n{body}{END_GROUP}\n",
            took.as_secs_f64()
        )
    }
}

#[cfg(test)]
mod tests;
