//! Extra environment for the tasks that ask for it.

use std::collections::BTreeMap;

use bolero_generator::{TypeGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use turboshard_plan::{
    EnvVar, InputText, ShardTemplate, TaskKey, TemplateContext, TemplateError,
};

/// Task ids an overlay skips: listed, or a template that renders to a list.
#[derive(
    Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TypeGenerator,
)]
#[serde(untagged)]
pub enum OverlayExcept {
    /// Task ids.
    Ids(#[generator(produce::<Vec<_>>().with().len(0usize..=2))] Vec<TaskKey>),
    /// Space-separated task ids, filled from the `vars` input.
    Template(ShardTemplate),
}

/// Extra environment for the tasks that ask for it.
#[derive(
    Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TypeGenerator,
)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct TaskOverlay {
    /// Applies when this renders to other than empty or `false`; else always.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<ShardTemplate>,
    /// Task ids the overlay skips.
    #[serde(default)]
    pub except: OverlayExcept,
    /// Variables it sets; each must be in the task's `passThroughEnv`.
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
    /// The task ids: as listed, or a template's rendering split on whitespace.
    pub(crate) fn collect_task_ids(
        &self,
        context: &TemplateContext<'_>,
    ) -> Result<Vec<TaskKey>, TemplateError> {
        match self {
            Self::Ids(ids) => Ok(ids.clone()),
            Self::Template(template) => {
                Self::split_rendering(template, context)
            }
        }
    }

    /// A rendered template's words, each a task id or an error.
    fn split_rendering(
        template: &ShardTemplate,
        context: &TemplateContext<'_>,
    ) -> Result<Vec<TaskKey>, TemplateError> {
        let rendered = template.render_shard(context)?;
        rendered
            .0
            .split_whitespace()
            .map(|word| {
                word.parse().map_err(|_| TemplateError::BadTaskId {
                    template: InputText(template.to_string()),
                    word: InputText::from(word),
                })
            })
            .collect()
    }
}

impl TaskOverlay {
    /// Every template the overlay holds.
    pub fn shard_templates(&self) -> impl Iterator<Item = &ShardTemplate> {
        let except = match &self.except {
            OverlayExcept::Template(template) => Some(template),
            OverlayExcept::Ids(_) => None,
        };
        self.when.iter().chain(except).chain(self.set.values())
    }
}
