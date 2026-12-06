//! Broken configs whose messages are documented samples.

use miette::{Diagnostic, GraphicalReportHandler, GraphicalTheme};

use super::CaseError;
use crate::LoadedConfig;

mod sample_bodies;

pub use sample_bodies::SampleCase;

/// The head of every sample: the version and the tasks.
const HEAD: &str = "version: 1\nturbo: { tasks: [build] }\n";

/// A pool that is fine.
pub(super) const VALID_POOL: &str = "pools:\n  a: { runs-on: x }\n";

impl SampleCase {
    /// The config text.
    pub(crate) fn config_yaml(self) -> String {
        let head = match self {
            Self::WrongVersion => HEAD.replace("version: 1", "version: 2"),
            Self::NoTasks => HEAD.replace("[build]", "[]"),
            Self::NoVersion => HEAD.replace("version: 1\n", ""),
            _ => HEAD.to_owned(),
        };
        let body = self.sample_body();
        let pool = if body.contains("pools:") {
            ""
        } else {
            VALID_POOL
        };
        format!("{head}{body}{pool}")
    }

    /// The report the user reads, drawn in plain text.
    pub(crate) fn render_report(self) -> Result<String, CaseError> {
        let loaded = LoadedConfig::parse_config_text(
            ".github/turboshard.yml",
            &self.config_yaml(),
        );
        let error = loaded.err().ok_or(CaseError::Missing)?;
        let diagnostic: &dyn Diagnostic = &error;
        let mut report = String::new();
        GraphicalReportHandler::new_themed(GraphicalTheme::unicode_nocolor())
            .with_width(100)
            .render_report(&mut report, diagnostic)?;
        Ok(report)
    }
}
