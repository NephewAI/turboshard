//! Which tasks a run keeps.

use bolero_generator::TypeGenerator;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use turboshard_plan::{SelectRun, SelectSettings, UncacheableRule};

/// Which tasks a run keeps.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(deny_unknown_fields, rename_all = "kebab-case", default)]
pub struct SelectConfig {
    /// Which tasks stay: cache misses, affected ones or all.
    pub run: SelectRun,
    /// With `affected`, the ref to diff against; left out, the PR's base.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[generator(crate::generated_text::generate_optional_text())]
    pub base: Option<String>,
    /// What happens to tasks with `cache: false`.
    pub uncacheable: UncacheableRule,
}

impl Default for SelectConfig {
    fn default() -> Self {
        let SelectSettings { run, uncacheable } = SelectSettings::default();
        Self {
            run,
            base: None,
            uncacheable,
        }
    }
}

impl From<&SelectConfig> for SelectSettings {
    fn from(config: &SelectConfig) -> Self {
        Self {
            run: config.run,
            uncacheable: config.uncacheable,
        }
    }
}
