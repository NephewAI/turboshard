//! A component of a task's hash that is one hash of its own and differs.

use std::fmt;

use turboshard_plan::ShortHash;

/// # Hash Part
///
/// A component of a task's hash that is one hash of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum HashPart {
    /// The global hash that the task's package folds in.
    Global,
    /// The hash of the package's external dependencies.
    ExternalDependencies,
    /// The hash of the task's resolved definition.
    Definition,
}

impl fmt::Display for HashPart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Global => "global hash",
            Self::ExternalDependencies => "external dependencies hash",
            Self::Definition => "resolved task definition",
        })
    }
}

/// # Hash Part Change
///
/// A component of a task's hash that is one hash of its own and differs
/// between the plan and the shard.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct PartChange {
    /// Which component differs.
    pub part: HashPart,
    /// The plan's hash; `None` when the plan has none.
    pub plan: Option<ShortHash>,
    /// The shard's hash; `None` when the shard has none.
    pub shard: Option<ShortHash>,
    /// The shard's resolved task definition as compact JSON, for a differing
    /// definition; `None` for the other components.
    pub resolved: Option<String>,
}

impl fmt::Display for PartChange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let show = |hash: &Option<ShortHash>| {
            hash.as_ref()
                .map_or_else(|| String::from("none"), ToString::to_string)
        };
        let part = self.part;
        let (plan, shard) = (show(&self.plan), show(&self.shard));
        write!(f, "{part} differs: plan {plan}, shard {shard}")?;
        self.resolved.iter().try_for_each(|text| {
            write!(f, "\n      this shard resolved: {text}")
        })
    }
}
