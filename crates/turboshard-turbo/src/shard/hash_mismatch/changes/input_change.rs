//! How an input file differs between the commit and the shard's disk.

use std::collections::BTreeMap;
use std::fmt;

use bolero_generator::TypeGenerator;
use turboshard_plan::ShortHash;

use super::difference::{Difference, Held};
use crate::shard::InputPath;

/// # Input File Change
///
/// How one input file of a task differs between a clean checkout of the
/// commit, which is what the plan's shared walk hashed, and the files that
/// turbo hashed in the shard.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, TypeGenerator)]
pub enum InputChange {
    /// The file is in both and its hash differs.
    Changed {
        /// The file's path from the repository root.
        path: String,
        /// The hash in the clean checkout of the commit.
        plan: ShortHash,
        /// The hash of the file on the shard's disk.
        shard: ShortHash,
    },
    /// The commit has the file but the shard's disk does not.
    Missing {
        /// The file's path from the repository root.
        path: String,
        /// The hash in the clean checkout of the commit.
        plan: ShortHash,
    },
    /// The shard's disk has the file but the commit does not.
    Extra {
        /// The file's path from the repository root.
        path: String,
        /// The hash of the file on the shard's disk.
        shard: ShortHash,
    },
}

impl InputChange {
    /// # List Input Changes
    ///
    /// Lists the files whose hash differs between `plan` and `shard`, or that
    /// only one holds, ordered by path. Both maps are path to full hash, with
    /// paths relative to the package at `directory`; the changes name them
    /// from the repository root.
    #[must_use]
    pub fn list_changes(
        directory: &str,
        plan: &BTreeMap<InputPath, String>,
        shard: &BTreeMap<InputPath, String>,
    ) -> Vec<Self> {
        let short = |hash: &String| ShortHash::from_full_hash(hash);
        Difference::list_differences(plan, shard)
            .into_iter()
            .map(|difference| {
                let path = difference.key.locate_in(directory);
                match difference.held {
                    Held::Differs(left, right) => Self::Changed {
                        path,
                        plan: short(left),
                        shard: short(right),
                    },
                    Held::PlanOnly(left) => Self::Missing {
                        path,
                        plan: short(left),
                    },
                    Held::ShardOnly(right) => Self::Extra {
                        path,
                        shard: short(right),
                    },
                }
            })
            .collect()
    }
}

impl fmt::Display for InputChange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Changed { path, plan, shard } => {
                write!(f, "changed  {path}  plan {plan}  shard {shard}")
            }
            Self::Missing { path, plan } => write!(
                f,
                "missing  {path}  plan {plan}  (in the commit, not on this \
                 shard's disk)"
            ),
            Self::Extra { path, shard } => write!(
                f,
                "extra    {path}  shard {shard}  (on this shard's disk, not in \
                 the commit)"
            ),
        }
    }
}
