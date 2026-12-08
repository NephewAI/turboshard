//! Test code that builds one shard of a stored plan and what it stored.

use bolero_generator::TypeGenerator;
use std::collections::BTreeMap;

use turboshard_plan::{
    Label, MatrixEntry, PoolName, Rendered, RenderedRunsOn, ShardName,
};

use crate::commands::commands_tests::command_cases::entry::build_matrix_entry;
use turboshard_turbo::FailedRecord;

/// How the `runs-on` of a shard is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(crate) enum RunsOnShape {
    /// A single label.
    Label,
    /// Several labels.
    Labels,
    /// A runner group and labels.
    Group,
}

/// One shard of a stored plan, and what it stored.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct StoredPlanFixture {
    /// The pool of the shard.
    pub(crate) pool: PoolName,
    /// How the shard asked for a runner.
    pub(crate) runs: RunsOnShape,
    /// The failed list of the shard, when it stored one.
    pub(crate) list: Option<Vec<FailedRecord>>,
}

impl StoredPlanFixture {
    /// Builds the shard of the plan, named by its place.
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
