//! Matrices under a limit of the test's own.

use crate::error::PlanError;
use crate::matrix::GroupMatrices;
use crate::names::JobGroup;
use crate::plan::{MatrixBytes, ShardPlan};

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
