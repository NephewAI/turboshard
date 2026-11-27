//! A shard's setups: static checks, the action runner and the expressions it reads.

mod action;
mod check;
mod context;
mod expr;
mod failure;
mod fetch;
mod files;
mod log;
mod node;
mod order;
mod runner;
mod scope;
mod shell;
mod spec;
mod stepspec;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use futures::future::try_join_all;
use tokio::sync::watch;
use tokio::task::AbortHandle;
use turboshard_plan::{CapName, Milliseconds};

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

use failure::RunError;
use log::Log;
use runner::{Frame, Run, Shared};
use scope::{Effects, Scope};
use stepspec::StepSpec;

use crate::readiness::{Exports, Readiness, SetupFailed, SetupReason, Waiting};

/// How the shard went, which decides each post step's `post-if`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ShardStatus {
    /// Every task passed.
    Success,
    /// A task or setup failed.
    Failure,
    /// The job was cancelled.
    Cancelled,
}

/// When a setup started running and when it was ready, from the shard's start.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Timing {
    /// The capability.
    pub capability: CapName,
    /// When its steps began, after the setups it waited for.
    pub started: Milliseconds,
    /// When it finished, well or not.
    pub ready: Milliseconds,
}

/// A setup's result as other setups and tasks see it.
type Ready = watch::Receiver<Settled>;

/// When each setup started and finished, shared with their tasks.
type Timings = Arc<Mutex<BTreeMap<CapName, Timing>>>;

/// What a setup settled on: nothing yet, or its exports or failure.
type Settled = Option<Result<Exports, SetupFailed>>;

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

/// One setup's task.
struct SetupTask {
    /// The capability.
    capability: CapName,
    /// Its recipe.
    setup: Arc<Setup>,
    /// The setups it inherits from, in merge order.
    waits: Vec<(CapName, Ready)>,
    /// What the shard shares.
    shared: Arc<Shared>,
    /// Where its result goes.
    result: watch::Sender<Settled>,
    /// Where its times go.
    timings: Timings,
}

impl std::fmt::Debug for Inner {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.debug_struct("Setups")
            .field("order", &self.order)
            .finish_non_exhaustive()
    }
}

impl From<ShardStatus> for Status {
    fn from(status: ShardStatus) -> Self {
        match status {
            ShardStatus::Success => Self::Success,
            ShardStatus::Failure => Self::Failure,
            ShardStatus::Cancelled => Self::Cancelled,
        }
    }
}

impl Setups {
    /// Starts every needed setup at once, and those they wait for; one that reads
    /// another's output waits for it. Needs a tokio runtime.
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

