//! Turbo's components of a task hash, in the form that the plan stores.

use turborepo_types::TaskHashParts as TurboHashParts;
use turboshard_plan::TaskHashParts;

/// The components that turbo recorded for one task's hash.
pub(super) struct TurboParts<'a>(pub(super) &'a TurboHashParts);

impl TurboParts<'_> {
    /// Shortens the components, so the shard's run summary compares equal to
    /// them when nothing differs.
    pub(super) fn to_plan_parts(&self) -> TaskHashParts {
        let TurboHashParts {
            global_hash,
            external_deps_hash,
            definition_hash,
            env,
        } = self.0;
        TaskHashParts::from_full_hashes(
            global_hash,
            external_deps_hash.as_deref(),
            definition_hash,
            env.iter().map(String::as_str),
        )
    }
}
