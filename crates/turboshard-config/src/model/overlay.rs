//! The `env:<name>` overlay definitions: extra environment variables for tagged
//! tasks.

use std::collections::BTreeMap;

use bolero_generator::{TypeGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use turboshard_plan::{
    EnvVar, InputText, PlanError, ShardTemplate, TaskKey, TemplateContext,
};

/// # Overlay Exclusions
///
/// The task ids an overlay skips, either written as a list or as a template
/// that renders to a list.
#[derive(
    Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TypeGenerator,
)]
#[serde(untagged)]
pub enum OverlayExcept {
    /// A literal list of task ids.
    Ids(#[generator(produce::<Vec<_>>().with().len(0usize..=2))] Vec<TaskKey>),
    /// A template that renders to space-separated task ids, filled from the
    /// `vars` input.
    Template(ShardTemplate),
}

/// # Task Environment Overlay
///
/// Extra environment variables for the tasks tagged with the overlay's name.
#[derive(
    Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TypeGenerator,
)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct TaskOverlay {
    /// A template that must render to something other than empty or `false` for
    /// the overlay to apply; `None` means it always applies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<ShardTemplate>,
    /// The task ids the overlay skips; empty means it skips none.
    #[serde(default)]
    pub except: OverlayExcept,
    /// The variables the overlay sets, as templates; each must appear in the
    /// task's `passThroughEnv` in turbo.
    #[serde(default)]
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
    pub set: BTreeMap<EnvVar, ShardTemplate>,
}

impl Default for OverlayExcept {
    fn default() -> Self {
        Self::Ids(Vec::new())
    }
}

impl OverlayExcept {
    /// Returns the task ids, either as listed or as a template's rendering
    /// split on whitespace.
    pub(crate) fn collect_task_ids(
        &self,
        context: &TemplateContext<'_>,
    ) -> Result<Vec<TaskKey>, PlanError> {
        match self {
            Self::Ids(ids) => Ok(ids.clone()),
            Self::Template(template) => {
                Self::split_rendering(template, context)
            }
        }
    }

    /// Renders the template and parses each word as a task id, failing on the
    /// first bad word.
    fn split_rendering(
        template: &ShardTemplate,
        context: &TemplateContext<'_>,
    ) -> Result<Vec<TaskKey>, PlanError> {
        let rendered = template.render_shard(context)?;
        rendered
            .0
            .split_whitespace()
            .map(|word| {
                word.parse().map_err(|_| PlanError::BadTaskId {
                    template: InputText(template.to_string()),
                    word: InputText::from(word),
                })
            })
            .collect()
    }
}

impl TaskOverlay {
    /// # Overlay Templates
    ///
    /// Lists every template the overlay holds: its condition, its exclusions
    /// and its variable values.
    pub fn shard_templates(&self) -> impl Iterator<Item = &ShardTemplate> {
        let except = match &self.except {
            OverlayExcept::Template(template) => Some(template),
            OverlayExcept::Ids(_) => None,
        };
        self.when.iter().chain(except).chain(self.set.values())
    }
}
