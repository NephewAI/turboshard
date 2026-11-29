//! One shard of a stored plan, and what it stored.

use bolero_generator::TypeGenerator;
use turboshard_plan::{Label, PoolName, Rendered, RenderedRunsOn, ShardName};

use super::RunsOnShape;
use crate::commands::gate::PlannedShard;
use turboshard_turbo::cache::FailedList;

/// One shard of a stored plan, and what it stored.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct StoredPlanFixture {
    /// Its pool.
    pub(crate) pool: PoolName,
    /// How it asked for a runner.
    pub(crate) runs: RunsOnShape,
    /// Its failed list, when it stored one.
    pub(crate) list: Option<FailedList>,
}

impl StoredPlanFixture {
    /// The shard of the plan, named by its place.
    pub(crate) fn planned_shard_at(&self, at: usize) -> PlannedShard {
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
        PlannedShard {
            name: ShardName::from(format!("s{at}")),
            pool: self.pool.clone(),
            runs_on,
        }
    }
}
