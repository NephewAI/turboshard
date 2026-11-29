//! Which tasks a run keeps.

use bolero_generator::TypeGenerator;
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};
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
pub struct Select {
    /// Which tasks stay: cache misses, affected ones or all.
    pub run: SelectRun,
    /// With `affected`, the ref to diff against; empty is the PR's base.
    #[serde(deserialize_with = "non_empty")]
    #[generator(crate::config::generate_optional_text())]
    pub base: Option<String>,
    /// What happens to tasks with `cache: false`.
    pub uncacheable: UncacheableRule,
}

/// What reading `base` gives.
type Parsed<'de, D> = Result<Option<String>, <D as Deserializer<'de>>::Error>;

/// A base ref, or nothing when it is empty.
fn non_empty<'de, D: Deserializer<'de>>(de: D) -> Parsed<'de, D> {
    let base = Option::<String>::deserialize(de)?;
    Ok(base.filter(|base| !base.is_empty()))
}

impl Default for Select {
    fn default() -> Self {
        let SelectSettings { run, uncacheable } = SelectSettings::default();
        Self {
            run,
            base: None,
            uncacheable,
        }
    }
}

impl Select {
    /// The planner's selection.
    #[must_use]
    pub fn selection(&self) -> SelectSettings {
        SelectSettings {
            run: self.run,
            uncacheable: self.uncacheable,
        }
    }
}
