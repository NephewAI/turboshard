//! A shard's facts to render a template against.

use bolero_generator::TypeGenerator;

use crate::context::{RunContext, ShardIndex, TemplateContext, Vars};
use crate::names::{JobGroup, PoolName};
use crate::profile::ShardProfile;

/// A shard's facts, to render against.
#[derive(Debug, TypeGenerator)]
pub(super) struct Shard {
    pub(super) run: RunContext,
    pub(super) vars: Vars,
    pub(super) group: JobGroup,
    pub(super) pool: PoolName,
    pub(super) index: ShardIndex,
    pub(super) profile: ShardProfile,
}

impl Shard {
    pub(super) fn context(&self) -> TemplateContext<'_> {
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
