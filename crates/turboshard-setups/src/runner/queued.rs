//! This module holds the post steps that wait for the end of the shard.

use std::sync::Arc;
use std::time::Instant;

use turboshard_plan::CapName;

use super::{BackgroundSteps, SetupRun, SharedSetupState, StepFrame};
use crate::expr::ConditionStatus;
use crate::runner::node::{PostOutcome, PostResult, PostStep};
use crate::runner::scope::ScopeCell;
use crate::runner::spec::StepSpec;

/// A post step that waits for the end of the shard.
pub(crate) enum QueuedPost {
    /// The `post` file of a JavaScript action.
    Node(Box<PostStep>),
    /// The `post:` steps of a setup.
    Steps(StepsPost),
}

/// The `post:` steps of a setup, which run as one group.
pub(crate) struct StepsPost {
    /// The capability that the steps belong to.
    capability: CapName,
    /// The steps, where an absent `if` means `always()`.
    steps: Vec<StepSpec>,
    /// The env and path of the capability.
    scope: ScopeCell,
    /// The background steps that the setup started.
    background: Arc<BackgroundSteps>,
}

impl QueuedPost {
    /// Returns the capability that the post step belongs to.
    pub(crate) fn post_capability(&self) -> &CapName {
        match self {
            Self::Node(post) => &post.capability,
            Self::Steps(post) => &post.capability,
        }
    }

    /// Runs the post step and judges its `if` by the status of the shard.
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
    /// Runs the steps with the given status and reports how they went.
    async fn run_steps_post(
        self,
        shared: Arc<SharedSetupState>,
        status: ConditionStatus,
    ) -> PostOutcome {
        let began = Instant::now();
        let mut run = SetupRun::new(
            Arc::clone(&shared),
            self.capability.clone(),
            self.scope,
            self.background,
        );
        let frame = StepFrame::from(Arc::clone(&shared.steps));
        let stepped = run.run_steps(&self.steps, &frame, status).await;
        let finished = run.finish_background().await;
        let result = stepped.and(finished);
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
    /// Queues the setup's `post:` steps for the end of the shard, if there are
    /// any.
    pub(crate) fn queue_steps_post(&self, steps: Vec<StepSpec>) {
        if !steps.is_empty() {
            let steps = steps.into_iter().map(StepSpec::with_always_default);
            SharedSetupState::lock_cell(&self.shared.posts).push(
                QueuedPost::Steps(StepsPost {
                    capability: self.capability.clone(),
                    steps: steps.collect(),
                    scope: Arc::clone(&self.post_scope),
                    background: Arc::clone(&self.background),
                }),
            );
        }
    }
}
