//! This module holds a shard's running setups, which are started, waited on and
//! finished here.

pub(crate) mod exports;
mod holds;
mod launch;
pub(crate) mod output;
pub(crate) mod settled;
mod task;
pub(crate) mod timing;
mod wait;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use futures::StreamExt;
use futures::future::join_all;
use tokio::task::AbortHandle;
use turboshard_plan::{CapName, TaskEnd, TaskKey};

use self::holds::SetupHolds;
use self::output::StepOutput;
use self::settled::SetupFuture;
use self::timing::SetupTiming;
use crate::check::SetupPlan;
use crate::contexts::SetupContexts;
use crate::expr::ConditionStatus;
use crate::runner::SharedSetupState;
use crate::runner::node::PostOutcome;

/// # Running Setups
///
/// The setups of a shard while they run. It is cheap to clone, and every clone
/// shares the same running setups.
#[derive(Debug, Clone)]
pub struct RunningSetups {
    /// The state that all clones share.
    inner: Arc<RunningSetupsInner>,
}

/// What every clone of `RunningSetups` shares.
struct RunningSetupsInner {
    /// What the setups share while they run.
    shared: Arc<SharedSetupState>,
    /// The result of each started setup, once it has one.
    ready: BTreeMap<CapName, SetupFuture>,
    /// The order in which the exports of the setups merge.
    order: Vec<CapName>,
    /// The handles of the tokio tasks that run the setups, which a cancel
    /// aborts.
    handles: Vec<AbortHandle>,
    /// The gates of the setups that tasks hold back with `before:` tags.
    holds: SetupHolds,
}

impl std::fmt::Debug for RunningSetupsInner {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.debug_struct("RunningSetups")
            .field("order", &self.order)
            .finish_non_exhaustive()
    }
}

impl RunningSetups {
    /// # Start Needed Setups
    ///
    /// Starts the needed setups and skips the `provided` ones. A setup that
    /// `holds` lists starts its main steps only after every listed task has
    /// ended well. It must run inside a tokio runtime.
    #[must_use]
    pub fn start_needed(
        plan: &SetupPlan,
        needs: &BTreeSet<CapName>,
        provided: &BTreeSet<CapName>,
        holds: &BTreeMap<CapName, BTreeSet<TaskKey>>,
        contexts: SetupContexts,
    ) -> Self {
        let shared = Arc::new(SharedSetupState::new(contexts));
        let wanted = plan.resolve_needed_setups(needs, provided);
        let holds = SetupHolds::from_holds(holds);
        Self {
            inner: Arc::new(RunningSetupsInner::start_setups(
                plan, &wanted, shared, holds,
            )),
        }
    }

    /// # Note Task End
    ///
    /// Tells the setups that a task ended, which may open the gate of a setup
    /// that the task is tagged `before:`. A task that failed closes the gate
    /// for good.
    pub fn note_task_end(&self, task: &TaskKey, end: TaskEnd) {
        self.inner.holds.note_task_end(task, end);
    }

    /// # Close Waiting Holds
    ///
    /// Closes the gate of every setup that still waits for a task, because no
    /// further task will end. Those setups never start.
    pub fn close_waiting_holds(&self) {
        self.inner.holds.close_waiting();
    }

    /// # Setup Timings
    ///
    /// Returns when each setup started and finished, after waiting for the
    /// setups to settle.
    pub async fn setup_timings(&self) -> Vec<SetupTiming> {
        let settled = join_all(self.inner.ready.values().cloned()).await;
        settled.into_iter().filter_map(|one| one.timing).collect()
    }

    /// # Setup Step Outputs
    ///
    /// Returns the outputs of every setup step, after the setups have settled.
    pub async fn step_outputs(&self) -> Vec<StepOutput> {
        join_all(self.inner.ready.values().cloned()).await;
        let steps = SharedSetupState::lock_cell(&self.inner.shared.steps);
        StepOutput::from_steps(&steps)
    }

    /// # Finish Post Steps
    ///
    /// Runs the post steps with the last setup first, and returns what became
    /// of each. A cancelled status aborts the setups that still run.
    pub async fn finish_posts(
        &self,
        status: ConditionStatus,
    ) -> Vec<PostOutcome> {
        if status == ConditionStatus::Cancelled {
            self.inner.handles.iter().for_each(AbortHandle::abort);
        }
        join_all(self.inner.ready.values().cloned()).await;
        let mut posts = std::mem::take(&mut *SharedSetupState::lock_cell(
            &self.inner.shared.posts,
        ));
        let order = &self.inner.order;
        posts.sort_by_key(|post| {
            order.iter().position(|cap| cap == post.post_capability())
        });
        let shared = &self.inner.shared;
        futures::stream::iter(posts.into_iter().rev())
            .then(|post| post.run_post(Arc::clone(shared), status))
            .collect()
            .await
    }
}
