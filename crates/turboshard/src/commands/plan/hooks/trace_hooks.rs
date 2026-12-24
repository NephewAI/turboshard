//! The hooks that are held back until the traces are judged, and what they
//! answer about the tasks whose files changed.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};

use futures::future::join_all;
use turboshard_config::{HookMoment, PlanHook};
use turboshard_plan::{CapName, PackageName, TaskEnd, TaskKey, TaskName};
use turboshard_setups::FailedSetupError;
use turboshard_setups::protocol::EntryName;

use super::PlanHooks;
use super::offered_tasks::OfferedTask;
use crate::commands::plan::phase_timer::PhaseTimer;
use crate::logging::PHASE_TARGET;

/// The output in which a hook lists the tasks that the changes cannot affect.
const ANSWER: &str = "unaffected";

/// Why the answer of a held-back hook counts for nothing.
#[derive(Debug, thiserror::Error)]
enum TraceHookError {
    /// A step of the hook failed.
    #[error("{}", .0.reason)]
    Step(FailedSetupError),
    /// The answer is no JSON list of task ids.
    #[error("its output `{ANSWER}` is no JSON list of task ids: {0}")]
    Unreadable(#[from] serde_json::Error),
    /// The answer names a task that the hook was not asked about.
    #[error("its output `{ANSWER}` names `{0}`, which it was not asked about")]
    NotOffered(TaskKey),
}

/// The hooks held back until the traces are judged, and the list they read.
pub(super) struct TraceHooks {
    /// The names of the hooks; empty when the config has none.
    names: BTreeSet<CapName>,
    /// The JSON file that lists the offered tasks once the hooks start.
    pub(super) list: PathBuf,
}

impl TraceHooks {
    /// The variable that tells every hook where the list is.
    pub(super) const LIST_VARIABLE: &'static str = "TURBOSHARD_CHANGED_TASKS";

    /// Picks the hooks to hold back, whose list goes into the directory
    /// `temp`.
    pub(super) fn list_held(
        hooks: &BTreeMap<CapName, PlanHook>,
        temp: &Path,
    ) -> Self {
        let held = hooks
            .iter()
            .filter(|(_, hook)| hook.when == HookMoment::TracesChanged);
        Self {
            names: held.map(|(name, _)| name.clone()).collect(),
            list: temp.join("changed-tasks.json"),
        }
    }

    /// Names the plan's own judging of the traces, for which the hooks wait as
    /// a setup waits for a task.
    fn name_judging() -> TaskKey {
        TaskKey {
            package: PackageName::from("//"),
            task: TaskName::from("judge-traces"),
        }
    }

    /// Lists what each hook waits for.
    pub(super) fn build_holds(&self) -> BTreeMap<CapName, BTreeSet<TaskKey>> {
        let held = self.names.iter();
        held.map(|name| (name.clone(), [Self::name_judging()].into()))
            .collect()
    }

    /// Writes the list of the offered tasks.
    fn write_list(&self, offered: &[OfferedTask]) -> io::Result<()> {
        std::fs::write(&self.list, serde_json::to_vec(offered)?)
    }
}

impl PlanHooks {
    /// Starts the held-back hooks and gives the tasks of `offered` that they
    /// say the changes cannot affect. A hook that fails, or whose answer does
    /// not hold up, says nothing and leaves a warning. The hooks never start
    /// when nothing is offered.
    pub(in crate::commands::plan) async fn ask_unaffected(
        &self,
        offered: &[OfferedTask],
    ) -> BTreeSet<TaskKey> {
        if offered.is_empty() || self.traces.names.is_empty() {
            return BTreeSet::new();
        }
        match self.traces.write_list(offered) {
            Ok(()) => self.gather_answers(offered).await,
            Err(error) => {
                tracing::warn!("couldn't list the changed tasks: {error}");
                BTreeSet::new()
            }
        }
    }

    /// Lets the held-back hooks start and joins what they answer.
    async fn gather_answers(
        &self,
        offered: &[OfferedTask],
    ) -> BTreeSet<TaskKey> {
        let judging = TraceHooks::name_judging();
        self.running.note_task_end(&judging, TaskEnd::Succeeded);
        let asked = self.traces.names.iter().map(|name| async move {
            self.read_unaffected(name, offered)
                .await
                .inspect_err(|error| {
                    tracing::warn!("plan hook `{name}` is ignored: {error}");
                })
                .unwrap_or_default()
        });
        let unaffected: BTreeSet<TaskKey> =
            join_all(asked).await.into_iter().flatten().collect();
        tracing::info!(
            target: PHASE_TARGET,
            "traces: the hooks say {} of {} changed tasks are unaffected",
            unaffected.len(),
            offered.len(),
        );
        unaffected
    }

    /// Waits for the hook `name` and reads its answer; a hook that writes none
    /// names no task.
    async fn read_unaffected(
        &self,
        name: &CapName,
        offered: &[OfferedTask],
    ) -> Result<BTreeSet<TaskKey>, TraceHookError> {
        let only = BTreeSet::from([name.clone()]);
        let waiting = self.running.wait_for_outputs(&only);
        let what = format!("ran plan hook `{name}`");
        let written = PhaseTimer::time_future(what, waiting)
            .await
            .map_err(TraceHookError::Step)?;
        let answer = written.get(&EntryName::from(ANSWER));
        let named: BTreeSet<TaskKey> = answer
            .filter(|text| !text.is_empty())
            .map(|text| serde_json::from_str(text))
            .transpose()?
            .unwrap_or_default();
        let known: BTreeSet<&TaskKey> =
            offered.iter().map(|offer| &offer.task).collect();
        match named.iter().find(|task| !known.contains(task)) {
            Some(other) => Err(TraceHookError::NotOffered(other.clone())),
            None => Ok(named),
        }
    }
}
