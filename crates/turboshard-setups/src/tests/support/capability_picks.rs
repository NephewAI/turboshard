//! Picking names and values out of what a run produced.

use std::collections::BTreeSet;

use turboshard_plan::CapName;

use crate::SetupExports;

/// Capability names as a set.
pub(in super::super) fn pick_caps(names: &[&str]) -> BTreeSet<CapName> {
    names.iter().map(|n| CapName::from(*n)).collect()
}

/// The value an export set has for a variable.
pub(in super::super) fn pick_env_of(
    exports: &SetupExports,
    name: &str,
) -> Option<String> {
    let found = exports.env.iter().find(|(k, _)| k.0 == name);
    found.map(|(_, v)| v.clone())
}
