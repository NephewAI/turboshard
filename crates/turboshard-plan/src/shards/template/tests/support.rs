//! A shard's facts for the template tests to render against.

use std::collections::BTreeSet;

use bolero_generator::TypeGenerator;

use crate::names::{CapName, JobGroup, PoolName};
use crate::runners::profile::ShardProfile;
use crate::shards::context::{
    RunContext, ShardIndex, TemplateContext, TemplateVars,
};

/// A shard's facts, which a template renders against.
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

impl<'a> From<&'a ShardFacts> for TemplateContext<'a> {
    fn from(facts: &'a ShardFacts) -> Self {
        Self {
            run: &facts.run,
            vars: &facts.vars,
            group: &facts.group,
            pool: &facts.pool,
            index: facts.index,
            profile: &facts.profile,
            needs: &facts.needs,
            has: &facts.has,
        }
    }
}
