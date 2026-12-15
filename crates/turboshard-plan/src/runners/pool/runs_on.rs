//! The `runs-on` types: as the user writes it for a pool and as it renders for
//! a matrix entry.

use std::fmt;

use bolero_generator::{TypeGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::error::PlanError;
use crate::names::{Label, Rendered};
use crate::shards::context::TemplateContext;
use crate::shards::template::ShardTemplate;

/// # Runs-On Setting
///
/// The `runs-on` of a pool as the user writes it in the config: one label or
/// template, a list of labels, or a runner group with labels.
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
#[serde(untagged)]
pub enum RunsOn {
    /// One label, or a template that the planner fills in for each shard.
    Label(ShardTemplate),
    /// Several labels that a runner must carry.
    Labels(#[generator(produce::<Vec<_>>().with().len(0usize..=2))] Vec<Label>),
    /// A runner group and the labels that a runner in it carries.
    Group(RunsOnGroup),
}

impl RunsOn {
    /// Renders the setting for one shard, filling in a label template.
    pub(crate) fn render_shard(
        &self,
        ctx: &TemplateContext<'_>,
    ) -> Result<RenderedRunsOn, PlanError> {
        Ok(match self {
            Self::Label(template) => {
                RenderedRunsOn::Label(template.render_shard(ctx)?)
            }
            Self::Labels(labels) => RenderedRunsOn::Labels(labels.clone()),
            Self::Group(own) => RenderedRunsOn::Group {
                group: own.group.clone(),
                labels: own.labels.clone(),
            },
        })
    }
}

/// # Runs-On Group
///
/// A runner group together with the labels that a runner in the group carries.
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
pub struct RunsOnGroup {
    /// The runner group's name.
    pub group: Label,
    /// The labels that a runner in the group carries. Empty means that any
    /// runner in the group fits.
    #[serde(default)]
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub labels: Vec<Label>,
}

/// # Rendered Runs-On
///
/// A `runs-on` value after template rendering, ready to write into a matrix
/// entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RenderedRunsOn {
    /// One label.
    Label(Rendered),
    /// Several labels.
    Labels(Vec<Label>),
    /// A runner group and the labels within it.
    Group {
        /// The runner group's name.
        group: Label,
        /// The labels that a runner in the group carries.
        labels: Vec<Label>,
    },
}

impl fmt::Display for RenderedRunsOn {
    /// Formats the value as one line: the label, the comma-separated labels, or
    /// the group and its labels.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Label(label) => label.fmt(f),
            Self::Labels(list) => f.write_str(&join_labels(list)),
            Self::Group { group, labels } => {
                write!(f, "{group}: {}", join_labels(labels))
            }
        }
    }
}

/// Joins labels into one comma-separated string.
fn join_labels(labels: &[Label]) -> String {
    let labels: Vec<String> = labels.iter().map(ToString::to_string).collect();
    labels.join(", ")
}
