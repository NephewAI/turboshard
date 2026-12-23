//! Finds, for the tasks that missed turbo's cache, the recorded traces that
//! still hold at the current commit, one bundle at a time.

use std::collections::BTreeMap;

use turboshard_plan::{ReportCount, TaskKey};

use super::checker::CommitChecker;
use super::findings::TraceFindings;
use super::head::HeadView;
use super::judging::{TraceBytes, TraceJudging};
use super::stored::{StoredBundle, StoredTrace};
use super::verdict::Judged;
use super::wanted::Need;

/// # Trace Finder
///
/// Judges the stored traces of each task against the current commit as the
/// bundles arrive, newest first. A task's first candidate that holds settles
/// it and its later candidates are skipped undecoded; a missed task keeps
/// only the miss that is reported, and no bundle is kept once it is
/// judged. The commit's files come from a head view and its packages from the
/// lockfile, so nothing needs installing.
#[derive(Debug)]
pub struct TraceFinder<'a, Head: HeadView> {
    /// What the traces are judged with.
    judging: &'a TraceJudging<Head>,
    /// What the lockfile installs, and the check of one trace.
    checker: CommitChecker,
    /// How far each missed task is.
    judged: BTreeMap<TaskKey, Judged>,
    /// The trace of each task that hit the cache, recorded at its hash.
    recorded: BTreeMap<TaskKey, StoredTrace>,
    /// The text of the traces seen so far.
    read: TraceBytes,
}

impl<'a, Head: HeadView> TraceFinder<'a, Head> {
    /// # Open Trace Finder
    ///
    /// Reads the lockfile from the head of `judging`; a commit without one
    /// still matches the traces of tasks that loaded no package.
    #[must_use]
    pub fn open_finder(judging: &'a TraceJudging<Head>) -> Self {
        Self {
            judging,
            checker: CommitChecker::read_commit(judging.head.as_ref()),
            judged: BTreeMap::new(),
            recorded: BTreeMap::new(),
            read: TraceBytes::default(),
        }
    }

    /// # Find Traces In Bundle
    ///
    /// Judges the traces of `bundle`, which was stored after every bundle given
    /// before it, and drops it. A task in `missed` gets the first candidate
    /// that holds; a task that hit the cache keeps the candidate that was
    /// recorded at that hash.
    #[must_use]
    pub fn find_in_bundle(mut self, bundle: StoredBundle) -> Self {
        let judging = self.judging;
        self.read = bundle.traces.iter().fold(self.read, TraceBytes::add_trace);
        match judging.head.as_ref() {
            Some(head) => bundle
                .traces
                .into_iter()
                .fold(self, |found, trace| found.settle_trace(head, trace)),
            None => self,
        }
    }

    /// # Count Read Bytes
    ///
    /// Sizes the JSON text of the traces in the bundles given so far.
    #[must_use]
    pub const fn count_read_bytes(&self) -> TraceBytes {
        self.read
    }

    /// # Count Settled Tasks
    ///
    /// Counts the tasks that need no more candidates.
    #[must_use]
    pub fn count_settled(&self) -> ReportCount {
        let holding = self.judged.values().filter(|judged| judged.is_settled());
        ReportCount::from(holding.count().saturating_add(self.recorded.len()))
    }

    /// # Finish Findings
    ///
    /// Gives what the bundles say about the cacheable tasks: the trace of each
    /// that holds, why the other missed tasks have none, and the traces of
    /// the tasks that hit the cache.
    #[must_use]
    pub fn finish_findings(self) -> TraceFindings {
        let Self {
            judging,
            mut judged,
            mut recorded,
            ..
        } = self;
        judging.wanted.list_tasks().fold(
            TraceFindings::default(),
            |found, (key, missed)| {
                if missed {
                    let verdict =
                        judged.remove(key).unwrap_or_else(Judged::start);
                    found.with_verdict(key, verdict.into_verdict(&key.task))
                } else {
                    found.with_refreshed(recorded.remove(key))
                }
            },
        )
    }

    /// Files a trace under the task it is about, when the plan needs it.
    fn settle_trace(mut self, head: &Head, trace: StoredTrace) -> Self {
        let task = trace.identity().task.clone();
        match self.judging.wanted.classify(trace.identity()) {
            Need::Nothing => {}
            Need::Recorded => {
                self.recorded.entry(task).or_insert(trace);
            }
            Need::Judged => {
                let judged =
                    self.judged.remove(&task).unwrap_or_else(Judged::start);
                let layout = &self.judging.layout;
                let judged = judged.judge_candidate(trace, |decoded| {
                    let outputs = &self.judging.outputs;
                    let checker = &mut self.checker;
                    checker
                        .check_decoded(head, layout, &task, decoded)
                        .and_then(|()| {
                            outputs.check_other_outputs(&task, decoded)
                        })
                });
                self.judged.insert(task, judged);
            }
        }
        self
    }
}

#[cfg(test)]
mod finder_tests;
