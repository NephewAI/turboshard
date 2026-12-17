//! Decides whether a batch's run can be trusted and what it means for each
//! member.

use std::collections::BTreeMap;
use std::io;

use turboshard_plan::{BatchFailOn, TaskKey};

use super::report::{ReportEntry, ReportError, ReportReader};
use super::solo::SoloReason;
use super::split::{EntriesByMember, MemberDirs, MemberOutcome};
use super::tool::ToolRun;

/// What a finished batch means for its members.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum BatchVerdict {
    /// Each member has its own outcome.
    Split(BTreeMap<TaskKey, MemberOutcome>),
    /// The run cannot be trusted, so each member runs its own command.
    Solo(SoloReason),
}

impl BatchVerdict {
    /// Gives the outcome of `task`, or `None` when it runs its own command.
    pub(crate) fn find_outcome(
        &self,
        task: &TaskKey,
    ) -> Option<&MemberOutcome> {
        match self {
            Self::Split(outcomes) => outcomes.get(task),
            Self::Solo(_) => None,
        }
    }

    /// Gives why the members run alone, or `None` when the batch split.
    pub(crate) fn find_reason(&self) -> Option<&SoloReason> {
        match self {
            Self::Split(_) => None,
            Self::Solo(reason) => Some(reason),
        }
    }
}

/// # Batch Judge
///
/// Decides what a finished batch command means for its members: the report
/// must parse, every entry must belong to a member, and the exit must fail
/// exactly when the report holds an entry that `fail_on` counts as a failure.
pub(crate) struct BatchJudge<'a> {
    /// The members that the report splits over.
    members: &'a MemberDirs,
    /// The least serious entry that fails a member.
    fail_on: BatchFailOn,
    /// The reader of the tool's report format.
    reader: &'static dyn ReportReader,
}

impl<'a> BatchJudge<'a> {
    /// Creates the judge of the batch of `members`.
    pub(crate) fn new(
        members: &'a MemberDirs,
        fail_on: BatchFailOn,
        reader: &'static dyn ReportReader,
    ) -> Self {
        Self {
            members,
            fail_on,
            reader,
        }
    }

    /// Judges the command's `ran`, which is an error when it could not start.
    pub(crate) fn judge_run(&self, ran: io::Result<ToolRun>) -> BatchVerdict {
        ran.map_or_else(
            |error| {
                BatchVerdict::Solo(SoloReason::NotStarted(error.to_string()))
            },
            |ran| {
                let report = self.reader.read_entries(&ran.stdout);
                self.decide_verdict(ran.exit, report)
            },
        )
    }

    /// Decides what the command's `exit` and its parsed `report` mean.
    pub(crate) fn decide_verdict(
        &self,
        exit: Option<i32>,
        report: Result<Vec<ReportEntry>, ReportError>,
    ) -> BatchVerdict {
        let format = self.reader.name_format();
        let split = exit.ok_or(SoloReason::Signaled).and_then(|exit| {
            let read = report
                .map_err(|error| SoloReason::Unreadable { format, error });
            read.and_then(|entries| self.group_agreeing(exit, entries))
        });
        split.map_or_else(BatchVerdict::Solo, |grouped| {
            BatchVerdict::Split(
                grouped
                    .into_iter()
                    .map(|(task, entries)| {
                        (task, make_outcome(&entries, self.fail_on))
                    })
                    .collect(),
            )
        })
    }

    /// Groups `entries` by member when each belongs to one and the `exit`
    /// agrees with them.
    fn group_agreeing(
        &self,
        exit: i32,
        entries: Vec<ReportEntry>,
    ) -> Result<EntriesByMember, SoloReason> {
        let total = entries.len();
        let grouped = self
            .members
            .group_entries(entries)
            .map_err(SoloReason::Stray)?;
        let failing = grouped
            .values()
            .flatten()
            .filter(|entry| entry.severity.is_failure(self.fail_on))
            .count();
        let contradiction = SoloReason::Contradiction {
            exit,
            failing,
            total,
        };
        ((failing > 0) == (exit != 0))
            .then_some(grouped)
            .ok_or(contradiction)
    }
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
