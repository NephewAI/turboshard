//! A matrix builder that applies a size limit chosen by the test.

use crate::error::PlanError;
use crate::names::JobGroup;
use crate::shards::matrix::GroupMatrices;
use crate::shards::plan::{MatrixBytes, ShardPlan};

impl ShardPlan {
    /// Builds one matrix per group and drops the hashes from any matrix over
    /// the limit.
    pub(in super::super) fn fit_within(
        &self,
        limit: MatrixBytes,
    ) -> Result<GroupMatrices, PlanError> {
        self.fit_matrices(&self.shards, limit, JobGroup::clone)
    }
}
