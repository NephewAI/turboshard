//! This module holds the output that a setup holds back and prints as one group
//! when it finishes.

use std::time::Duration;

/// The line that closes a group of log lines.
const END_GROUP: &str = "::endgroup::";

/// The text that a setup has printed so far.
#[derive(Debug, Default)]
pub(crate) struct RunLog {
    /// Everything printed, in order.
    text: String,
}

impl RunLog {
    /// Adds a line of the runner's own.
    pub(crate) fn push_note(&mut self, line: &str) {
        self.text.push_str(line);
        self.text.push('\n');
    }

    /// Adds the output of a step as the step printed it, ending it with a line
    /// break.
    pub(crate) fn push_raw_output(&mut self, output: &str) {
        self.text.push_str(output);
        if !output.is_empty() && !output.ends_with('\n') {
            self.text.push('\n');
        }
    }

    /// Adds everything that another log printed, in order.
    pub(crate) fn push_log(&mut self, other: &Self) {
        self.push_raw_output(&other.text);
    }

    /// Formats the group as a timed header, the lines and the end line. Groups
    /// inside the text print as plain lines.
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
mod log_tests;
