//! Which tasks a run keeps.

use bolero_generator::TypeGenerator;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use turboshard_plan::{SelectRun, Selection, Uncacheable};

use crate::config::text::BaseRef;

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
    pub base: Option<BaseRef>,
    /// What happens to tasks with `cache: false`.
    pub uncacheable: Uncacheable,
}

impl Default for Select {
    fn default() -> Self {
        let Selection { run, uncacheable } = Selection::default();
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
    pub fn selection(&self) -> Selection {
        Selection {
            run: self.run,
            uncacheable: self.uncacheable,
        }
    }
}
