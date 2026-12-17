//! Splits a batch's report back per member and decides whether it can be
//! trusted.

use std::collections::BTreeMap;
use std::path::Path;

use turboshard_plan::{BatchFailOn, TaskKey};

use super::report::{ReportEntry, ReportError};

/// The package directory of each member of one batch, which says whose a file
/// is.
#[derive(Debug, Clone)]
pub(crate) struct MemberDirs {
    /// The repository root, which an absolute path in a report starts with.
    root: String,
    /// Each member with its directory relative to the root.
    dirs: Vec<(TaskKey, String)>,
}

impl MemberDirs {
    /// Creates the directories of the members under `root`.
    pub(crate) fn new(root: String, dirs: Vec<(TaskKey, String)>) -> Self {
        Self { root, dirs }
    }

    /// Lists the members' directories, in order.
    pub(crate) fn list_dirs(&self) -> Vec<String> {
        self.dirs.iter().map(|(_, dir)| dir.clone()).collect()
    }

    /// Gives the member whose directory is the longest prefix of `path`, by
    /// whole path components; `None` when no directory holds the file.
    pub(crate) fn attribute_path(&self, path: &str) -> Option<&TaskKey> {
        let relative = path
            .strip_prefix(&self.root)
            .map_or(path, |rest| rest.trim_start_matches('/'));
        let relative = Path::new(relative);
        self.dirs
            .iter()
            .filter(|(_, dir)| relative.starts_with(dir))
            .max_by_key(|(_, dir)| Path::new(dir).components().count())
            .map(|(task, _)| task)
    }

    /// Groups `entries` by the member each belongs to, with an empty list for
    /// a member with none; `None` when an entry belongs to no member.
    pub(crate) fn group_entries(
        &self,
        entries: Vec<ReportEntry>,
    ) -> Option<EntriesByMember> {
        let empty =
            self.dirs.iter().map(|(task, _)| (task.clone(), Vec::new()));
        let mut grouped: EntriesByMember = empty.collect();
        entries.into_iter().try_for_each(|entry| {
            let owner = self.attribute_path(&entry.path)?.clone();
            grouped.entry(owner).or_default().push(entry);
            Some(())
        })?;
        Some(grouped)
    }
}

/// What one member's stand-in does once its batch ran.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MemberOutcome {
    /// Whether the member failed.
    pub(crate) failed: bool,
    /// The member's entries, one per line, which its stand-in prints.
    pub(crate) log: String,
}

/// What a finished batch means for its members.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum BatchVerdict {
    /// Each member has its own outcome.
    Split(BTreeMap<TaskKey, MemberOutcome>),
    /// The run cannot be trusted, so each member runs its own command.
    Solo,
}

impl BatchVerdict {
    /// Gives the outcome of `task`, or `None` when it runs its own command.
    pub(crate) fn find_outcome(
        &self,
        task: &TaskKey,
    ) -> Option<&MemberOutcome> {
        match self {
            Self::Split(outcomes) => outcomes.get(task),
            Self::Solo => None,
        }
    }
}

/// The entries of a report by the member that owns them.
type EntriesByMember = BTreeMap<TaskKey, Vec<ReportEntry>>;

/// Decides what the tool's `exit` and its parsed `report` mean for `members`:
/// the report must parse, every entry must belong to a member, and the exit
/// must fail exactly when the report holds an entry that `fail_on` counts as a
/// failure.
pub(crate) fn decide_verdict(
    exit: Option<i32>,
    report: Result<Vec<ReportEntry>, ReportError>,
    members: &MemberDirs,
    fail_on: BatchFailOn,
) -> BatchVerdict {
    let split = report.ok().zip(exit).and_then(|(entries, exit)| {
        let grouped = members.group_entries(entries)?;
        let failing = grouped
            .values()
            .flatten()
            .any(|entry| entry.severity.is_failure(fail_on));
        (failing == (exit != 0)).then_some(grouped)
    });
    split.map_or(BatchVerdict::Solo, |grouped| {
        BatchVerdict::Split(
            grouped
                .into_iter()
                .map(|(task, entries)| (task, make_outcome(&entries, fail_on)))
                .collect(),
        )
    })
}

/// Makes the outcome of a member from its entries.
fn make_outcome(
    entries: &[ReportEntry],
    fail_on: BatchFailOn,
) -> MemberOutcome {
    MemberOutcome {
        failed: entries
            .iter()
            .any(|entry| entry.severity.is_failure(fail_on)),
        log: entries
            .iter()
            .flat_map(|entry| [entry.to_string(), "\n".to_owned()])
            .collect(),
    }
}
