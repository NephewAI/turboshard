//! Where a layout puts a tag, and where a report says it is.

use crate::commands::plan::command_error::RefusedTagError;
use crate::diagnostic_report::DiagnosticReport;
use turboshard_setups::protocol::{SourceColumn, SourceLine};

/// Where the layout put the tag, and where a report says it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in super::super) struct TagPlace {
    /// The path from the checkout.
    pub(in super::super) file: String,
    /// The line.
    pub(in super::super) line: SourceLine,
    /// The column.
    pub(in super::super) column: SourceColumn,
}

impl TagPlace {
    /// Where the problem's report puts its tag, if it puts it anywhere.
    pub(in super::super) fn of_problem(
        problem: &RefusedTagError,
    ) -> Option<Self> {
        let first = DiagnosticReport(problem)
            .to_annotations()
            .into_iter()
            .next()?;
        Some(Self {
            file: first.file?,
            line: first.line?,
            column: first.col?,
        })
    }

    /// The file and line, as a report's snippet header starts.
    pub(in super::super) fn to_header(&self) -> String {
        format!("{}:{}:", self.file, self.line)
    }
}
