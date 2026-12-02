//! Matrices under a limit of the test's own.

use crate::matrix_entry::GroupMatrices;
use crate::names::JobGroup;
use crate::plan_error::PlanError;
use crate::shard_plan::{MatrixBytes, ShardPlan};

impl ShardPlan {
    /// One matrix per group, dropping hashes from any over the limit.
    pub(in super::super) fn matrices_within(
        &self,
        limit: MatrixBytes,
    ) -> Result<GroupMatrices, PlanError> {
        let groups = self.groups.keys();
        Self::fit_matrices(&self.shards, groups, limit, JobGroup::clone)
    }
}
