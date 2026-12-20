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

    /// # Closure Directories
    ///
    /// Lists the directories of `package` and of every workspace package it
    /// depends on, directly or not; a package without a directory is left out.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_plan::{PackageName, WorkspaceLayout};
    ///
    /// let (app, lib) = (PackageName::from("app"), PackageName::from("lib"));
    /// let dirs = [(&app, "apps/app"), (&lib, "libs/lib")];
    /// let layout = WorkspaceLayout {
    ///     dirs: dirs.map(|(name, dir)| (name.clone(), dir.into())).into(),
    ///     deps: [(app.clone(), vec![lib.clone()])].into(),
    ///     ..WorkspaceLayout::default()
    /// };
    /// assert_eq!(layout.list_closure_dirs(&app), ["apps/app", "libs/lib"]);
    /// ```
    #[must_use]
    pub fn list_closure_dirs(&self, package: &PackageName) -> Vec<&str> {
        let closure = self.list_package_closure(std::iter::once(package));
        closure
            .into_iter()
            .filter_map(|name| self.dirs.get(name).map(String::as_str))
            .collect()
    }

    /// Counts the packages that have a directory other than the root.
    pub(super) fn count_placed(&self) -> usize {
        self.dirs.values().filter(|dir| !dir.is_empty()).count()
    }

    /// Lists the directory patterns of the packages, in order and without
    /// repeats, or `None` when a package is unknown or is the root, whose
    /// directory is the whole repository. A parent directory whose every
    /// package directory is in the set, and that holds at least two, stands in
    /// for them, and so on up.
    pub(super) fn list_dir_patterns(
        &self,
        packages: &BTreeSet<&PackageName>,
    ) -> Option<Vec<String>> {
        let placed: Option<BTreeSet<&str>> = packages
            .iter()
            .map(|package| {
                let dir = self.dirs.get(*package)?;
                (!dir.is_empty()).then_some(dir.as_str())
            })
            .collect();
        placed.map(|chosen| {
            let parents = self.list_full_parents(&chosen);
            let kept = chosen.iter().filter(|dir| {
                !parents.iter().any(|parent| is_inside(dir, parent))
            });
            let own = kept.map(|dir| (*dir).to_owned());
            let all: BTreeSet<String> = own
                .chain(parents.iter().map(|parent| (*parent).to_owned()))
                .collect();
            all.iter().map(|dir| escape_dir_pattern(dir)).collect()
        })
    }

    /// Lists the outermost parent directories of the chosen ones whose every
    /// package directory is chosen, when they hold at least two.
    fn list_full_parents<'a>(
        &self,
        chosen: &BTreeSet<&'a str>,
    ) -> BTreeSet<&'a str> {
        let full: BTreeSet<&str> = chosen
            .iter()
            .flat_map(|dir| dir.match_indices('/').map(|(at, _)| dir.get(..at)))
            .flatten()
            .filter(|parent| {
                let under: Vec<&String> = self
                    .dirs
                    .values()
                    .filter(|dir| is_inside(dir, parent))
                    .collect();
                under.len() > 1
                    && under.iter().all(|dir| chosen.contains(dir.as_str()))
            })
            .collect();
        full.iter()
            .filter(|parent| {
                !full
                    .iter()
                    .any(|outer| outer != *parent && is_inside(parent, outer))
            })
            .copied()
            .collect()
    }
}

/// Returns whether a directory is the other one or is inside it.
fn is_inside(dir: &str, parent: &str) -> bool {
    dir.strip_prefix(parent)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// Returns the pattern for a directory, with the characters that `.gitignore`
/// reads as wildcards made plain.
fn escape_dir_pattern(dir: &str) -> String {
    let escaped = dir.chars().flat_map(|each| {
        let marked = matches!(each, '\\' | '*' | '?' | '[');
        marked.then_some('\\').into_iter().chain([each])
    });
    format!("/{}/", escaped.collect::<String>())
}