    /// Runs the post steps, last registered first, each by its `post-if` against `status`.
    ///
    /// Waits for setups still running, unless the shard was cancelled, when it stops them.
    pub async fn finish(&self, status: ShardStatus) -> Vec<PostOutcome> {
        if status == ShardStatus::Cancelled {
            self.inner.handles.iter().for_each(AbortHandle::abort);
        }
        for rx in self.inner.ready.values() {
            let mut rx = rx.clone();
            rx.wait_for(Option::is_some).await.ok();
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

    /// One capability's exports, once it is ready.
    async fn settle(
        cap: CapName,
        mut rx: watch::Receiver<Settled>,
    ) -> Result<Exports, SetupFailed> {
        let settled: Settled = match rx.wait_for(Option::is_some).await {
            Ok(settled) => settled.clone(),
            Err(_) => None,
        };
        settled.unwrap_or_else(|| {
            Err(SetupFailed {
                capability: cap,
                reason: SetupReason::from(
                    "the setup stopped without finishing",
                ),
            })
        })
    }
}

impl Readiness for Setups {
    /// Waits for every needed setup; a capability with no setup, such as a host's, is ready.
    fn wait(&self, needs: &BTreeSet<CapName>) -> Waiting {
        let picked: Vec<_> = self
            .inner
            .order
            .iter()
            .filter(|cap| needs.contains(*cap))
            .filter_map(|cap| {
                self.inner
                    .ready
                    .get(cap)
                    .map(|rx| (cap.clone(), rx.clone()))
            })
            .collect();
        Box::pin(async move {
            let all = try_join_all(
                picked.into_iter().map(|(cap, rx)| Self::settle(cap, rx)),
            )
            .await?;
            let mut merged = Exports::default();
            for exports in all {
                merged.env.extend(exports.env);
                merged.path.extend(exports.path);
            }
            Ok(merged)
        })
    }
}

impl SetupTask {
    /// Waits for the setups it inherits from, runs, and publishes the result.
    async fn run(self) {
        let outcome = match self.inherit().await {
            Ok(inherited) => self.execute(inherited).await,
            Err(failed) => Err(failed),
        };
        self.result.send_replace(Some(outcome));
    }

    /// What the setups it waited for left, or why it can't start.
    async fn inherit(&self) -> Result<Effects, SetupFailed> {
        let mut inherited = Effects::default();
        for (cap, rx) in &self.waits {
            match Setups::settle(cap.clone(), rx.clone()).await {
                Ok(exports) => inherited.layer(&Effects {
                    env: exports.env,
                    path: exports.path,
                }),
                Err(failed) => {
                    return Err(SetupFailed {
                        capability: self.capability.clone(),
                        reason: SetupReason::from(format!(
                            "`{cap}` failed first: {}",
                            failed.reason
                        )),
                    });
                }
            }
        }
        Ok(inherited)
    }

    /// Runs the steps, prints the group, and returns what they exported.
    async fn execute(
        &self,
        inherited: Effects,
    ) -> Result<Exports, SetupFailed> {
        let began = Instant::now();
        let started = self.shared.began.elapsed();
        let scope = Arc::new(Mutex::new(Scope {
            inherited,
            own: Effects::default(),
        }));
        let mut run = Run {
            shared: Arc::clone(&self.shared),
            capability: self.capability.clone(),
            scope: Arc::clone(&scope),
            log: Log::default(),
        };
        let result = self.steps(&mut run).await;
        let title = self.capability.to_string();
        let sink = &self.shared.contexts.sink;
        sink.put(&run.log.group(&title, began.elapsed()));
        self.time(started);
        let own = Shared::lock(&scope).own.clone();
        match result {
            Ok(()) => Ok(Exports {
                env: own.env,
                path: own.path,
            }),
            Err(error) => Err(SetupFailed {
                capability: self.capability.clone(),
                reason: SetupReason::from(error.to_string()),
            }),
        }
    }

    /// Runs the setup's steps.
    async fn steps(&self, run: &mut Run) -> Result<(), RunError> {
        let specs: Vec<StepSpec> = match &self.setup.body {
            SetupBody::Action(used) => {
                vec![StepSpec::action(&self.capability, used)]
            }
            SetupBody::Steps(steps) => steps
                .iter()
                .map(StepSpec::from_job)
                .collect::<Result<_, _>>()
                .map_err(|reason| RunError::Io {
                    what: reason,
                    source: std::io::Error::other("a step a setup can't run"),
                })?,
        };
        let frame = Frame::top(Arc::clone(&self.shared.steps));
        run.steps(&specs, &frame).await
    }

    /// Notes when the setup started and finished.
    fn time(&self, started: std::time::Duration) {
        let millis = |d: std::time::Duration| {
            Milliseconds(u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
        };
        Shared::lock(&self.timings).insert(
            self.capability.clone(),
            Timing {
                capability: self.capability.clone(),
                started: millis(started),
                ready: millis(self.shared.began.elapsed()),
            },
        );
    }
}

impl From<Effects> for Exports {
    fn from(effects: Effects) -> Self {
        Self {
            env: effects.env,
            path: effects.path,
        }
    }
}

#[cfg(test)]
mod tests;

/// The channels and tasks being set up.
struct Launch<'p> {
    /// The checked setups.
    plan: &'p SetupPlan,
    /// What the setups share.
    shared: Arc<Shared>,
    /// Where each setup's times go.
    timings: Timings,
    /// What each setup settles on, as others read it.
    ready: BTreeMap<CapName, Ready>,
    /// Where each setup sends what it settles on.
    senders: BTreeMap<CapName, watch::Sender<Settled>>,
}

impl<'p> Launch<'p> {
    /// A channel for each wanted setup.
    fn open(
        plan: &'p SetupPlan,
        wanted: &BTreeSet<CapName>,
        shared: Arc<Shared>,
    ) -> Self {
        let mut senders = BTreeMap::new();
        let mut ready = BTreeMap::new();
        for cap in wanted {
            let (tx, rx) = watch::channel(None);
            senders.insert(cap.clone(), tx);
            ready.insert(cap.clone(), rx);
        }
        Self {
            plan,
            shared,
            timings: Arc::new(Mutex::new(BTreeMap::new())),
            ready,
            senders,
        }
    }

    /// Starts the task for `cap`, waiting on what it inherits from.
    fn spawn(&mut self, cap: &CapName) -> Option<AbortHandle> {
        let setup = self.plan.setup(cap)?;
        let result = self.senders.remove(cap)?;
        let waits = self
            .plan
            .inherits(cap)
            .into_iter()
            .filter_map(|dep| self.ready.get(&dep).map(|rx| (dep, rx.clone())))
            .collect();
        let task = SetupTask {
            capability: cap.clone(),
            setup: Arc::clone(setup),
            waits,
            shared: Arc::clone(&self.shared),
            result,
            timings: Arc::clone(&self.timings),
        };
        Some(tokio::spawn(task.run()).abort_handle())
    }
}
