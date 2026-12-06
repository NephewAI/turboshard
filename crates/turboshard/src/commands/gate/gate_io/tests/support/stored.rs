//! One shard of a stored plan, and what it stored.

use bolero_generator::TypeGenerator;
use std::collections::BTreeMap;

use turboshard_plan::{
    Label, MatrixEntry, PoolName, Rendered, RenderedRunsOn, ShardName,
};

use crate::commands::tests::support::entry::build_matrix_entry;
use turboshard_turbo::cache::FailedRecord;

/// How a shard's `runs-on` is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(crate) enum RunsOnShape {
    /// One label.
    Label,
    /// Several labels.
    Labels,
    /// A group and labels.
    Group,
}

/// One shard of a stored plan, and what it stored.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct StoredPlanFixture {
    /// Its pool.
    pub(crate) pool: PoolName,
    /// How it asked for a runner.
    pub(crate) runs: RunsOnShape,
    /// Its failed list, when it stored one.
    pub(crate) list: Option<Vec<FailedRecord>>,
}

impl StoredPlanFixture {
    /// The shard of the plan, named by its place.
    pub(crate) fn planned_shard_at(&self, at: usize) -> MatrixEntry {
        let label = |text: &str| Label::from(text);
        let runs_on = match self.runs {
            RunsOnShape::Label => {
                RenderedRunsOn::Label(Rendered::from("ubuntu"))
            }
            RunsOnShape::Labels => {
                RenderedRunsOn::Labels(vec![label("a"), label("b")])
            }
            RunsOnShape::Group => RenderedRunsOn::Group {
                group: label("g"),
                labels: vec![label("c")],
            },
        };
        MatrixEntry {
            name: ShardName::from(format!("s{at}")),
            pool: self.pool.clone(),
            runs_on,
            ..build_matrix_entry(Vec::new(), BTreeMap::new())
        }
    }
}
