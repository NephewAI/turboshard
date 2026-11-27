//! Picking names and values out of what a run produced.

use std::collections::BTreeSet;

use turboshard_plan::CapName;

use crate::readiness::Exports;

/// Lookups over capability names and exports.
pub(in super::super) struct Pick;

impl Pick {
    /// Capability names as a set.
    pub(in super::super) fn caps(names: &[&str]) -> BTreeSet<CapName> {
        names.iter().map(|n| CapName::from(*n)).collect()
    }

    /// The value an export set has for a variable.
    pub(in super::super) fn env_of(
        exports: &Exports,
        name: &str,
    ) -> Option<String> {
        let found = exports.env.iter().find(|(k, _)| k.0 == name);
        found.map(|(_, v)| v.to_string())
    }
}
