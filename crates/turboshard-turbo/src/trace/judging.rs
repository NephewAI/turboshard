//! What a plan judges stored traces with.

use std::collections::BTreeSet;

use turboshard_plan::{TaskKey, TaskList, WorkspaceLayout};

use super::head::HeadView;
use super::wanted::TraceWanted;

/// # Trace Bytes
///
/// A size in bytes of the JSON text of traces.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TraceBytes(pub u64);

/// # Trace Judging
///
/// What a plan needs to judge stored traces: the commit's files, the
/// repository's packages and which traces each task wants. A commit that git
/// cannot read has no head, and no trace holds at it.
#[derive(Debug, Clone)]
pub struct TraceJudging<Head> {
    /// The commit's files, or `None` when they could not be read.
    pub(super) head: Option<Head>,
    /// The packages of the repository.
    pub(super) layout: WorkspaceLayout,
    /// The traces each task wants.
    pub(super) wanted: TraceWanted,
}

impl<Head> Default for TraceJudging<Head> {
    fn default() -> Self {
        Self {
            head: None,
            layout: WorkspaceLayout::default(),
            wanted: TraceWanted::default(),
        }
    }
}

impl<Head: HeadView> TraceJudging<Head> {
    /// # List Judging
    ///
    /// Gathers what judges the traces of `tasks`, of which `missed` missed
    /// turbo's cache, against `head` and the packages in `layout`.
    #[must_use]
    pub fn list_judging(
        head: Option<Head>,
        layout: WorkspaceLayout,
        tasks: &TaskList,
        missed: &BTreeSet<TaskKey>,
    ) -> Self {
        Self {
            head,
            layout,
            wanted: TraceWanted::list_wanted(tasks, missed),
        }
    }
}
