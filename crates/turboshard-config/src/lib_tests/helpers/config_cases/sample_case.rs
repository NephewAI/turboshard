//! The sample builder that renders a broken config and its error report.

use miette::{Diagnostic, GraphicalReportHandler, GraphicalTheme};

use super::CaseError;
use crate::LoadedConfig;

mod sample_bodies;

pub use sample_bodies::SampleCase;

/// The `tasks` line that begins every sample.
const HEAD: &str = "tasks: [build]\n";

/// A valid pool that a sample uses when it does not define pools itself.
pub(crate) const VALID_POOL: &str = "pools:\n  a: { runs-on: x }\n";

impl SampleCase {
    /// Returns the full config text of the sample, with the head and a valid
    /// pool added when needed.
    pub(crate) fn config_yaml(self) -> String {
        let head = match self {
            Self::NoTasks => HEAD.replace("[build]", "[]"),
            Self::MissingTasks => String::new(),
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

    /// Renders the error report that the user reads as plain text without
    /// color.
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
