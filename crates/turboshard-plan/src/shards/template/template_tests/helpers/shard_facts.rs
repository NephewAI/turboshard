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
pub(crate) struct ShardFacts {
    pub(crate) run: RunContext,
    pub(crate) vars: TemplateVars,
    pub(crate) group: JobGroup,
    pub(crate) pool: PoolName,
    pub(crate) index: ShardIndex,
    pub(crate) profile: ShardProfile,
    pub(crate) needs: BTreeSet<CapName>,
    pub(crate) has: Vec<CapName>,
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
