//! A shard's setups: static checks, the action runner and its expressions.

mod action_dir;
mod capability_scope;
mod check;
mod expr;
mod failed_setup_error;
mod fetch;
mod input_name;
mod node_action;
pub mod protocol;
mod run_error;
mod run_log;
mod runner;
mod script_shell;
mod settled_setup;
mod setup_contexts;
mod setup_exports;
mod setup_launch;
mod setup_recipe;
mod setup_task;
mod setup_timing;
mod setup_waits;
mod shard_status;
mod step_files;
mod step_id;
mod step_output;
mod step_spec;
mod wait_for_setups;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use futures::StreamExt;
use futures::future::join_all;
use tokio::task::AbortHandle;
use turboshard_plan::CapName;

pub use action_dir::ActionError;
pub use check::{CheckError, CheckErrors, InvalidSetupError, SetupPlan};
pub use expr::{ConditionStatus, ContextName, ExprError};
pub use failed_setup_error::FailedSetupError;
pub use fetch::{
    DownloadError, FetchError, NameError, RepoName, RepoOwner, RepoSlug,
    RepoZipball, SlugError, ZipballSource,
};
pub use input_name::InputName;
pub use node_action::{PostOutcome, PostResult};
pub use setup_contexts::{
    BaseEnv, ContextError, ExpressionHelper, LogSink, MatrixContext,
    RunContext, RunNumber, RunnerArch, RunnerContext, RunnerDebug, RunnerOs,
    RunnerValueError, SecretValue, SetupContexts,
};
pub use setup_exports::SetupExports;
pub use setup_recipe::{ActionUse, SetupBody, SetupRecipe};
pub use setup_timing::SetupTiming;
pub use shard_status::ShardStatus;
pub use step_output::StepOutput;

use runner::SharedSetupState;
use settled_setup::SetupFuture;
use setup_launch::SetupLaunch;

/// A shard's setups, running; cheap to clone.
#[derive(Debug, Clone)]
pub struct RunningSetups {
    /// The shared state.
    inner: Arc<RunningSetupsInner>,
}

/// What every clone of `RunningSetups` shares.
struct RunningSetupsInner {
    /// What the setups share while they run.
    shared: Arc<SharedSetupState>,
    /// Each started setup's result, once it has one.
    ready: BTreeMap<CapName, SetupFuture>,
    /// The order exports merge in.
    order: Vec<CapName>,
    /// The tasks running the setups.
    handles: Vec<AbortHandle>,
}

impl std::fmt::Debug for RunningSetupsInner {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.debug_struct("RunningSetups")
            .field("order", &self.order)
            .finish_non_exhaustive()
    }
}

impl RunningSetups {
    /// Starts needed setups, skipping `provided`; needs a tokio runtime.
    #[must_use]
    pub fn start_needed(
        plan: &SetupPlan,
        needs: &BTreeSet<CapName>,
        provided: &BTreeSet<CapName>,
        contexts: SetupContexts,
    ) -> Self {
        let shared = Arc::new(SharedSetupState::new(contexts));
        let wanted = plan.resolve_needed_setups(needs, provided);
        let SetupLaunch { ready, handles } =
            SetupLaunch::start_setups(plan, &wanted, &shared);
        Self {
            inner: Arc::new(RunningSetupsInner {
                shared,
                ready,
                order: plan.merge_order().to_vec(),
                handles,
            }),
        }
    }

    /// When each setup started and finished; waits for the setups to settle.
    pub async fn setup_timings(&self) -> Vec<SetupTiming> {
        let settled = join_all(self.inner.ready.values().cloned()).await;
        settled.into_iter().filter_map(|one| one.timing).collect()
    }

    /// Every setup step's outputs, once the setups have settled.
    pub async fn step_outputs(&self) -> Vec<StepOutput> {
        join_all(self.inner.ready.values().cloned()).await;
        let steps = SharedSetupState::lock_cell(&self.inner.shared.steps);
        StepOutput::from_steps(&steps)
    }

    /// Runs the post steps, last setup first; a cancel stops setups.
    pub async fn finish_posts(&self, status: ShardStatus) -> Vec<PostOutcome> {
        if status == ShardStatus::Cancelled {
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
            .then(|post| post.run_post(Arc::clone(shared), status.into()))
            .collect()
            .await
    }
}

#[cfg(test)]
mod tests;
