//! Broken configs whose messages are documented samples.

use super::CaseError;
use crate::{LoadedConfig, SourceText};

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

    /// The report the user reads: the error, then its suggestion.
    pub(crate) fn render_report(self) -> Result<String, CaseError> {
        let text = SourceText::from(self.config_yaml());
        let loaded = LoadedConfig::parse_config_text(
            &".github/turboshard.yml".into(),
            text,
        );
        let error = loaded.err().ok_or(CaseError::Missing)?;
        let advice = error.suggested_fix().map_or_else(String::new, |advice| {
            format!("\n\nSuggestion: {advice}")
        });
        Ok(format!("{error}{advice}\n"))
    }
}
