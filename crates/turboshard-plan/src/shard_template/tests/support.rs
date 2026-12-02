//! A shard's facts to render a template against.

use std::collections::BTreeSet;

use bolero_generator::TypeGenerator;

use crate::names::{CapName, JobGroup, PoolName};
use crate::shard_profile::ShardProfile;
use crate::template_context::{
    RunContext, ShardIndex, TemplateContext, TemplateVars,
};

/// A shard's facts, to render against.
#[derive(Debug, TypeGenerator)]
pub(super) struct ShardFacts {
    pub(super) run: RunContext,
    pub(super) vars: TemplateVars,
    pub(super) group: JobGroup,
    pub(super) pool: PoolName,
    pub(super) index: ShardIndex,
    pub(super) profile: ShardProfile,
    pub(super) needs: BTreeSet<CapName>,
    pub(super) has: Vec<CapName>,
}

impl ShardFacts {
    pub(super) fn template_context(&self) -> TemplateContext<'_> {
        TemplateContext {
            run: &self.run,
            vars: &self.vars,
            group: &self.group,
            pool: &self.pool,
            index: self.index,
            profile: &self.profile,
            needs: &self.needs,
            has: &self.has,
        }
    }
}
