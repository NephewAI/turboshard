//! A pool's `runs-on`, as written and as rendered for a matrix entry.

use std::fmt;

use bolero_generator::{TypeGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::names::{Label, Rendered};
use crate::shards::template::ShardTemplate;

/// The `runs-on` of a pool: a label, labels, or a runner group.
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
    /// One label, or a template filled per shard.
    Label(ShardTemplate),
    /// Several labels.
    Labels(#[generator(produce::<Vec<_>>().with().len(0usize..=2))] Vec<Label>),
    /// A runner group and labels within it.
    Group(RunsOnGroup),
}

/// A runner group and the labels a runner in it carries.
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
    /// The group's name.
    pub group: Label,
    /// Labels a runner in the group carries.
    #[serde(default)]
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub labels: Vec<Label>,
}

/// A `runs-on` ready for a matrix entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RenderedRunsOn {
    /// One label.
    Label(Rendered),
    /// Several labels.
    Labels(Vec<Label>),
    /// A runner group and labels.
    Group {
        /// The group's name.
        group: Label,
        /// The labels.
        labels: Vec<Label>,
    },
}

impl fmt::Display for RenderedRunsOn {
    /// Reads as one line: the label, the labels, or the group and its labels.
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

/// Labels, comma-separated.
fn join_labels(labels: &[Label]) -> String {
    let labels: Vec<String> = labels.iter().map(ToString::to_string).collect();
    labels.join(", ")
}
