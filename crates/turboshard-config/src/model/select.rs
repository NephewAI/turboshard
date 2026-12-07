//! The `select` section of the config, which chooses the tasks a run keeps.

use bolero_generator::TypeGenerator;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use turboshard_plan::{SelectRun, SelectSettings, UncacheableRule};

/// # Task Selection Settings
///
/// The settings that choose which planned tasks a run keeps.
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
    /// Which tasks stay in the run: cache misses, affected tasks or all tasks.
    pub run: SelectRun,
    /// With `affected`, the git ref to diff against; `None` means the pull
    /// request's base.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[generator(crate::generated_text::generate_optional_text())]
    pub base: Option<String>,
    /// What happens to tasks that set `cache: false`.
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
