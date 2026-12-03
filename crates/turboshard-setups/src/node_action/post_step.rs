//! Post steps: queued by `main`, run at the end of the shard.

use std::sync::Arc;
use std::time::Instant;

use github_actions_models::common::If;
use turboshard_plan::CapName;

use super::super::capability_scope::ScopeCell;
use super::super::expr::{ConditionStatus, write_condition_text};
use super::super::run_log::RunLog;
use super::super::runner::{QueuedPost, SetupRun, SharedSetupState};
use super::{NodeAction, StateValues};

/// A post step waiting for the end of the shard.
pub(crate) struct PostStep {
    /// The capability it belongs to.
    pub(crate) capability: CapName,
    /// The action.
    action: NodeAction,
    /// Its `post` file.
    file: String,
    /// Its `post-if`.
    condition: Option<String>,
    /// What the earlier phases saved.
    state: StateValues,
    /// The capability's env and path.
    scope: ScopeCell,
}

/// What became of a post step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PostResult {
    /// It ran and passed.
    Succeeded,
    /// Its `post-if` was false.
    Skipped,
    /// It ran and failed.
    Failed(String),
}

/// A post step and what became of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostOutcome {
    /// The capability it belongs to.
    pub capability: CapName,
    /// The action as `uses` named it, or `steps` for a `post:` group.
    pub action: String,
    /// What became of it.
    pub result: PostResult,
}

impl SetupRun {
    /// Queues the action's `post` step for the end of the shard.
    pub(super) fn queue_post_step(
        &self,
        action: &NodeAction,
        file: &str,
        condition: Option<&If>,
        state: StateValues,
    ) {
        let condition = condition.map(write_condition_text);
        SharedSetupState::lock_cell(&self.shared.posts).push(QueuedPost::Node(
            Box::new(PostStep {
                capability: self.capability.clone(),
                action: action.clone(),
                file: file.to_owned(),
                condition,
                state,
                scope: Arc::clone(&self.scope),
            }),
        ));
    }
}

impl PostStep {
    /// Runs the post step if its `post-if` holds for the shard's `status`.
    pub(crate) async fn run_post_step(
        mut self,
        shared: Arc<SharedSetupState>,
        status: ConditionStatus,
    ) -> PostOutcome {
        let began = Instant::now();
        let mut run = SetupRun {
            shared: Arc::clone(&shared),
            capability: self.capability.clone(),
            scope: Arc::clone(&self.scope),
            log: RunLog::default(),
        };
        let result = self.run_post_file(&mut run, status).await;
        let title = format!("post {} ({})", self.capability, self.action.label);
        shared
            .contexts
            .sink
            .write_piece(&run.log.format_group(&title, began.elapsed()));
        PostOutcome {
            capability: self.capability,
            action: self.action.label,
            result,
        }
    }

    /// Judges the `post-if`, then runs the `post` file.
    async fn run_post_file(
        &mut self,
        run: &mut SetupRun,
        status: ConditionStatus,
    ) -> PostResult {
        let condition = self.condition.take().map(|c| If::Expr(c.clone()));
        match run
            .condition_holds(&self.action, condition.as_ref(), status)
            .await
        {
            Ok(true) => {}
            Ok(false) => return PostResult::Skipped,
            Err(error) => {
                return PostResult::Failed(error.to_string());
            }
        }
        match run
            .run_phase(&self.action, &self.file, &mut self.state)
            .await
        {
            Ok(_) => PostResult::Succeeded,
            Err(error) => PostResult::Failed(error.to_string()),
        }
    }
}
