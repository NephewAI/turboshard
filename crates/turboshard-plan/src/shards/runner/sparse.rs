//! The sparse-checkout patterns of a shard's matrix entry.

use std::collections::BTreeSet;

use itertools::Itertools;

use super::renderer::ShardRenderer;
use crate::runners::pool::{PoolCheckout, RunnerPool};
use crate::tasks::input::TaskKey;

impl ShardRenderer<'_, '_> {
    /// Renders the patterns for the shard's job, one per line, or an empty
    /// string for a full checkout.
    pub(super) fn render_sparse(
        &self,
        runs: &BTreeSet<usize>,
        pool: &RunnerPool,
    ) -> String {
        let request = self.prepared.request;
        let rules = request
            .sparse
            .as_ref()
            .filter(|_| pool.checkout == PoolCheckout::Sparse);
        let patterns = rules.and_then(|rules| {
            rules.list_patterns(
                &request.workspace,
                &self.collect_read_tasks(runs),
            )
        });
        patterns.iter().flatten().join("\n")
    }

    /// Collects the tasks at these positions and every task they wait for,
    /// because turbo hashes a task from the files of all of them.
    fn collect_read_tasks(&self, runs: &BTreeSet<usize>) -> BTreeSet<&TaskKey> {
        let mut seen = BTreeSet::new();
        let mut work: Vec<usize> = runs.iter().copied().collect();
        while let Some(at) = work.pop() {
            if let Some((id, task)) = self.prepared.find_task_at(at)
                && seen.insert(id)
            {
                work.extend(task.deps.iter().map(|dep| dep.0));
            }
        }
        seen
    }
}
