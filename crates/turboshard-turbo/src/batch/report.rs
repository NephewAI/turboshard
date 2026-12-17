//! The entries of a tool's report and the formats that read them.

use std::fmt;

use bolero_generator::TypeGenerator;
use turboshard_plan::{BatchFailOn, BatchFormat};

use super::checkstyle::CheckstyleReport;

/// How serious a report entry is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(crate) enum ReportSeverity {
    /// A finding that fails the member.
    Error,
    /// A finding that is shown and does not fail the member.
    Warning,
    /// A note that is shown and does not fail the member.
    Info,
}

impl ReportSeverity {
    /// Returns whether an entry of this severity fails its member when
    /// `fail_on` is the least serious failing level.
    pub(crate) fn is_failure(self, fail_on: BatchFailOn) -> bool {
        match self {
            Self::Error => true,
            Self::Warning => fail_on == BatchFailOn::Warning,
            Self::Info => false,
        }
    }
}

impl fmt::Display for ReportSeverity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Error => "error",
            Self::Warning => "warning",
            Self::Info => "info",
        })
    }
}

impl TryFrom<&str> for ReportSeverity {
    type Error = ();

    fn try_from(text: &str) -> Result<Self, ()> {
        match text {
            "warning" => Ok(Self::Warning),
            "info" | "ignore" => Ok(Self::Info),
            "error" => Ok(Self::Error),
            _ => Err(()),
        }
    }
}

/// One finding of a tool's report, in the shape every format reads into.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub(crate) struct ReportEntry {
    /// The file the finding is in, as the tool wrote it.
    pub(crate) path: String,
    /// The line, from 1, or 0 when the tool gave none.
    pub(crate) line: u32,
    /// The column, from 1, or 0 when the tool gave none.
    pub(crate) column: u32,
    /// How serious the finding is.
    pub(crate) severity: ReportSeverity,
    /// What the tool said.
    pub(crate) message: String,
    /// The rule that made the finding, if the tool named one.
    pub(crate) rule: Option<String>,
}

impl fmt::Display for ReportEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            path,
            line,
            column,
            severity,
            message,
            rule,
        } = self;
        write!(f, "{path}:{line}:{column} {severity} {message}")?;
        rule.iter().try_for_each(|rule| write!(f, " ({rule})"))
    }
}

/// The error for a report that cannot be read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub(crate) enum ReportError {
    /// The text is not well-formed in the format.
    #[error("the report is malformed: {0}")]
    Malformed(String),
    /// The text parsed but is not a report of the format.
    #[error("the text is not a report of the format")]
    NotAReport,
}

/// A report format: how to read a tool's output into entries.
pub(crate) trait ReportReader {
    /// Gives the format's name, as the config writes it.
    fn name_format(&self) -> &'static str;

    /// Reads every entry of `text`.
    fn read_entries(&self, text: &str)
    -> Result<Vec<ReportEntry>, ReportError>;
}

/// Gives the reader of `format`.
pub(crate) fn select_report_reader(
    format: BatchFormat,
) -> &'static dyn ReportReader {
    match format {
        BatchFormat::Checkstyle => &CheckstyleReport,
    }
}
