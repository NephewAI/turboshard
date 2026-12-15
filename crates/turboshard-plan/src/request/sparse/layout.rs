//! The [`WorkspaceLayout`] type: the packages of a repository, as turbo reads
//! them.

use std::collections::{BTreeMap, BTreeSet};

use bolero_generator::{TypeGenerator, produce};

use super::pattern::SparsePattern;
use crate::names::PackageName;
use crate::tasks::input::TaskKey;

/// # Workspace Layout
///
/// What turbo knows about the repository's packages that a sparse checkout
/// needs: where each package lives, what it depends on, and the files outside
/// its package that each task reads.
#[derive(Debug, Clone, Default, PartialEq, Eq, TypeGenerator)]
pub struct WorkspaceLayout {
    /// The directory of each package, relative to the repository root; the root
    /// package maps to an empty string.
    #[generator(
        produce::<BTreeMap<_, _>>()
            .with()
            .values(produce::<String>().with().chars('a'..='c').len(0usize..=2))
            .len(0usize..=3)
    )]
    pub dirs: BTreeMap<PackageName, String>,
    /// The workspace packages that each package depends on directly.
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=3))]
    pub deps: BTreeMap<PackageName, Vec<PackageName>>,
    /// The patterns for the files that each task's `inputs` name outside its
    /// package, such as the ones `$TURBO_ROOT$` points at.
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=3))]
    pub reads: BTreeMap<TaskKey, Vec<SparsePattern>>,
}

impl WorkspaceLayout {
    /// Lists the packages that the roots are, with every workspace package they
    /// depend on, directly or not.
    pub(super) fn list_package_closure<'a>(
        &'a self,
        roots: impl Iterator<Item = &'a PackageName>,
    ) -> BTreeSet<&'a PackageName> {
        let mut seen = BTreeSet::new();
        let mut work: Vec<&PackageName> = roots.collect();
        while let Some(next) = work.pop() {
            if seen.insert(next) {
                work.extend(self.deps.get(next).into_iter().flatten());
            }
        }
        seen
    }

    /// Returns the pattern for a package's directory, or `None` when the
    /// package is unknown or is the root, whose directory is the whole
    /// repository.
    pub(super) fn build_dir_pattern(
        &self,
        package: &PackageName,
    ) -> Option<String> {
        let dir = self.dirs.get(package).filter(|dir| !dir.is_empty())?;
        let escaped = dir.chars().flat_map(|each| {
            let marked = matches!(each, '\\' | '*' | '?' | '[');
            marked.then_some('\\').into_iter().chain([each])
        });
        Some(format!("/{}/", escaped.collect::<String>()))
    }
}
