//! Post steps: queued by `main`, run at the end of the shard.

use std::sync::Arc;
use std::time::Instant;

use github_actions_models::common::If;
use turboshard_plan::CapName;

use super::super::expr::ConditionStatus;
use super::super::log::Log;
use super::super::runner::{Run, Shared};
use super::super::scope::ScopeCell;
use super::{NodeAction, State};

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
    Failed(String),
}

/// A post step and what became of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostOutcome {
    /// The capability it belongs to.
    pub capability: CapName,
    /// The action, as `uses` named it.
    pub action: String,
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
            If::Bool(flag) => flag.to_string(),
            If::Expr(text) => String::from(text.as_str()),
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
        status: ConditionStatus,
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
    async fn execute(
        &mut self,
        run: &mut Run,
        status: ConditionStatus,
    ) -> PostResult {
        let condition = self.condition.take().map(|c| If::Expr(c.clone()));
        match run.holds(&self.action, condition.as_ref(), status).await {
            Ok(true) => {}
            Ok(false) => return PostResult::Skipped,
            Err(error) => {
                return PostResult::Failed(error.to_string());
            }
        }
        match run.phase(&self.action, &self.file, &mut self.state).await {
            Ok(_) => PostResult::Succeeded,
            Err(error) => PostResult::Failed(error.to_string()),
        }
    }
}
