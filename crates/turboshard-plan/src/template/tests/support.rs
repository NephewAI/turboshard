//! A shard's facts to render a template against.

use bolero_generator::TypeGenerator;

use crate::context::{RunContext, ShardIndex, TemplateContext, TemplateVars};
use crate::names::{JobGroup, PoolName};
use crate::profile::ShardProfile;

/// A shard's facts, to render against.
#[derive(Debug, TypeGenerator)]
pub(super) struct ShardFacts {
    pub(super) run: RunContext,
    pub(super) vars: TemplateVars,
    pub(super) group: JobGroup,
    pub(super) pool: PoolName,
    pub(super) index: ShardIndex,
    pub(super) profile: ShardProfile,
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
        }
    }
}
