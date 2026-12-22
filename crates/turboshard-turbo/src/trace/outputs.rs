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
const GLOB_MARKS: [char; 4] = ['*', '?', '[', '{'];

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
    /// Whether the repository-relative `path` may be one of the outputs or a
    /// directory that leads to them.
    fn covers_path(&self, path: &str) -> bool {
        let leads = self
            .prefix
            .strip_prefix(path)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'));
        leads
            || self.glob.as_ref().map_or_else(
                || path.starts_with(&self.prefix),
                |glob| glob.is_match(path),
            )
    }
}

/// # Declared Outputs
///
/// The output globs of every task of a run.
#[derive(Debug, Clone, Default)]
pub(super) struct DeclaredOutputs(Vec<DeclaredOutput>);

impl DeclaredOutputs {
    /// Lists the outputs of `tasks`, whose packages lie where `layout` says.
    pub(super) fn list_outputs(
        tasks: &TaskList,
        layout: &WorkspaceLayout,
    ) -> Self {
        let mut outputs = Self::default();
        tasks.iter().for_each(|(key, task)| {
            let directory = layout.dirs.get(&key.package);
            let directory = directory.map_or("", String::as_str);
            task.outputs
                .iter()
                .for_each(|glob| outputs.add_output(key, directory, glob));
        });
        outputs
    }

    /// Adds the output glob `spelled` of `task`, whose package lies in the
    /// repository-relative `directory`.
    fn add_output(&mut self, task: &TaskKey, directory: &str, spelled: &str) {
        let (base, glob) = spelled
            .strip_prefix(ROOT_MARK)
            .map_or((directory, spelled), |rooted| ("", rooted));
        let joined = format!("{base}/{glob}");
        let parts = normalise_components(&joined);
        let literal = parts.iter().take_while(|p| !p.contains(GLOB_MARKS));
        let prefix = literal.copied().collect::<Vec<_>>().join("/");
        let glob = Glob::new(&parts.join("/")).ok().map(Glob::into_owned);
        self.0.push(DeclaredOutput {
            task: task.clone(),
            prefix,
            glob,
        });
    }

    /// Fails when the trace of `task` holds a missing path or an ignored name
    /// that another task may make.
    pub(super) fn check_unseen(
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

    /// Whether a task other than `task` declares an output at or below the
    /// repository-relative `path`.
    fn has_other_output(&self, task: &TaskKey, path: &str) -> bool {
        self.0
            .iter()
            .filter(|output| output.task != *task)
            .any(|output| output.covers_path(path))
    }
}

#[cfg(test)]
mod outputs_tests;
