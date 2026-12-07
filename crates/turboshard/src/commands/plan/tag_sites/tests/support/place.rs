//! The position a layout gives a tag and the position a report gives it.

use crate::commands::plan::tag_sites::RefusedTagError;
use crate::diagnostic_report::DiagnosticReport;
use turboshard_setups::protocol::{SourceColumn, SourceLine};

/// Where the layout put the tag, and where a report says it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in super::super) struct TagPlace {
    /// The path of the file, relative to the checkout.
    pub(in super::super) file: String,
    /// The line number of the tag.
    pub(in super::super) line: SourceLine,
    /// The column number of the tag.
    pub(in super::super) column: SourceColumn,
}

impl TagPlace {
    /// Gives the place where the problem's report puts its tag, if it puts it
    /// anywhere.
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

    /// Gives the file and line, as a report's snippet header starts.
    pub(in super::super) fn to_header(&self) -> String {
        format!("{}:{}:", self.file, self.line)
    }
}
