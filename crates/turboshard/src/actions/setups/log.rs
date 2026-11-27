//! A setup's held-back output, printed as one group when it finishes.

use std::time::Duration;

use crate::actions::protocol::WorkflowCommand;

/// The text a setup printed so far.
#[derive(Debug, Default)]
pub(crate) struct Log {
    /// Everything, in order.
    text: String,
}

impl Log {
    /// Adds a line of our own.
    pub(crate) fn note(&mut self, line: &str) {
        self.text.push_str(line);
        self.text.push('\n');
    }

    /// Adds output as a step printed it.
    pub(crate) fn raw(&mut self, output: &str) {
        self.text.push_str(output);
        if !output.is_empty() && !output.ends_with('\n') {
            self.text.push('\n');
        }
    }

    /// The group: a header with the time, the lines, the end; a step's own groups print as plain lines.
    pub(crate) fn group(&self, title: &str, took: Duration) -> String {
        let mut out =
            format!("::group::{title} ({:.1}s)\n", took.as_secs_f64());
        for line in self.text.lines() {
            match line.parse::<WorkflowCommand>() {
                Ok(WorkflowCommand::Group(inner)) => {
                    out.push_str(inner.as_ref());
                    out.push('\n');
                }
                Ok(WorkflowCommand::EndGroup) => {}
                _ => {
                    out.push_str(line);
                    out.push('\n');
                }
            }
        }
        out.push_str("::endgroup::\n");
        out
    }
}
