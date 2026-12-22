//! The paths that the run's tasks declare as their outputs, which no commit
//! holds.

use turboshard_plan::{TaskKey, TaskList, WorkspaceLayout};
use wax::{Glob, Program as _};

use super::format::Trace;
use super::miss::{MissKind, TraceMiss};
use super::paths::normalise_components;

/// What a glob writes before a path from the repository root.
const ROOT_MARK: &str = "$TURBO_ROOT$/";
/// The characters that make a glob segment more than a literal name.
const GLOB_MARKS: [char; 8] = ['*', '?', '$', '[', '{', '<', '(', '\\'];

/// One output glob of a task.
#[derive(Debug, Clone)]
struct DeclaredOutput {
    /// The task that declares it.
    task: TaskKey,
    /// The directories the glob names before its first pattern.
    prefix: String,
    /// The glob from the repository root, or `None` when it does not parse, so
    /// that all below the prefix counts.
    glob: Option<Glob<'static>>,
}

impl DeclaredOutput {
    /// Reads the output glob `spelled` of `task`, whose package lies in the
    /// repository-relative `directory`.
    fn read_glob(task: &TaskKey, directory: &str, spelled: &str) -> Self {
        let (base, glob) = spelled
            .strip_prefix(ROOT_MARK)
            .map_or((directory, spelled), |rooted| ("", rooted));
        let joined = format!("{base}/{glob}");
        let parts = normalise_components(&joined);
        let literal = parts.iter().take_while(|p| !p.contains(GLOB_MARKS));
        Self {
            task: task.clone(),
            prefix: literal.copied().collect::<Vec<_>>().join("/"),
            glob: Glob::new(&parts.join("/")).ok().map(Glob::into_owned),
        }
    }

    /// Whether `path`, which lies at or below the prefix, may be one of the
    /// outputs or a directory that leads to them.
    fn covers_path(&self, path: &str) -> bool {
        self.prefix == path
            || self.glob.as_ref().is_none_or(|glob| glob.is_match(path))
    }
}

/// # Declared Outputs
///
/// The output globs of every task of a run, in the order of their prefixes.
#[derive(Debug, Clone, Default)]
pub(super) struct DeclaredOutputs(Vec<DeclaredOutput>);

impl FromIterator<DeclaredOutput> for DeclaredOutputs {
    fn from_iter<I: IntoIterator<Item = DeclaredOutput>>(outputs: I) -> Self {
        let mut sorted: Vec<DeclaredOutput> = outputs.into_iter().collect();
        sorted.sort_by(|one, other| one.prefix.cmp(&other.prefix));
        Self(sorted)
    }
}

impl DeclaredOutputs {
    /// Lists the outputs of `tasks`, whose packages lie where `layout` says.
    pub(super) fn list_outputs(
        tasks: &TaskList,
        layout: &WorkspaceLayout,
    ) -> Self {
        tasks
            .iter()
            .flat_map(|(key, task)| {
                let directory = layout.dirs.get(&key.package);
                let directory = directory.map_or("", String::as_str);
                task.outputs.iter().map(move |glob| {
                    DeclaredOutput::read_glob(key, directory, glob)
                })
            })
            .collect()
    }

    /// Fails when the trace of `task` holds a missing, ignored or written path
    /// that another task may make.
    pub(super) fn check_other_outputs(
        &self,
        task: &TaskKey,
        trace: &Trace,
    ) -> Result<(), TraceMiss> {
        trace
            .absent_paths()
            .chain(trace.hidden_paths())
            .find(|path| self.has_other_output(task, path))
            .map_or(Ok(()), |path| {
                Err(TraceMiss::about(MissKind::UncheckedOutput, path))
            })
    }

    /// Whether a task other than `task` declares an output at, below or above
    /// the repository-relative `path` that may cover it.
    fn has_other_output(&self, task: &TaskKey, path: &str) -> bool {
        let below = format!("{path}/");
        let mut leads = self
            .list_from(&below)
            .take_while(|output| output.prefix.starts_with(&below));
        let mut above = std::iter::successors(Some(path), |at| {
            let parent = at.rsplit_once('/').map_or("", |(parent, _)| parent);
            (!at.is_empty()).then_some(parent)
        })
        .flat_map(|prefix| {
            self.list_from(prefix)
                .take_while(move |output| output.prefix == prefix)
        });
        leads.any(|output| output.task != *task)
            || above
                .any(|output| output.task != *task && output.covers_path(path))
    }

    /// The outputs from the first whose prefix does not sort before `start`.
    fn list_from(&self, start: &str) -> impl Iterator<Item = &DeclaredOutput> {
        let first = self.0.partition_point(|o| o.prefix.as_str() < start);
        self.0.iter().skip(first)
    }
}

#[cfg(test)]
mod outputs_tests;
