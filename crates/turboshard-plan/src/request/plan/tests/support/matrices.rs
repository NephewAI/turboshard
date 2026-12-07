//! Matrices under a limit of the test's own.

use crate::error::PlanError;
use crate::names::JobGroup;
use crate::shards::matrix::GroupMatrices;
use crate::shards::plan::{MatrixBytes, ShardPlan};

impl ShardPlan {
    /// One matrix per group, dropping hashes from any over the limit.
    pub(in super::super) fn fit_within(
        &self,
        limit: MatrixBytes,
    ) -> Result<GroupMatrices, PlanError> {
        self.fit_matrices(&self.shards, limit, JobGroup::clone)
    }
}
