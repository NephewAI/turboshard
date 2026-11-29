//! One shard of a stored plan, and what it stored.

use bolero_generator::TypeGenerator;
use turboshard_plan::{Label, PoolName, Rendered, RenderedRunsOn, ShardName};

use super::Runs;
use crate::commands::gate::PlannedShard;
use turboshard_turbo::cache::FailedList;

/// One shard of a stored plan, and what it stored.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct Stored {
    /// Its pool.
    pub(crate) pool: PoolName,
    /// How it asked for a runner.
    pub(crate) runs: Runs,
    /// Its failed list, when it stored one.
    pub(crate) list: Option<FailedList>,
}

impl Stored {
    /// The shard of the plan, named by its place.
    pub(crate) fn planned(&self, at: usize) -> PlannedShard {
        let label = |text: &str| Label::from(text);
        let runs_on = match self.runs {
            Runs::Label => RenderedRunsOn::Label(Rendered::from("ubuntu")),
            Runs::Labels => {
                RenderedRunsOn::Labels(vec![label("a"), label("b")])
            }
            Runs::Group => RenderedRunsOn::Group {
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
