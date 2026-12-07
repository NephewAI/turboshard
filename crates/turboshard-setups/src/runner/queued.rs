//! Post steps that wait for the end of the shard.

use std::sync::Arc;
use std::time::Instant;

use turboshard_plan::CapName;

use super::{SetupRun, SharedSetupState, StepFrame};
use crate::expr::ConditionStatus;
use crate::runner::log::RunLog;
use crate::runner::node::{PostOutcome, PostResult, PostStep};
use crate::runner::scope::ScopeCell;
use crate::runner::spec::StepSpec;

/// A post step waiting for the end of the shard.
pub(crate) enum QueuedPost {
    /// A JavaScript action's `post` file.
    Node(Box<PostStep>),
    /// A setup's `post:` steps.
    Steps(StepsPost),
}

/// A setup's `post:` steps, run as one group.
pub(crate) struct StepsPost {
    /// The capability they belong to.
    capability: CapName,
    /// The steps, each with an absent `if` meaning `always()`.
    steps: Vec<StepSpec>,
    /// The capability's env and path.
    scope: ScopeCell,
}

impl QueuedPost {
    /// The capability the post step belongs to.
    pub(crate) fn post_capability(&self) -> &CapName {
        match self {
            Self::Node(post) => &post.capability,
            Self::Steps(post) => &post.capability,
        }
    }

    /// Runs the post step, judging its `if` by the shard's `status`.
    pub(crate) async fn run_post(
        self,
        shared: Arc<SharedSetupState>,
        status: ConditionStatus,
    ) -> PostOutcome {
        match self {
            Self::Node(post) => post.run_post_step(shared, status).await,
            Self::Steps(post) => post.run_steps_post(shared, status).await,
        }
    }
}

impl StepsPost {
    /// Runs the steps from `status` and reports how they went.
    async fn run_steps_post(
        self,
        shared: Arc<SharedSetupState>,
        status: ConditionStatus,
    ) -> PostOutcome {
        let began = Instant::now();
        let mut run = SetupRun {
            shared: Arc::clone(&shared),
            capability: self.capability.clone(),
            scope: self.scope,
            log: RunLog::default(),
        };
        let frame = StepFrame::from(Arc::clone(&shared.steps));
        let result = run.run_steps(&self.steps, &frame, status).await;
        let title = format!("post {}", self.capability);
        shared
            .contexts
            .sink
            .write_piece(&run.log.format_group(&title, began.elapsed()));
        PostOutcome {
            capability: self.capability,
            action: String::from("steps"),
            result: result.map_or_else(
                |error| PostResult::Failed(error.to_string()),
                |()| PostResult::Succeeded,
            ),
        }
    }
}

impl SetupRun {
    /// Queues the setup's `post:` steps for the shard's end, if any.
    pub(crate) fn queue_steps_post(&self, steps: Vec<StepSpec>) {
        if !steps.is_empty() {
            let steps = steps.into_iter().map(StepSpec::with_always_default);
            SharedSetupState::lock_cell(&self.shared.posts).push(
                QueuedPost::Steps(StepsPost {
                    capability: self.capability.clone(),
                    steps: steps.collect(),
                    scope: Arc::clone(&self.scope),
                }),
            );
        }
    }
}
