//! The components of a task hash that differ between the plan and the shard.

use turboshard_plan::{MatrixTask, TaskHashParts};

use super::changes::{
    DependencyChange, EnvChange, HashPart, InputChange, PartChange,
};
use super::lookup::HashLookup;
use crate::shard::SummaryTask;

/// # Hash Component Cause
///
/// One component of turbo's task hash that differs between the plan and the
/// shard, ordered as the variants are declared.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum HashCause {
    /// A component that is one hash differs.
    Part(PartChange),
    /// Dependency tasks have a different hash, so this task inherits the
    /// difference.
    Dependencies(Vec<DependencyChange>),
    /// Input files differ between the commit and the shard's disk.
    Inputs(Vec<InputChange>),
    /// The plan's input files could not be redone in the shard, so they were
    /// not compared. The text is the reason.
    InputsUnreadable(String),
    /// Hashed environment variables have a different value hash.
    Env(Vec<EnvChange>),
}

impl HashCause {
    /// # List Task Causes
    ///
    /// Lists the components of `task` that differ from `shard`'s, except the
    /// input files, which the shard has to walk again to compare. A task whose
    /// plan or summary has no components has only the dependency cause to find.
    pub(super) fn list_task_causes(
        task: &MatrixTask,
        shard: &SummaryTask,
        lookup: &HashLookup<'_>,
    ) -> Vec<Self> {
        let deps = lookup.list_dependency_changes(shard);
        let dependencies =
            (!deps.is_empty()).then_some(Self::Dependencies(deps));
        let parts = task
            .parts
            .as_ref()
            .zip(shard.hashing.hash_parts.as_ref())
            .map(|(plan, turbo)| {
                Self::list_part_causes(
                    plan,
                    &turbo.to_plan_parts(),
                    &shard.hashing.definition,
                )
            });
        parts.into_iter().flatten().chain(dependencies).collect()
    }

    /// Lists the components of the two sets of parts that differ.
    fn list_part_causes(
        plan: &TaskHashParts,
        shard: &TaskHashParts,
        resolved: &str,
    ) -> Vec<Self> {
        let hashes = [
            (HashPart::Global, Some(&plan.global), Some(&shard.global)),
            (
                HashPart::ExternalDependencies,
                plan.external.as_ref(),
                shard.external.as_ref(),
            ),
            (
                HashPart::Definition,
                Some(&plan.definition),
                Some(&shard.definition),
            ),
        ];
        let parts = hashes
            .into_iter()
            .filter(|(_, left, right)| left != right)
            .map(|(part, left, right)| {
                Self::Part(PartChange {
                    part,
                    plan: left.cloned(),
                    shard: right.cloned(),
                    resolved: (part == HashPart::Definition)
                        .then(|| resolved.to_owned()),
                })
            });
        let env = EnvChange::list_changes(&plan.env, &shard.env);
        let env = (!env.is_empty()).then_some(Self::Env(env));
        parts.chain(env).collect()
    }

    /// # Input Changes Cause
    ///
    /// Returns the cause that `changes` make, or `None` when there are none.
    #[must_use]
    pub fn from_input_changes(changes: Vec<InputChange>) -> Option<Self> {
        (!changes.is_empty()).then_some(Self::Inputs(changes))
    }

    /// Reports whether the task only inherits its difference from others.
    pub(super) fn is_inherited(&self) -> bool {
        matches!(self, Self::Dependencies(_))
    }
}
