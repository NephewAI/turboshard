//! How a hashed environment variable differs between the plan job and the
//! shard.

use std::collections::BTreeMap;
use std::fmt;

use bolero_generator::TypeGenerator;
use turboshard_plan::{EnvVar, ShortHash};

use super::difference::{Difference, Held};

/// # Environment Variable Change
///
/// How one hashed environment variable of a task differs between the plan job
/// and the shard. It names the variable and never holds a value.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, TypeGenerator)]
pub enum EnvChange {
    /// Both hash the variable, with different values.
    Differs(EnvVar),
    /// Only the plan job hashes the variable.
    PlanOnly(EnvVar),
    /// Only the shard hashes the variable.
    ShardOnly(EnvVar),
}

impl EnvChange {
    /// # List Environment Changes
    ///
    /// Lists the variables whose value hash differs between `plan` and
    /// `shard`, or that only one hashes, ordered by name.
    #[must_use]
    pub fn list_changes(
        plan: &BTreeMap<EnvVar, ShortHash>,
        shard: &BTreeMap<EnvVar, ShortHash>,
    ) -> Vec<Self> {
        Difference::list_differences(plan, shard)
            .into_iter()
            .map(|difference| {
                let name = difference.key.clone();
                match difference.held {
                    Held::Differs(..) => Self::Differs(name),
                    Held::PlanOnly(_) => Self::PlanOnly(name),
                    Held::ShardOnly(_) => Self::ShardOnly(name),
                }
            })
            .collect()
    }
}

impl fmt::Display for EnvChange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Differs(name) => write!(f, "{name}  value differs"),
            Self::PlanOnly(name) => {
                write!(f, "{name}  set in the plan job only")
            }
            Self::ShardOnly(name) => {
                write!(f, "{name}  set in this shard only")
            }
        }
    }
}
