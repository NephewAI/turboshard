//! Post steps: queued by `main`, run at the end of the shard.

use std::sync::Arc;
use std::time::Instant;

use github_actions_models::common::If;
use turboshard_plan::CapName;

use super::super::expr::{ExprText, Status};
use super::super::log::Log;
use super::super::runner::{Run, Shared};
use super::super::scope::ScopeCell;
use super::super::spec::StepId;
use super::{NodeAction, State};
use crate::environment::Reason;

/// A post step waiting for the end of the shard.
pub(crate) struct PostStep {
    /// The capability it belongs to.
    pub(crate) capability: CapName,
    /// The action.
    action: NodeAction,
    /// Its `post` file.
    file: String,
    /// Its `post-if`.
    condition: Option<ExprText>,
    /// What the earlier phases saved.
    state: State,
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
    Failed(Reason),
}

/// A post step and what became of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostOutcome {
    /// The capability it belongs to.
    pub capability: CapName,
    /// The action, as `uses` named it.
    pub action: StepId,
    /// What became of it.
    pub result: PostResult,
}

impl Run {
    /// Queues the action's `post` step for the end of the shard.
    pub(super) fn register(
        &self,
        action: &NodeAction,
        file: &str,
        condition: Option<&If>,
        state: State,
    ) {
        let condition = condition.map(|c| match c {
            If::Bool(flag) => ExprText::from(flag.to_string()),
            If::Expr(text) => ExprText::from(text.as_str()),
        });
        Shared::lock(&self.shared.posts).push(PostStep {
            capability: self.capability.clone(),
            action: action.clone(),
            file: file.to_owned(),
            condition,
            state,
            scope: Arc::clone(&self.scope),
        });
    }
}

impl PostStep {
    /// Runs the post step if its `post-if` holds for the shard's `status`.
    pub(crate) async fn run(
        mut self,
        shared: Arc<Shared>,
        status: Status,
    ) -> PostOutcome {
        let began = Instant::now();
        let mut run = Run {
            shared: Arc::clone(&shared),
            capability: self.capability.clone(),
            scope: Arc::clone(&self.scope),
            log: Log::default(),
        };
        let result = self.execute(&mut run, status).await;
        let title = format!("post {} ({})", self.capability, self.action.label);
        shared
            .contexts
            .sink
            .put(&run.log.group(&title, began.elapsed()));
        PostOutcome {
            capability: self.capability,
            action: self.action.label,
            result,
        }
    }

    /// Judges the `post-if`, then runs the `post` file.
    async fn execute(&mut self, run: &mut Run, status: Status) -> PostResult {
        let condition = self.condition.take().map(|c| If::Expr(c.to_string()));
        match run.holds(&self.action, condition.as_ref(), status).await {
            Ok(true) => {}
            Ok(false) => return PostResult::Skipped,
            Err(error) => {
                return PostResult::Failed(Reason::from(error.to_string()));
            }
        }
        match run.phase(&self.action, &self.file, &mut self.state).await {
            Ok(_) => PostResult::Succeeded,
            Err(error) => PostResult::Failed(Reason::from(error.to_string())),
        }
    }
}
