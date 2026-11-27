//! A shard's setups: static checks, the action runner and its expressions.

mod action;
mod check;
mod context;
mod expr;
mod failure;
mod fetch;
mod files;
mod launch;
mod log;
mod node;
mod order;
mod ready;
mod runner;
mod scope;
mod shell;
mod spec;
mod status;
mod stepspec;
mod task;
mod wait;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use tokio::task::AbortHandle;
use turboshard_plan::CapName;

pub use action::ActionError;
pub use check::{CheckError, CheckErrors, Problem, SetupPlan, Suggestion};
pub use context::{BaseEnv, ContextError, Contexts, Matrix, Sink};
pub use expr::{ContextName, ExprError, ExprText, Status};
pub use fetch::FetchError;
pub use node::{PostOutcome, PostResult};
pub use spec::{
    ActionRef, ActionRefError, ActionUse, CommitSha, RepoPath, Setup,
    SetupBody, StepId,
};
pub use status::{ShardStatus, Timing};

use launch::Launch;
use ready::Ready;
use runner::Shared;
use status::Timings;

/// A shard's setups, running; cheap to clone.
#[derive(Debug, Clone)]
pub struct Setups {
    /// The shared state.
    inner: Arc<Inner>,
}

/// What every clone of `Setups` shares.
struct Inner {
    /// What the setups share while they run.
    shared: Arc<Shared>,
    /// Each started setup's result, once it has one.
    ready: BTreeMap<CapName, Ready>,
    /// The order exports merge in.
    order: Vec<CapName>,
    /// The tasks running the setups.
    handles: Vec<AbortHandle>,
    /// When each setup started and finished.
    timings: Timings,
}

impl std::fmt::Debug for Inner {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.debug_struct("Setups")
            .field("order", &self.order)
            .finish_non_exhaustive()
    }
}

impl Setups {
    /// Starts every needed setup and what they wait for; needs a tokio runtime.
    pub fn start(
        plan: &SetupPlan,
        needs: &BTreeSet<CapName>,
        contexts: Contexts,
    ) -> Self {
        let shared = Arc::new(Shared::new(contexts));
        let wanted = plan.closure(needs);
        let mut launch = Launch::open(plan, &wanted, Arc::clone(&shared));
        let handles = plan
            .order()
            .iter()
            .filter(|cap| wanted.contains(*cap))
            .filter_map(|cap| launch.spawn(cap))
            .collect();
        Self {
            inner: Arc::new(Inner {
                shared,
                ready: launch.ready,
                order: plan.order().to_vec(),
                handles,
                timings: launch.timings,
            }),
        }
    }

    /// When each setup started and finished, so far.
    #[must_use]
    pub fn timings(&self) -> Vec<Timing> {
        Shared::lock(&self.inner.timings)
            .values()
            .cloned()
            .collect()
    }

    /// Runs the post steps, last first, by `post-if`; a cancel stops setups.
    pub async fn finish(&self, status: ShardStatus) -> Vec<PostOutcome> {
        if status == ShardStatus::Cancelled {
            self.inner.handles.iter().for_each(AbortHandle::abort);
        }
        for ready in self.inner.ready.values() {
            ready.done().await;
        }
        let mut outcomes = Vec::new();
        loop {
            let next = Shared::lock(&self.inner.shared.posts).pop();
            let Some(post) = next else {
                return outcomes;
            };
            outcomes.push(
                post.run(Arc::clone(&self.inner.shared), status.into())
                    .await,
            );
        }
    }
}

#[cfg(test)]
mod tests;
