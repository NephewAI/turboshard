//! The sparse-checkout rules from the config and the workspace layout from
//! turbo, which together give each shard the paths its job checks out.

mod layout;
mod pattern;
mod share;

use std::collections::{BTreeMap, BTreeSet};

use bolero_generator::{TypeGenerator, produce};
use indexmap::IndexSet;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::names::PackageName;
use crate::rules::failure::RateKey;
use crate::tasks::input::TaskKey;

pub use layout::WorkspaceLayout;
pub use pattern::{SparsePattern, SparsePatternError};
pub use share::{PackageShare, PackageShareError};

/// # Sparse Checkout Rules
///
/// The config's `sparse-checkout`, which gives each shard a checkout of only
/// what its tasks read. Without it every shard checks out the repository.
///
/// # Examples
///
/// ```
/// use turboshard_plan::SparseCheckout;
///
/// let text = r#"{
///     "base": ["/package.json"],
///     "extra": {"packages": {"web": ["/fixtures/"]}}
/// }"#;
/// let rules: SparseCheckout = serde_json::from_str(text).unwrap();
/// assert_eq!(rules.base.len(), 1);
/// ```
#[derive(
    Debug,
    Clone,
    Default,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct SparseCheckout {
    /// The patterns every shard checks out, for the files that every task may
    /// read, such as the manifests, the lockfile and the `turbo.json` files.
    #[serde(default)]
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))]
    pub base: Vec<SparsePattern>,
    /// The patterns to add for tasks that read files they do not declare.
    #[serde(default)]
    pub extra: SparseExtra,
    /// The largest share of the workspace's packages that a shard's set may
    /// cover, in percent. A shard over it checks out everything. It defaults
    /// to 50.
    #[serde(default)]
    pub max_share: PackageShare,
}

/// # Extra Sparse Patterns
///
/// Patterns that a shard adds when it holds a task with a given name or id, or
/// a task of a given package.
#[derive(
    Debug,
    Clone,
    Default,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct SparseExtra {
    /// The patterns of each task, keyed by task name or `package#task` id.
    #[serde(default)]
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
    pub tasks: BTreeMap<RateKey, Vec<SparsePattern>>,
    /// The patterns of each package, keyed by package name.
    #[serde(default)]
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
    pub packages: BTreeMap<PackageName, Vec<SparsePattern>>,
}

impl SparseCheckout {
    /// # Sparse Checkout Patterns
    ///
    /// Lists the patterns a job that runs these tasks checks out, without
    /// repeats: the base, the directory of each task's package and of every
    /// workspace package it depends on, the files the tasks read outside their
    /// packages, and the extras. `None` means the job needs the whole
    /// repository, as when a task belongs to the root package, to a package
    /// the layout does not place, or when the packages reach more than
    /// `max-share` of the workspace. Package directories that fill a parent
    /// directory collapse into the parent's pattern.
    #[must_use]
    pub fn list_patterns(
        &self,
        workspace: &WorkspaceLayout,
        tasks: &BTreeSet<&TaskKey>,
    ) -> Option<IndexSet<String>> {
        let packages =
            workspace.list_package_closure(tasks.iter().map(|id| &id.package));
        let beyond_share = self
            .max_share
            .is_exceeded_by(packages.len(), workspace.count_placed());
        let dirs = workspace.list_dir_patterns(&packages);
        let reads = tasks
            .iter()
            .flat_map(|id| list_texts(workspace.reads.get(*id)));
        let extras = self.extra.list_patterns(tasks, &packages);
        let base = self.base.iter().map(SparsePattern::as_str);
        dirs.filter(|_| !beyond_share).map(|dirs| {
            let own = reads.chain(extras).map(str::to_owned);
            base.map(str::to_owned).chain(dirs).chain(own).collect()
        })
    }
}

impl SparseExtra {
    /// Lists the extras of the tasks, by id and by name, and of the packages.
    fn list_patterns<'a>(
        &'a self,
        tasks: &'a BTreeSet<&TaskKey>,
        packages: &'a BTreeSet<&PackageName>,
    ) -> impl Iterator<Item = &'a str> {
        let by_task = tasks.iter().flat_map(|id| {
            let named = self.tasks.get(&RateKey::Task(id.task.clone()));
            let exact = self.tasks.get(&RateKey::Id((*id).clone()));
            list_texts(named).chain(list_texts(exact))
        });
        let by_package = packages
            .iter()
            .flat_map(|package| list_texts(self.packages.get(*package)));
        by_task.chain(by_package)
    }
}

/// Lists the text of each pattern in an optional list.
fn list_texts(
    found: Option<&Vec<SparsePattern>>,
) -> impl Iterator<Item = &str> {
    found.into_iter().flatten().map(SparsePattern::as_str)
}

#[cfg(test)]
mod sparse_tests;
